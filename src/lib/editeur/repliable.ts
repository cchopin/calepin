// Blocs repliables : `<details>` et son `<summary>` deviennent une carte qui s'ouvre d'un clic,
// fermée à l'ouverture de la note (sauf `<details open>`). Rien n'est écrit dans la note.

import { EditorState, type Extension, type Range, StateEffect, StateField, type Transaction } from "@codemirror/state";
import { Decoration, type DecorationSet, EditorView, WidgetType } from "@codemirror/view";
import { tr } from "../langue";

/** Bloc repéré dans une suite de lignes, par numéros de ligne à partir de 0. */
export interface BlocDeLignes {
  /** Ligne de `<details>`. */
  debut: number;
  /** Dernière ligne de l'en-tête : celle de `<summary>` s'il y en a un, sinon celle de `<details>`. */
  entete: number;
  /** Ligne de `</details>`. */
  fin: number;
  /** Texte du `<summary>`, ou `null` s'il n'y en a pas. */
  resume: string | null;
  /** Vrai pour `<details open>`. */
  ouvert: boolean;
}

const OUVERTURE = /^ {0,3}<details(\s[^>]*)?>\s*(.*)$/i;
const RESUME = /^\s*<summary>(.*)<\/summary>\s*$/i;
const FERMETURE = /^ {0,3}<\/details>\s*$/i;
const CLOTURE = /^ {0,3}(`{3,}|~{3,})/;

/** `source` sans ses balises. Lu en une passe : une suite de `<` jamais fermés ne coûte rien de plus. */
function sansBalises(source: string): string {
  let sortie = "";
  let lu = 0;
  for (;;) {
    const debut = source.indexOf("<", lu);
    const fin = debut < 0 ? -1 : source.indexOf(">", debut);
    if (fin < 0) return sortie + source.slice(lu);
    sortie += source.slice(lu, debut);
    lu = fin + 1;
  }
}

/** Texte affichable d'un résumé : sans balises, entités courantes décodées. */
export function texteDuResume(source: string): string {
  return sansBalises(source)
    .replace(/&lt;/g, "<")
    .replace(/&gt;/g, ">")
    .replace(/&quot;/g, '"')
    .replace(/&amp;/g, "&")
    .trim();
}

type Ouverture = Omit<BlocDeLignes, "fin">;

/**
 * Ouverture lue à la ligne `i` : son en-tête, `null` pour une forme non reconnue qui attend quand
 * même sa fermeture, ou rien si la ligne n'ouvre pas de bloc.
 */
function lireOuverture(lignes: readonly string[], i: number): { bloc: Ouverture | null } | undefined {
  const ouverture = OUVERTURE.exec(lignes[i]);
  if (!ouverture) return undefined;
  const ouvert = /(^|\s)open(\s|=|$)/i.test(ouverture[1] ?? "");
  const reste = ouverture[2];
  if (reste === "") {
    const suivante = i + 1 < lignes.length ? RESUME.exec(lignes[i + 1]) : null;
    return {
      bloc: suivante
        ? { debut: i, entete: i + 1, resume: texteDuResume(suivante[1]), ouvert }
        : { debut: i, entete: i, resume: null, ouvert },
    };
  }
  const resume = RESUME.exec(reste);
  if (resume) return { bloc: { debut: i, entete: i, resume: texteDuResume(resume[1]), ouvert } };
  return /<\/details>/i.test(reste) ? undefined : { bloc: null };
}

/**
 * Blocs `<details>` d'une note, dans l'ordre, et lignes de balises sans bloc (ouverture jamais
 * fermée, fermeture seule). Sont reconnus : `<details>` seul sur sa ligne, suivi ou non d'une ligne
 * `<summary>...</summary>`, ou les deux sur la même ligne, jusqu'à `</details>` seul sur sa ligne.
 * Ce qui est dans un bloc de code ne compte pas.
 */
export function analyser(lignes: readonly string[]): { blocs: BlocDeLignes[]; orphelines: number[] } {
  const blocs: BlocDeLignes[] = [];
  const orphelines: number[] = [];
  const pile: { bloc: Ouverture | null }[] = [];
  let cloture: string | null = null;
  for (let i = 0; i < lignes.length; i++) {
    const texte = lignes[i];
    const marque = CLOTURE.exec(texte)?.[1];
    if (cloture) {
      if (marque && marque[0] === cloture[0] && marque.length >= cloture.length && texte.trim() === marque) cloture = null;
      continue;
    }
    if (marque) {
      cloture = marque;
      continue;
    }
    if (!/details/i.test(texte)) continue;
    if (FERMETURE.test(texte)) {
      const ouverte = pile.pop()?.bloc;
      if (ouverte) blocs.push({ ...ouverte, fin: i });
      else orphelines.push(i);
      continue;
    }
    const ouverture = lireOuverture(lignes, i);
    if (!ouverture) continue;
    pile.push(ouverture);
    i = ouverture.bloc?.entete ?? i;
  }
  for (const { bloc } of pile) {
    if (bloc) orphelines.push(...(bloc.entete > bloc.debut ? [bloc.debut, bloc.entete] : [bloc.debut]));
  }
  return { blocs: blocs.sort((x, y) => x.debut - y.debut), orphelines };
}

/** Blocs `<details>` d'une note, dans l'ordre. Un bloc jamais fermé n'en est pas un. */
export const reperer = (lignes: readonly string[]): BlocDeLignes[] => analyser(lignes).blocs;

/** Bloc repliable d'une note ouverte, par positions dans le texte. */
export interface Repliable {
  /** Début de la ligne de `<details>`. */
  debut: number;
  /** Fin de l'en-tête. */
  finEntete: number;
  /** Début et fin de la ligne de `</details>`. */
  debutFin: number;
  fin: number;
  resume: string | null;
  ouvertParDefaut: boolean;
}

function lire(etat: EditorState): Repliable[] {
  const doc = etat.doc;
  // La plupart des notes n'en ont pas : rien à découper.
  const texte = doc.toString();
  if (!/<details/i.test(texte)) return [];
  return reperer(texte.split("\n")).map((bloc) => ({
    debut: doc.line(bloc.debut + 1).from,
    finEntete: doc.line(bloc.entete + 1).to,
    debutFin: doc.line(bloc.fin + 1).from,
    fin: doc.line(bloc.fin + 1).to,
    resume: bloc.resume,
    ouvertParDefaut: bloc.ouvert,
  }));
}

/** Ouvre ou ferme le bloc qui commence à `debut`. */
export const basculerRepliable = StateEffect.define<{ debut: number; ouvert: boolean }>();

interface Valeur {
  blocs: Repliable[];
  /** Blocs ouverts ou fermés à la main, par début de bloc. Les autres suivent `<details open>`. */
  choix: ReadonlyMap<number, boolean>;
  decos: DecorationSet;
  /** Contenus cachés, que le curseur enjambe. */
  caches: DecorationSet;
  signature: string;
}

const estOuvert = (bloc: Repliable, choix: ReadonlyMap<number, boolean>) => choix.get(bloc.debut) ?? bloc.ouvertParDefaut;

const SVG = "http://www.w3.org/2000/svg";

class Entete extends WidgetType {
  constructor(
    private readonly titre: string,
    private readonly ouvert: boolean,
  ) {
    super();
  }
  override eq(autre: Entete) {
    return autre.titre === this.titre && autre.ouvert === this.ouvert;
  }
  toDOM(vue: EditorView) {
    const bouton = document.createElement("span");
    bouton.className = "cm-repliable-bouton";
    bouton.setAttribute("role", "button");
    bouton.setAttribute("aria-expanded", String(this.ouvert));
    bouton.title = this.ouvert ? tr("Replier le bloc") : tr("Déplier le bloc");
    const dessin = bouton.appendChild(document.createElementNS(SVG, "svg"));
    dessin.setAttribute("viewBox", "0 0 24 24");
    dessin.setAttribute("width", "13");
    dessin.setAttribute("height", "13");
    dessin.setAttribute("aria-hidden", "true");
    dessin.appendChild(document.createElementNS(SVG, "path")).setAttribute("d", this.ouvert ? "M6 9l6 6 6-6" : "M9 6l6 6-6 6");
    const titre = bouton.appendChild(document.createElement("span"));
    titre.textContent = this.titre;
    bouton.addEventListener("mousedown", (e) => {
      if (e.button !== 0) return;
      e.preventDefault();
      const bloc = repliableA(vue.state, vue.posAtDOM(bouton));
      if (bloc) basculer(vue, bloc);
    });
    return bouton;
  }
  override ignoreEvent() {
    return true;
  }
}

const cache = Decoration.replace({});
const ligne = (classes: string) => Decoration.line({ class: classes });

/** Lignes entières touchées par la sélection. */
function lignesActives(etat: EditorState): { from: number; to: number }[] {
  return etat.selection.ranges.map((r) => ({ from: etat.doc.lineAt(r.from).from, to: etat.doc.lineAt(r.to).to }));
}

function dessiner(etat: EditorState, blocs: Repliable[], choix: ReadonlyMap<number, boolean>) {
  const doc = etat.doc;
  const actives = lignesActives(etat);
  const active = (from: number, to: number) => actives.some((p) => p.from <= to && p.to >= from);
  const decos: Range<Decoration>[] = [];
  const caches: Range<Decoration>[] = [];
  // Signature de ce qui dépend de la sélection : sans changement, rien n'est redessiné.
  const etats: string[] = [];
  let cacheJusqua = -1;
  for (const bloc of blocs) {
    // Un bloc dans un bloc fermé n'est pas dessiné.
    if (bloc.debut < cacheJusqua) continue;
    const ouvert = estOuvert(bloc, choix);
    const enEdition = active(bloc.debut, bloc.finEntete);
    const finPremiere = doc.lineAt(bloc.debut).to;
    const deuxLignes = finPremiere < bloc.finEntete;
    const bas = ouvert ? "" : " cm-repliable-bas";
    if (enEdition && deuxLignes) {
      decos.push(ligne("cm-repliable cm-repliable-entete cm-repliable-source").range(bloc.debut));
      decos.push(ligne(`cm-repliable cm-repliable-entete-suite cm-repliable-source${bas}`).range(finPremiere + 1));
    } else {
      decos.push(ligne(`cm-repliable cm-repliable-entete${enEdition ? " cm-repliable-source" : ""}${bas}`).range(bloc.debut));
    }
    if (!enEdition) {
      const widget = new Entete(bloc.resume || tr("Détails"), ouvert);
      decos.push(Decoration.replace({ widget }).range(bloc.debut, bloc.finEntete));
    }
    if (!ouvert) {
      etats.push(enEdition ? "fe" : "f");
      decos.push(cache.range(bloc.finEntete, bloc.fin));
      caches.push(cache.range(bloc.finEntete, bloc.fin));
      cacheJusqua = bloc.fin;
      continue;
    }
    const premiere = doc.lineAt(bloc.finEntete).number + 1;
    const derniere = doc.lineAt(bloc.debutFin).number - 1;
    let vides = "";
    for (let n = premiere; n <= derniere; n++) {
      const courante = doc.line(n);
      // Les lignes vides qui bordent le contenu, voulues par Markdown, prennent peu de place.
      const mince = (n === premiere || n === derniere) && courante.text.trim() === "" && !active(courante.from, courante.to);
      if (mince) vides += n === premiere ? "h" : "b";
      decos.push(ligne(`cm-repliable cm-repliable-corps${mince ? " cm-repliable-mince" : ""}`).range(courante.from));
    }
    const finActive = active(bloc.debutFin, bloc.fin);
    decos.push(ligne(`cm-repliable cm-repliable-bas${finActive ? " cm-repliable-source" : " cm-repliable-mince"}`).range(bloc.debutFin));
    if (!finActive) decos.push(cache.range(bloc.debutFin, bloc.fin));
    etats.push(`o${enEdition ? "e" : ""}${finActive ? "f" : ""}${vides}`);
  }
  return { decos: Decoration.set(decos, true), caches: Decoration.set(caches, true), signature: etats.join(",") };
}

const calculer = (etat: EditorState, blocs: Repliable[], choix: ReadonlyMap<number, boolean>): Valeur => ({
  blocs,
  choix,
  ...dessiner(etat, blocs, choix),
});

const champ = StateField.define<Valeur>({
  create: (etat) => calculer(etat, lire(etat), new Map()),
  update(valeur, tr: Transaction) {
    let { blocs } = valeur;
    let choix = valeur.choix;
    let change = false;
    if (tr.docChanged) {
      blocs = lire(tr.state);
      // Les choix suivent leur bloc ; ceux d'un bloc disparu sont oubliés.
      const debuts = new Set(blocs.map((b) => b.debut));
      const suivis = new Map<number, boolean>();
      for (const [debut, ouvert] of choix) {
        const ici = tr.changes.mapPos(debut, 1);
        if (debuts.has(ici)) suivis.set(ici, ouvert);
      }
      choix = suivis;
      change = true;
    }
    for (const effet of tr.effects) {
      if (!effet.is(basculerRepliable)) continue;
      choix = new Map(choix).set(effet.value.debut, effet.value.ouvert);
      change = true;
    }
    if (tr.docChanged || tr.selection) {
      // Le curseur arrive dans un contenu caché (recherche, plan, saisie) : le bloc s'ouvre.
      for (const bloc of blocs) {
        if (estOuvert(bloc, choix)) continue;
        if (tr.state.selection.ranges.some((r) => r.head > bloc.finEntete && r.head < bloc.fin)) {
          choix = new Map(choix).set(bloc.debut, true);
          change = true;
        }
      }
    }
    if (!change && !tr.selection) return valeur;
    const suivante = calculer(tr.state, blocs, choix);
    return !change && suivante.signature === valeur.signature ? valeur : suivante;
  },
  provide: (c) => [
    EditorView.decorations.from(c, (v) => v.decos),
    EditorView.atomicRanges.from(c, (v) => () => v.caches),
  ],
});

/** Blocs repliables de la note et leur état, dans l'ordre. */
export function repliables(etat: EditorState): (Repliable & { ouvert: boolean })[] {
  const valeur = etat.field(champ, false);
  return valeur ? valeur.blocs.map((bloc) => ({ ...bloc, ouvert: estOuvert(bloc, valeur.choix) })) : [];
}

/** Plus petit bloc repliable qui contient `position`. */
export function repliableA(etat: EditorState, position: number): (Repliable & { ouvert: boolean }) | null {
  return (
    repliables(etat)
      .filter((bloc) => bloc.debut <= position && position <= bloc.fin)
      .pop() ?? null
  );
}

/** Où va le curseur qui était dans le bloc : sur la ligne qui le suit, hors de ses balises. */
const apres = (etat: EditorState, bloc: Repliable) => Math.min(bloc.fin + 1, etat.doc.length);
/** Début et fin du contenu, hors des balises. */
const debutContenu = (bloc: Repliable) => Math.min(bloc.finEntete + 1, bloc.debutFin);
const finContenu = (bloc: Repliable) => Math.max(bloc.finEntete + 1, bloc.debutFin - 1);

function basculer(vue: EditorView, bloc: Repliable & { ouvert: boolean }) {
  // Le curseur ne reste ni dans ce qui disparaît, il rouvrirait aussitôt le bloc, ni sur la
  // ligne de `</details>`, qui montrerait sa balise à la prochaine ouverture.
  const { head } = vue.state.selection.main;
  const dedans = head > bloc.finEntete && head <= bloc.fin;
  vue.dispatch({
    effects: basculerRepliable.of({ debut: bloc.debut, ouvert: !bloc.ouvert }),
    selection: dedans ? { anchor: apres(vue.state, bloc) } : undefined,
  });
}

/** Ouvre ou ferme tous les blocs repliables de la note. */
export function basculerRepliables(vue: EditorView, ouvert: boolean) {
  const tous = repliables(vue.state);
  const effets = tous.filter((bloc) => bloc.ouvert !== ouvert).map((bloc) => basculerRepliable.of({ debut: bloc.debut, ouvert }));
  if (effets.length === 0) return;
  const { head } = vue.state.selection.main;
  const autour = tous.find((bloc) => head > bloc.finEntete && head <= bloc.fin);
  vue.dispatch({ effects: effets, selection: autour ? { anchor: apres(vue.state, autour) } : undefined });
}

/** Bloc repliable vide, prêt à être inséré dans une note. */
export function blocRepliable(titre: string, contenu: string): string {
  return `<details>\n<summary>${titre}</summary>\n\n${contenu}\n\n</details>`;
}

const styles = EditorView.baseTheme({
  ".cm-repliable": {
    borderLeft: "1px solid var(--bord)",
    borderRight: "1px solid var(--bord)",
    paddingLeft: "14px",
    paddingRight: "14px",
  },
  ".cm-repliable-entete:not(.cm-repliable-source)": { cursor: "pointer" },
  ".cm-repliable-entete": {
    borderTop: "1px solid var(--bord)",
    borderTopLeftRadius: "8px",
    borderTopRightRadius: "8px",
    paddingTop: "4px",
    paddingBottom: "4px",
    backgroundColor: "var(--fond-lateral)",
  },
  ".cm-repliable-entete-suite": { paddingBottom: "4px", backgroundColor: "var(--fond-lateral)" },
  ".cm-repliable-entete.cm-repliable-source": { paddingBottom: "0" },
  ".cm-repliable-entete.cm-repliable-source.cm-repliable-bas": { paddingBottom: "4px" },
  ".cm-repliable-bas": {
    borderBottom: "1px solid var(--bord)",
    borderBottomLeftRadius: "8px",
    borderBottomRightRadius: "8px",
  },
  ".cm-repliable-source": { color: "var(--texte-discret)", fontFamily: "var(--police-code)", fontSize: "0.88em" },
  ".cm-repliable-mince": { fontSize: "0.4em" },
  ".cm-repliable-bouton": {
    display: "inline-flex",
    alignItems: "center",
    gap: "6px",
    fontWeight: "600",
    cursor: "pointer",
    userSelect: "none",
    "-webkit-user-select": "none",
  },
  ".cm-repliable-bouton svg": {
    fill: "none",
    stroke: "var(--accent)",
    strokeWidth: "2.2",
    strokeLinecap: "round",
    strokeLinejoin: "round",
    flexShrink: "0",
  },
  ".cm-repliable-bouton:hover": { color: "var(--accent)" },
});

// Un clic n'importe où sur la barre du titre ouvre ou ferme le bloc, et un clic sur le bord bas
// de la carte pose le curseur à la fin du contenu : les balises ne se montrent qu'au clavier.
const clics = EditorView.domEventHandlers({
  mousedown(e, vue) {
    if (e.button !== 0 || e.shiftKey || !(e.target instanceof Element)) return false;
    const ligne = e.target.closest(".cm-line");
    if (!ligne?.classList.contains("cm-repliable") || ligne.classList.contains("cm-repliable-source")) return false;
    const position = vue.posAtDOM(ligne);
    if (ligne.classList.contains("cm-repliable-entete")) {
      const bloc = repliables(vue.state).find((b) => b.debut === position);
      if (!bloc) return false;
      e.preventDefault();
      basculer(vue, bloc);
      return true;
    }
    if (ligne.classList.contains("cm-repliable-bas")) {
      const bloc = repliables(vue.state).find((b) => b.debutFin === position);
      if (!bloc) return false;
      e.preventDefault();
      vue.dispatch({ selection: { anchor: finContenu(bloc) } });
      vue.focus();
      return true;
    }
    return false;
  },
});

// Effacer à côté d'une carte fermée emporterait d'un coup tout son contenu caché, sans rien en
// montrer : la carte s'ouvre à la place, et la touche suivante efface ce qu'on voit.
const garde = EditorState.transactionFilter.of((tr) => {
  if (!tr.docChanged || !tr.isUserEvent("delete") || tr.isUserEvent("delete.selection") || tr.isUserEvent("delete.cut")) return tr;
  const valeur = tr.startState.field(champ, false);
  if (!valeur) return tr;
  let touche: Repliable | undefined;
  tr.changes.iterChangedRanges((de, a) => {
    touche ??= valeur.blocs.find((bloc) => !estOuvert(bloc, valeur.choix) && de < bloc.fin && a > bloc.finEntete);
  });
  if (!touche) return tr;
  return {
    effects: basculerRepliable.of({ debut: touche.debut, ouvert: true }),
    selection: { anchor: tr.isUserEvent("delete.forward") ? debutContenu(touche) : finContenu(touche) },
  };
});

/** Blocs repliables `<details>` : carte fermée par défaut, qui s'ouvre d'un clic sur sa barre de titre. */
export function repliable(): Extension {
  return [champ, clics, garde, styles];
}
