import { touchePrincipale } from "../plateforme";
// Édition visuelle des tableaux : le bloc Markdown est remplacé par une grille éditable.
// Chaque modification réécrit le source du tableau, aligné, dans le document.

import { redo, undo } from "@codemirror/commands";
import { ensureSyntaxTree, syntaxTree } from "@codemirror/language";
import type { ChangeSpec, EditorState } from "@codemirror/state";
import { EditorView, WidgetType } from "@codemirror/view";
import {
  aligner,
  type Alignement,
  analyser,
  deplacerColonne,
  deplacerLigne,
  formater,
  insererColonne,
  insererLigne,
  supprimerColonne,
  supprimerLigne,
  type Tableau,
  trier,
} from "../tableaux/modele";
import { borner, type Largeurs } from "../tableaux/largeurs";
import { liensDeLigne } from "./liens-internes";
import { morceaux, peutEtreMisEnForme } from "../tableaux/enligne";
import { tr } from "../langue";

export interface EntreeMenu {
  libelle: string;
  action: () => void;
  /** Trace un séparateur au-dessus de l'entrée. */
  separateur?: boolean;
  /** Affiche une coche devant l'entrée (choix courant d'une liste). */
  coche?: boolean;
}

export type OuvrirMenu = (x: number, y: number, entrees: EntreeMenu[]) => void;

/** Liens internes `[[note]]` dans les cellules : la note existe-t-elle, et comment l'ouvrir. */
export interface LiensTableau {
  existe: (etat: EditorState, cible: string) => boolean;
  ouvrir: (etat: EditorState, cible: string) => void;
}

/** Largeurs de colonnes choisies à la main : où les relire et les garder. */
export interface LargeursTableau {
  lire: (etat: EditorState, entetes: string[]) => Largeurs | null;
  ecrire: (etat: EditorState, entetes: string[], largeurs: Largeurs) => void;
}

interface Hote extends HTMLElement {
  vue?: EditorView;
  liens?: LiensTableau;
  largeurs?: LargeursTableau;
  /** Source Markdown actuellement représenté par la grille. */
  source: string;
  alignements: Alignement[];
  tri?: { colonne: number; sens: 1 | -1 };
}

const ALIGNEMENT_CSS = { gauche: "left", centre: "center", droite: "right" } as const;

const texteDe = (cellule: Element) =>
  (cellule.textContent ?? "")
    .replace(/ /g, " ")
    .replace(/\s*\n\s*/g, " ")
    .trim();

const cellulesDe = (hote: Hote) => [...hote.querySelectorAll<HTMLElement>(".cm-cellule")];

/** Reconstitue le tableau à partir de ce qui est affiché. */
function lire(hote: Hote): Tableau {
  const n = hote.alignements.length;
  const textes = cellulesDe(hote).map(texteDe);
  const lignes: string[][] = [];
  for (let i = n; i < textes.length; i += n) lignes.push(textes.slice(i, i + n));
  return { entetes: textes.slice(0, n), alignements: [...hote.alignements], lignes };
}

function creerCellule(): HTMLElement {
  const cellule = document.createElement("div");
  cellule.className = "cm-cellule";
  // Texte brut uniquement : pas de mise en forme collée ni de balises dans la cellule.
  cellule.setAttribute("contenteditable", "plaintext-only");
  cellule.spellcheck = false;
  return cellule;
}

const CLASSES: Record<string, string> = {
  marque: "cm-crochet",
  code: "cm-code-en-ligne",
  gras: "cm-gras",
  italique: "cm-italique",
  barre: "cm-barre",
};

function morceau(classe: string, contenu: string, cible?: string): HTMLElement {
  const element = document.createElement("span");
  element.className = classe;
  element.textContent = contenu;
  if (cible !== undefined) element.dataset.interne = cible;
  return element;
}

/** Code, gras, italique et barré d'un passage sans lien. */
function miseEnForme(texte: string): (string | HTMLElement)[] {
  if (!peutEtreMisEnForme(texte)) return texte === "" ? [] : [texte];
  return morceaux(texte).map((m) => (m.genre === "texte" ? m.texte : morceau(CLASSES[m.genre], m.texte)));
}

/**
 * Montre les liens `[[note]]` et la mise en forme d'une cellule comme dans le reste de la note.
 * Les signes Markdown restent dans le texte de la cellule, seulement masqués : ce qu'on lit dans
 * la grille est toujours le source.
 */
function decorer(hote: Hote, cellule: HTMLElement) {
  const texte = cellule.textContent ?? "";
  const liens = hote.liens && hote.vue && texte.includes("[[") ? liensDeLigne(texte) : [];
  const contenu: (string | HTMLElement)[] = [];
  let position = 0;
  for (const lien of liens) {
    contenu.push(...miseEnForme(texte.slice(position, lien.debut)));
    const classe = hote.liens!.existe(hote.vue!.state, lien.cible) ? "cm-lien cm-lien-interne" : "cm-lien cm-lien-interne cm-lien-absent";
    contenu.push(
      morceau("cm-crochet", texte.slice(lien.debut, lien.debutTexte)),
      morceau(classe, texte.slice(lien.debutTexte, lien.finTexte), lien.cible),
      morceau("cm-crochet", texte.slice(lien.finTexte, lien.fin)),
    );
    position = lien.fin;
  }
  contenu.push(...miseEnForme(texte.slice(position)));
  if (contenu.every((m) => typeof m === "string")) {
    // Une cellule sans lien ni mise en forme redevient du texte simple.
    if (cellule.firstElementChild) cellule.textContent = texte;
    return;
  }
  cellule.replaceChildren(...contenu);
}

const entetesDe = (hote: Hote) => cellulesDe(hote).slice(0, hote.alignements.length).map(texteDe);

/** Donne à chaque colonne sa largeur choisie ; `null` la laisse à sa largeur naturelle. */
function appliquerLargeurs(hote: Hote, largeurs: Largeurs | null) {
  const n = hote.alignements.length;
  cellulesDe(hote).forEach((cellule, i) => {
    const largeur = largeurs?.[i % n] ?? null;
    cellule.style.width = largeur === null ? "" : `${largeur}px`;
    cellule.style.minWidth = largeur === null ? "" : "0";
    cellule.style.boxSizing = largeur === null ? "" : "border-box";
  });
}

const largeursGardees = (hote: Hote) => (hote.vue && hote.largeurs?.lire(hote.vue.state, entetesDe(hote))) || null;

/** Glisser la poignée d'une colonne change sa largeur ; un double-clic lui rend sa largeur naturelle. */
function creerPoignee(hote: Hote, colonne: number): HTMLElement {
  const poignee = document.createElement("div");
  poignee.className = "cm-poignee";
  poignee.title = tr("Glisser pour changer la largeur, double-clic pour la largeur naturelle");
  const fixer = (largeur: number | null, garder: boolean) => {
    const n = hote.alignements.length;
    const largeurs: Largeurs = [...(largeursGardees(hote) ?? Array<number | null>(n).fill(null))];
    largeurs[colonne] = largeur === null ? null : borner(largeur);
    appliquerLargeurs(hote, largeurs);
    if (garder && hote.vue) hote.largeurs?.ecrire(hote.vue.state, entetesDe(hote), largeurs);
    return largeurs;
  };
  poignee.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    e.preventDefault();
    e.stopPropagation();
    const cellule = cellulesDe(hote)[colonne];
    const depart = cellule.getBoundingClientRect().width;
    const x0 = e.clientX;
    let derniere: number | null = null;
    hote.classList.add("cm-redimensionne");
    const bouger = (m: PointerEvent) => {
      derniere = depart + (m.clientX - x0);
      // Pendant le geste, rien n'est écrit : seule la largeur finale est gardée.
      const n = hote.alignements.length;
      cellulesDe(hote).forEach((c, i) => {
        if (i % n !== colonne) return;
        c.style.width = `${borner(derniere!)}px`;
        c.style.minWidth = "0";
        c.style.boxSizing = "border-box";
      });
    };
    const lacher = () => {
      hote.classList.remove("cm-redimensionne");
      window.removeEventListener("pointermove", bouger);
      window.removeEventListener("pointerup", lacher);
      if (derniere !== null) fixer(derniere, true);
    };
    window.addEventListener("pointermove", bouger);
    window.addEventListener("pointerup", lacher);
  });
  poignee.addEventListener("dblclick", (e) => {
    e.preventDefault();
    e.stopPropagation();
    fixer(null, true);
  });
  return poignee;
}

function indicateurTri(hote: Hote, colonne: number): string {
  if (hote.tri?.colonne !== colonne) return "↕";
  return hote.tri.sens === 1 ? "↑" : "↓";
}

/** Met la grille en accord avec le tableau, en touchant le moins possible au DOM. */
function rendre(hote: Hote, tableau: Tableau, source: string) {
  hote.source = source;
  hote.alignements = [...tableau.alignements];
  const n = tableau.entetes.length;
  const table = hote.querySelector("table")!;
  const rangs = [tableau.entetes, ...tableau.lignes];

  const conforme =
    table.rows.length === rangs.length && [...table.rows].every((rang) => rang.cells.length === n);
  if (!conforme) {
    table.replaceChildren();
    const tete = table.createTHead().insertRow();
    for (let c = 0; c < n; c++) {
      const th = document.createElement("th");
      const tri = document.createElement("button");
      tri.type = "button";
      tri.className = "cm-tri";
      tri.tabIndex = -1;
      th.append(creerCellule(), tri, creerPoignee(hote, c));
      tete.append(th);
    }
    const corps = table.createTBody();
    for (let l = 0; l < tableau.lignes.length; l++) {
      const rang = corps.insertRow();
      for (let c = 0; c < n; c++) rang.insertCell().append(creerCellule());
    }
  }

  const actif = document.activeElement;
  cellulesDe(hote).forEach((cellule, i) => {
    const valeur = rangs[Math.floor(i / n)][i % n];
    // La cellule en cours de saisie n'est pas réécrite tant que son contenu correspond.
    if (texteDe(cellule) !== valeur || (cellule !== actif && cellule.textContent !== valeur)) {
      cellule.textContent = valeur;
    }
    // La cellule en cours de saisie garde son texte tel quel : ses liens sont montrés quand on la quitte.
    if (cellule !== actif) decorer(hote, cellule);
    const alignement = tableau.alignements[i % n];
    cellule.style.textAlign = alignement ? ALIGNEMENT_CSS[alignement] : "";
  });
  appliquerLargeurs(hote, largeursGardees(hote));
  hote.querySelectorAll<HTMLButtonElement>(".cm-tri").forEach((bouton, c) => {
    bouton.textContent = indicateurTri(hote, c);
    bouton.title = tr("Trier selon cette colonne");
    bouton.setAttribute("aria-label", tr("Trier selon cette colonne"));
  });
}

function placerCurseur(cellule: HTMLElement) {
  cellule.focus();
  const selection = cellule.ownerDocument.getSelection();
  if (!selection) return;
  const plage = cellule.ownerDocument.createRange();
  plage.selectNodeContents(cellule);
  plage.collapse(false);
  selection.removeAllRanges();
  selection.addRange(plage);
}

/** Remplace le source du tableau dans le document. Renvoie la position du tableau, ou `null`. */
function ecrire(hote: Hote, vue: EditorView, nouveau: string): number | null {
  const from = vue.posAtDOM(hote);
  const to = from + hote.source.length;
  if (vue.state.sliceDoc(from, to) !== hote.source) return null;
  if (nouveau !== hote.source) {
    vue.dispatch({ changes: { from, to, insert: nouveau }, userEvent: "input.tableau" });
  }
  return from;
}

/** Retrouve la grille du tableau situé à `position`, même si le DOM a été reconstruit. */
function hoteA(vue: EditorView, position: number, connu: Hote): Hote | null {
  if (connu.isConnected) return connu;
  for (const candidat of vue.contentDOM.querySelectorAll<HTMLElement>(".cm-tableau")) {
    if (vue.posAtDOM(candidat) === position) return candidat as Hote;
  }
  return null;
}

/** Applique un nouveau tableau puis place le curseur dans la cellule voulue (rang 0 = en-tête). */
function appliquer(hote: Hote, vue: EditorView, tableau: Tableau, cible?: { rang: number; colonne: number }) {
  const position = ecrire(hote, vue, formater(tableau));
  if (position === null || !cible) return;
  const grille = hoteA(vue, position, hote);
  if (!grille) return;
  const n = tableau.entetes.length;
  const rang = Math.max(0, Math.min(cible.rang, tableau.lignes.length));
  const colonne = Math.max(0, Math.min(cible.colonne, n - 1));
  const cellule = cellulesDe(grille)[rang * n + colonne];
  if (cellule) placerCurseur(cellule);
}

function sortir(hote: Hote, vue: EditorView, apres: boolean) {
  const from = vue.posAtDOM(hote);
  const to = from + hote.source.length;
  const position = apres ? Math.min(to + 1, vue.state.doc.length) : Math.max(from - 1, 0);
  vue.dispatch({ selection: { anchor: position }, scrollIntoView: true });
  vue.focus();
}

function entreesMenu(hote: Hote, vue: EditorView, rang: number, colonne: number): EntreeMenu[] {
  const t = lire(hote);
  const n = t.entetes.length;
  const ligne = rang - 1; // indice dans le corps, -1 pour l'en-tête
  const cible = (r: number, c: number) => ({ rang: r, colonne: c });
  const entrees: EntreeMenu[] = [];
  const ajouter = (libelle: string, action: () => void, separateur = false) =>
    entrees.push({ libelle, action, separateur });

  if (ligne >= 0) {
    ajouter(tr("Insérer une ligne au-dessus"), () => appliquer(hote, vue, insererLigne(t, ligne), cible(rang, colonne)));
  }
  ajouter(tr("Insérer une ligne en dessous"), () =>
    appliquer(hote, vue, insererLigne(t, ligne + 1), cible(rang + 1, colonne)),
  );
  ajouter(tr("Insérer une colonne à gauche"), () =>
    appliquer(hote, vue, insererColonne(t, colonne), cible(rang, colonne)),
  );
  ajouter(tr("Insérer une colonne à droite"), () =>
    appliquer(hote, vue, insererColonne(t, colonne + 1), cible(rang, colonne + 1)),
  );

  let premier = true;
  const deplacement = (libelle: string, action: () => void) => {
    ajouter(libelle, action, premier);
    premier = false;
  };
  if (ligne > 0) {
    deplacement(tr("Déplacer la ligne vers le haut"), () =>
      appliquer(hote, vue, deplacerLigne(t, ligne, ligne - 1), cible(rang - 1, colonne)),
    );
  }
  if (ligne >= 0 && ligne < t.lignes.length - 1) {
    deplacement(tr("Déplacer la ligne vers le bas"), () =>
      appliquer(hote, vue, deplacerLigne(t, ligne, ligne + 1), cible(rang + 1, colonne)),
    );
  }
  if (colonne > 0) {
    deplacement(tr("Déplacer la colonne vers la gauche"), () =>
      appliquer(hote, vue, deplacerColonne(t, colonne, colonne - 1), cible(rang, colonne - 1)),
    );
  }
  if (colonne < n - 1) {
    deplacement(tr("Déplacer la colonne vers la droite"), () =>
      appliquer(hote, vue, deplacerColonne(t, colonne, colonne + 1), cible(rang, colonne + 1)),
    );
  }

  const alignements: [string, Alignement][] = [
    [tr("Aligner à gauche"), "gauche"],
    [tr("Centrer"), "centre"],
    [tr("Aligner à droite"), "droite"],
  ];
  alignements.forEach(([libelle, alignement], i) =>
    ajouter(libelle, () => appliquer(hote, vue, aligner(t, colonne, alignement), cible(rang, colonne)), i === 0),
  );

  if (ligne >= 0) {
    ajouter(
      tr("Supprimer la ligne"),
      () => appliquer(hote, vue, supprimerLigne(t, ligne), cible(Math.min(rang, t.lignes.length - 1), colonne)),
      true,
    );
  }
  if (n > 1) {
    ajouter(
      tr("Supprimer la colonne"),
      () => appliquer(hote, vue, supprimerColonne(t, colonne), cible(rang, Math.min(colonne, n - 2))),
      ligne < 0,
    );
  }
  ajouter(tr("Supprimer le tableau"), () => {
    const from = vue.posAtDOM(hote);
    const to = from + hote.source.length;
    if (vue.state.sliceDoc(from, to) !== hote.source) return;
    vue.dispatch({ changes: { from, to, insert: "" }, selection: { anchor: from } });
    vue.focus();
  });
  return entrees;
}

function installer(hote: Hote, vue: EditorView, menu: OuvrirMenu) {
  const position = (cellule: HTMLElement) => {
    const index = cellulesDe(hote).indexOf(cellule);
    const n = hote.alignements.length;
    return { index, rang: Math.floor(index / n), colonne: index % n, n };
  };
  const celluleDe = (cible: EventTarget | null) =>
    cible instanceof Element ? (cible.closest<HTMLElement>(".cm-cellule") ?? cible.closest("th, td")?.querySelector<HTMLElement>(".cm-cellule") ?? null) : null;

  hote.addEventListener("input", () => {
    hote.tri = undefined;
    ecrire(hote, vue, formater(lire(hote)));
  });

  hote.addEventListener("beforeinput", (e) => {
    // L'annulation passe par l'historique de l'éditeur, qui connaît aussi les opérations de structure.
    if (e.inputType === "historyUndo" || e.inputType === "historyRedo") {
      e.preventDefault();
      (e.inputType === "historyUndo" ? undo : redo)(vue);
    } else if (e.inputType === "insertParagraph" || e.inputType === "insertLineBreak") {
      e.preventDefault();
    }
  });

  hote.addEventListener("keydown", (e) => {
    const cellule = celluleDe(e.target);
    if (!cellule || e.isComposing) return;
    const { index, rang, colonne, n } = position(cellule);
    const t = () => lire(hote);
    const dernierRang = cellulesDe(hote).length / n - 1;

    if (e.key === "Tab") {
      e.preventDefault();
      if (e.shiftKey) {
        if (index > 0) placerCurseur(cellulesDe(hote)[index - 1]);
      } else if (index < cellulesDe(hote).length - 1) {
        placerCurseur(cellulesDe(hote)[index + 1]);
      } else {
        appliquer(hote, vue, insererLigne(t(), dernierRang), { rang: dernierRang + 1, colonne: 0 });
      }
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (colonne === n - 1) {
        // En fin de ligne : nouvelle ligne juste en dessous.
        appliquer(hote, vue, insererLigne(t(), rang), { rang: rang + 1, colonne: 0 });
      } else if (rang < dernierRang) {
        placerCurseur(cellulesDe(hote)[index + n]);
      } else {
        appliquer(hote, vue, insererLigne(t(), dernierRang), { rang: dernierRang + 1, colonne });
      }
    } else if ((e.key === "ArrowUp" || e.key === "ArrowDown") && !e.shiftKey && !e.altKey && !e.metaKey) {
      e.preventDefault();
      const bas = e.key === "ArrowDown";
      const voisin = cellulesDe(hote)[index + (bas ? n : -n)];
      if (voisin) placerCurseur(voisin);
      else sortir(hote, vue, bas);
    } else if (e.key === "Escape") {
      e.preventDefault();
      sortir(hote, vue, true);
    }
  });

  hote.addEventListener("paste", (e) => {
    if (!celluleDe(e.target)) return;
    e.preventDefault();
    e.stopPropagation();
    const texte = (e.clipboardData?.getData("text/plain") ?? "").replace(/\s*[\r\n\t]+\s*/g, " ").trim();
    if (texte) document.execCommand("insertText", false, texte);
  });

  hote.addEventListener("click", (e) => {
    const bouton = e.target instanceof Element ? e.target.closest<HTMLElement>(".cm-tri") : null;
    if (!bouton) return;
    const colonne = [...hote.querySelectorAll(".cm-tri")].indexOf(bouton);
    const sens = hote.tri?.colonne === colonne && hote.tri.sens === 1 ? -1 : 1;
    hote.tri = { colonne, sens };
    const trie = trier(lire(hote), colonne, sens);
    if (ecrire(hote, vue, formater(trie)) !== null) rendre(hote, trie, formater(trie));
  });

  hote.addEventListener("focusout", (e) => {
    const cellule = celluleDe(e.target);
    if (cellule) decorer(hote, cellule);
  });

  hote.addEventListener("mousedown", (e) => {
    // Un clic dans la marge d'une case place le curseur dans sa cellule.
    if (e.target instanceof Element && e.target.closest(".cm-tri, .cm-poignee")) {
      e.preventDefault();
      return;
    }
    // Un lien s'ouvre au clic ; dans la cellule en cours de saisie, le clic place le curseur et Cmd+clic ouvre.
    const lien = e.button === 0 && e.target instanceof Element ? e.target.closest<HTMLElement>(".cm-lien-interne") : null;
    if (lien?.dataset.interne && (touchePrincipale(e) || lien.closest(".cm-cellule") !== document.activeElement)) {
      e.preventDefault();
      hote.liens?.ouvrir(vue.state, lien.dataset.interne);
      return;
    }
    const cellule = celluleDe(e.target);
    if (cellule && e.target !== cellule && !cellule.contains(e.target as Node)) {
      e.preventDefault();
      placerCurseur(cellule);
    }
  });

  hote.addEventListener("contextmenu", (e) => {
    const cellule = celluleDe(e.target);
    if (!cellule) return;
    e.preventDefault();
    const { rang, colonne } = position(cellule);
    menu(e.clientX, e.clientY, entreesMenu(hote, vue, rang, colonne));
  });
}

export class TableauWidget extends WidgetType {
  constructor(
    readonly source: string,
    readonly menu: OuvrirMenu,
    readonly liens?: LiensTableau,
    /** Lesquelles des notes liées existent : la grille est redessinée quand cela change. */
    readonly existences = "",
    readonly largeurs?: LargeursTableau,
  ) {
    super();
  }

  override eq(autre: TableauWidget) {
    return autre.source === this.source && autre.existences === this.existences;
  }

  toDOM(vue: EditorView) {
    const hote = document.createElement("div") as unknown as Hote;
    hote.className = "cm-tableau";
    hote.setAttribute("contenteditable", "false");
    hote.append(document.createElement("table"));
    hote.alignements = [];
    hote.vue = vue;
    hote.liens = this.liens;
    hote.largeurs = this.largeurs;
    installer(hote, vue, this.menu);
    rendre(hote, analyser(this.source)!, this.source);
    return hote;
  }

  override updateDOM(dom: HTMLElement) {
    const tableau = analyser(this.source);
    if (!tableau || !dom.classList.contains("cm-tableau")) return false;
    (dom as Hote).liens = this.liens;
    (dom as Hote).largeurs = this.largeurs;
    rendre(dom as Hote, tableau, this.source);
    return true;
  }

  override get estimatedHeight() {
    return this.source.split("\n").length * 30;
  }

  override ignoreEvent() {
    return true;
  }
}

/** Modifications qui réalignent le source de tous les tableaux du document. */
export function reformaterTableaux(etat: EditorState): ChangeSpec[] {
  const doc = etat.doc;
  const modifications: ChangeSpec[] = [];
  (ensureSyntaxTree(etat, doc.length, 200) ?? syntaxTree(etat)).iterate({
    enter(ref) {
      if (ref.name === "FencedCode" || ref.name === "Frontmatter") return false;
      if (ref.name !== "Table") return;
      const { from, to } = ref;
      if (from !== doc.lineAt(from).from || to !== doc.lineAt(to).to) return false;
      const source = doc.sliceString(from, to);
      const tableau = analyser(source);
      if (tableau) {
        const aligne = formater(tableau);
        if (aligne !== source) modifications.push({ from, to, insert: aligne });
      }
      return false;
    },
  });
  return modifications;
}

/**
 * Texte à insérer et position du curseur pour placer un bloc sur ses propres lignes.
 * Avec `apresLaLigne`, un curseur posé au milieu d'une ligne ne la coupe pas : le bloc la suit.
 */
export function insertionBloc(
  etat: EditorState,
  bloc: string,
  apresLaLigne = false,
): { changes: ChangeSpec; selection: { anchor: number } } {
  const doc = etat.doc;
  let { from, to } = etat.selection.main;
  if (apresLaLigne && from === to && from !== doc.lineAt(from).from) from = to = doc.lineAt(from).to;
  const avant = doc.lineAt(from);
  const apres = doc.lineAt(to);

  let prefixe = "";
  if (from !== avant.from) prefixe = "\n\n";
  else if (avant.number > 1 && doc.line(avant.number - 1).text.trim() !== "") prefixe = "\n";

  // Une ligne vide doit séparer le bloc de ce qui suit ; le saut de ligne existant compte.
  let suffixe = "\n";
  if (to !== apres.to) suffixe = "\n\n";
  else if (apres.number < doc.lines && doc.line(apres.number + 1).text.trim() === "") suffixe = "";

  const texte = prefixe + bloc + suffixe;
  const fin = from + texte.length;
  return {
    changes: { from, to, insert: texte },
    // Sans suffixe, une ligne vide suit déjà le bloc : le curseur s'y place.
    selection: { anchor: suffixe === "" ? fin + 1 : fin },
  };
}

export const stylesTableau = EditorView.baseTheme({
  ".cm-tableau": { padding: "6px 0", overflowX: "auto", cursor: "default" },
  ".cm-tableau table": {
    borderCollapse: "separate",
    borderSpacing: "0",
    fontSize: "0.93em",
    lineHeight: "1.45",
    border: "1px solid var(--bord)",
    borderRadius: "8px",
    overflow: "hidden",
  },
  ".cm-tableau th, .cm-tableau td": {
    borderRight: "1px solid var(--bord)",
    borderBottom: "1px solid var(--bord)",
    padding: "0",
    verticalAlign: "top",
    cursor: "text",
  },
  ".cm-tableau tr > :last-child": { borderRight: "none" },
  ".cm-tableau tbody tr:last-child td": { borderBottom: "none" },
  ".cm-tableau tbody tr:nth-child(even) td": { backgroundColor: "var(--code-fond)" },
  ".cm-tableau th": { backgroundColor: "var(--fond-lateral)", fontWeight: "600", position: "relative" },
  ".cm-tableau tbody tr:hover td": { backgroundColor: "var(--accent-doux)" },
  ".cm-cellule": {
    minWidth: "64px",
    minHeight: "1.45em",
    padding: "4px 10px",
    outline: "none",
    whiteSpace: "pre-wrap",
    // Un mot n'est coupé que s'il dépasse la colonne : une colonne libre garde ses mots entiers.
    // (l'éditeur, lui, coupe partout : les deux propriétés sont redonnées ici.)
    wordBreak: "normal",
    overflowWrap: "break-word",
    userSelect: "text",
    "-webkit-user-select": "text",
  },
  ".cm-tableau th .cm-cellule": { paddingRight: "24px" },
  // Les crochets d'un lien ne se voient que dans la cellule en cours de saisie.
  ".cm-cellule .cm-crochet": { display: "none" },
  ".cm-cellule:focus .cm-crochet": { display: "inline", color: "var(--texte-discret)" },
  ".cm-cellule:not(:focus) .cm-lien-interne": { cursor: "pointer" },
  ".cm-tableau th:focus-within, .cm-tableau td:focus-within": {
    boxShadow: "inset 0 0 0 2px var(--accent)",
  },
  ".cm-poignee": {
    position: "absolute",
    top: "0",
    bottom: "0",
    right: "-3px",
    width: "7px",
    zIndex: "2",
    cursor: "col-resize",
  },
  ".cm-poignee:hover, .cm-redimensionne .cm-poignee:active": {
    backgroundColor: "color-mix(in srgb, var(--accent) 45%, transparent)",
  },
  ".cm-tableau.cm-redimensionne": { userSelect: "none", cursor: "col-resize" },
  ".cm-tri": {
    position: "absolute",
    top: "3px",
    right: "3px",
    width: "18px",
    height: "20px",
    padding: "0",
    border: "none",
    background: "transparent",
    color: "var(--texte-discret)",
    fontSize: "11px",
    cursor: "pointer",
    opacity: "0",
  },
  ".cm-tableau th:hover .cm-tri, .cm-tri:focus-visible": { opacity: "1" },
});
