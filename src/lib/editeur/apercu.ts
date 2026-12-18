import { touchePrincipale } from "../plateforme";
// Live preview : le Markdown est rendu en place, et la syntaxe d'un élément
// réapparaît quand le curseur ou la sélection touche sa ligne.

import { syntaxTree } from "@codemirror/language";
import { type EditorState, type Extension, type Range, StateEffect, StateField } from "@codemirror/state";
import { Decoration, type DecorationSet, EditorView, WidgetType } from "@codemirror/view";
import type { SyntaxNode, SyntaxNodeRef, Tree } from "@lezer/common";
import { analyser } from "../tableaux/modele";
import { liensDeLigne, tagsDeLigne } from "./liens-internes";
import { DiagrammeWidget, type Exporter, stylesMermaid } from "./mermaid";
import { type OuvrirMenu, stylesTableau, TableauWidget, type LargeursTableau } from "./tableau";
import { tr } from "../langue";

export interface OptionsApercu {
  /** Adresse affichable d'une image locale, ou `null` si elle ne doit pas être rendue. */
  urlImage: (etat: EditorState, src: string) => string | null;
  /** Ouvre la cible d'un lien cliqué. */
  ouvrirLien: (etat: EditorState, url: string) => void;
  /** Affiche un menu contextuel (tableaux). */
  menu: OuvrirMenu;
  /** Enregistre un fichier exporté (diagrammes). */
  exporter: Exporter;
  /** Signale une erreur à l'utilisateur. */
  signaler: (erreur: unknown) => void;
  /** Liens internes `[[note]]` : la note visée existe-t-elle, et comment l'ouvrir. */
  lienInterne?: {
    existe: (etat: EditorState, cible: string) => boolean;
    ouvrir: (etat: EditorState, cible: string) => void;
  };
  /** Largeurs de colonnes des tableaux, choisies à la main. */
  largeurs?: LargeursTableau;
  /** Ouvre la vue d'un tag cliqué. */
  ouvrirTag?: (tag: string) => void;
}

/** À envoyer à l'éditeur quand la liste des notes change : les liens internes sont réévalués. */
export const actualiserApercu = StateEffect.define<null>();

/** Vrai si la position est dans du code, l'en-tête YAML, une adresse ou un lien Markdown. */
function horsTexte(arbre: Tree, position: number): boolean {
  let noeud: SyntaxNode | null = arbre.resolveInner(position, 1);
  for (; noeud; noeud = noeud.parent) {
    if (/^(FencedCode|CodeBlock|InlineCode|Frontmatter|URL|Image|HTMLBlock|HTMLTag|Comment|CommentBlock)$/.test(noeud.name)) {
      return true;
    }
    if (noeud.name === "Link" && noeud.getChild("URL")) return true;
  }
  return false;
}

// --- Widgets ---

class Puce extends WidgetType {
  override eq() {
    return true;
  }
  toDOM() {
    const puce = document.createElement("span");
    puce.className = "cm-puce";
    puce.textContent = "•";
    return puce;
  }
}

/** Texte d'un marqueur de tâche après bascule : `[ ]` devient `[x]` et inversement. */
export function basculerCase(marqueur: string): string {
  return marqueur === "[ ]" ? "[x]" : "[ ]";
}

class Case extends WidgetType {
  constructor(readonly cochee: boolean) {
    super();
  }
  override eq(autre: Case) {
    return autre.cochee === this.cochee;
  }
  toDOM(vue: EditorView) {
    const case_ = document.createElement("input");
    case_.type = "checkbox";
    case_.className = "cm-case";
    case_.checked = this.cochee;
    case_.setAttribute("aria-label", this.cochee ? tr("Tâche terminée") : tr("Tâche à faire"));
    case_.addEventListener("mousedown", (e) => e.preventDefault());
    case_.addEventListener("click", (e) => {
      e.preventDefault();
      const ligne = vue.state.doc.lineAt(vue.posAtDOM(case_));
      const trouve = /\[[ xX]\]/.exec(ligne.text);
      if (!trouve) return;
      const from = ligne.from + trouve.index;
      vue.dispatch({ changes: { from, to: from + 3, insert: basculerCase(trouve[0]) } });
    });
    return case_;
  }
}

async function copier(texte: string) {
  try {
    await navigator.clipboard.writeText(texte);
  } catch {
    const zone = document.createElement("textarea");
    zone.value = texte;
    zone.style.position = "fixed";
    zone.style.opacity = "0";
    document.body.append(zone);
    zone.select();
    document.execCommand("copy");
    zone.remove();
  }
}

/** Contenu d'un bloc de code, sans ses clôtures. */
export function texteDuBloc(etat: EditorState, bloc: SyntaxNode): string {
  const morceaux = bloc.getChildren("CodeText");
  if (morceaux.length === 0) return "";
  return etat.sliceDoc(morceaux[0].from, morceaux[morceaux.length - 1].to);
}

class OutilsCode extends WidgetType {
  constructor(readonly langue: string) {
    super();
  }
  override eq(autre: OutilsCode) {
    return autre.langue === this.langue;
  }
  toDOM(vue: EditorView) {
    const outils = document.createElement("span");
    outils.className = "cm-code-outils";
    if (this.langue) {
      const langue = document.createElement("span");
      langue.className = "cm-code-langue";
      langue.textContent = this.langue;
      outils.append(langue);
    }
    const bouton = document.createElement("button");
    bouton.type = "button";
    bouton.textContent = tr("Copier");
    bouton.title = tr("Copier le bloc de code");
    bouton.addEventListener("mousedown", (e) => e.preventDefault());
    bouton.addEventListener("click", () => {
      let noeud: SyntaxNode | null = syntaxTree(vue.state).resolveInner(vue.posAtDOM(outils), -1);
      while (noeud && noeud.name !== "FencedCode") noeud = noeud.parent;
      if (!noeud) return;
      void copier(texteDuBloc(vue.state, noeud));
      bouton.textContent = tr("Copié");
      setTimeout(() => (bouton.textContent = tr("Copier")), 1500);
    });
    outils.append(bouton);
    return outils;
  }
}

class Image extends WidgetType {
  constructor(
    readonly url: string,
    readonly texte: string,
    readonly src: string,
  ) {
    super();
  }
  override eq(autre: Image) {
    return autre.url === this.url && autre.texte === this.texte;
  }
  toDOM(vue: EditorView) {
    const cadre = document.createElement("div");
    cadre.className = "cm-image";
    const image = document.createElement("img");
    image.alt = this.texte;
    image.draggable = false;
    image.addEventListener("load", () => vue.requestMeasure());
    image.addEventListener("error", () => {
      cadre.classList.add("cm-image-absente");
      cadre.textContent = tr("Image introuvable : {0}", this.src);
      vue.requestMeasure();
    });
    image.src = this.url;
    cadre.append(image);
    return cadre;
  }
}

// --- Construction des décorations ---

const cache = Decoration.replace({});
const puce = Decoration.replace({ widget: new Puce() });
const marque = (classe: string) => Decoration.mark({ class: classe });
const ligne = (classe: string) => Decoration.line({ class: classe });

/** Plages de lignes entières touchées par la sélection. */
function lignesActives(etat: EditorState): { from: number; to: number }[] {
  return etat.selection.ranges.map((r) => ({
    from: etat.doc.lineAt(r.from).from,
    to: etat.doc.lineAt(r.to).to,
  }));
}

function signature(etat: EditorState): string {
  return lignesActives(etat)
    .map((p) => `${p.from}-${p.to}`)
    .join(",");
}

/** Ce dont chaque genre de nœud a besoin pour poser ses décorations. */
interface Chantier {
  etat: EditorState;
  doc: EditorState["doc"];
  options: OptionsApercu;
  decos: Range<Decoration>[];
  /** Vrai si la sélection touche une des lignes occupées par la plage. */
  active(from: number, to: number): boolean;
  cacher(from: number, to: number): void;
  /** Fin d'un marqueur, espace suivant compris. */
  avecEspace(to: number): number;
  surChaqueLigne(from: number, to: number, classes: (numero: number, dernier: boolean) => string): void;
}

function chantier(etat: EditorState, options: OptionsApercu): Chantier {
  const doc = etat.doc;
  const actives = lignesActives(etat);
  const decos: Range<Decoration>[] = [];
  return {
    etat,
    doc,
    options,
    decos,
    active(from, to) {
      const debut = doc.lineAt(from).from;
      const fin = doc.lineAt(to).to;
      return actives.some((p) => p.from <= fin && p.to >= debut);
    },
    cacher(from, to) {
      if (to > from) decos.push(cache.range(from, to));
    },
    avecEspace: (to) => (doc.sliceString(to, to + 1) === " " ? to + 1 : to),
    surChaqueLigne(from, to, classes) {
      const derniere = doc.lineAt(to).number;
      for (let n = doc.lineAt(from).number; n <= derniere; n++) {
        decos.push(ligne(classes(n, n === derniere)).range(doc.line(n).from));
      }
    },
  };
}

/** Suite du parcours après un nœud : `false` pour ne pas descendre dans ses enfants. */
type Suite = false | void;

function codeEnLigne(c: Chantier, noeud: SyntaxNode): Suite {
  const marques = noeud.getChildren("CodeMark");
  if (marques.length === 2 && marques[0].to < marques[1].from) {
    c.decos.push(marque("cm-code-en-ligne").range(marques[0].to, marques[1].from));
    if (!c.active(noeud.from, noeud.to)) {
      c.cacher(marques[0].from, marques[0].to);
      c.cacher(marques[1].from, marques[1].to);
    }
  }
  return false;
}

function blocDeCode(c: Chantier, noeud: SyntaxNode): Suite {
  const { doc, decos, options } = c;
  const { from, to } = noeud;
  const info = noeud.getChild("CodeInfo");
  const langue = info ? doc.sliceString(info.from, info.to).trim() : "";
  if (/^mermaid\b/i.test(langue)) {
    const diagramme = (sourceVisible: boolean) =>
      new DiagrammeWidget(texteDuBloc(c.etat, noeud), sourceVisible, options.exporter, options.signaler);
    const lignesEntieres = from === doc.lineAt(from).from && to === doc.lineAt(to).to;
    if (!c.active(from, to) && lignesEntieres) {
      // Curseur ailleurs : le diagramme remplace le source.
      decos.push(Decoration.replace({ widget: diagramme(false), block: true }).range(from, to));
      return false;
    }
    // Curseur dans le bloc : le source reste éditable et le diagramme suit en dessous.
    decos.push(Decoration.widget({ widget: diagramme(true), block: true, side: 1 }).range(doc.lineAt(to).to));
  }
  const premiere = doc.lineAt(from).number;
  c.surChaqueLigne(from, to, (n, derniere) =>
    ["cm-bloc-code", n === premiere ? "cm-bloc-code-debut" : "", derniere ? "cm-bloc-code-fin" : ""].filter(Boolean).join(" "),
  );
  decos.push(Decoration.widget({ widget: new OutilsCode(langue), side: 1 }).range(doc.lineAt(from).to));
  if (!c.active(from, to)) {
    for (const cloture of noeud.getChildren("CodeMark")) {
      c.cacher(cloture.from, doc.lineAt(cloture.from).to);
    }
  }
  return false;
}

function tableau(c: Chantier, noeud: SyntaxNode): Suite {
  const { doc, options } = c;
  const { from, to } = noeud;
  // Seuls les tableaux qui occupent des lignes entières deviennent une grille éditable.
  if (from !== doc.lineAt(from).from || to !== doc.lineAt(to).to) return false;
  const source = doc.sliceString(from, to);
  if (!analyser(source)) return false;
  // Les liens internes du tableau, existants ou non : le tableau est redessiné quand cela change.
  const liens =
    options.lienInterne && source.includes("[[")
      ? liensDeLigne(source.replace(/\n/g, " "))
          .map((l) => (options.lienInterne!.existe(c.etat, l.cible) ? "1" : "0"))
          .join("")
      : "";
  const widget = new TableauWidget(source, options.menu, options.lienInterne, liens, options.largeurs);
  c.decos.push(Decoration.replace({ widget, block: true }).range(from, to));
  return false;
}

function marqueDeListe(c: Chantier, noeud: SyntaxNode): Suite {
  const { doc, decos } = c;
  const { from, to } = noeud;
  if (c.active(from, to)) return;
  const tache = noeud.nextSibling;
  if (tache?.name === "Task") {
    const marqueur = tache.getChild("TaskMarker");
    if (marqueur) {
      const cochee = /x/i.test(doc.sliceString(marqueur.from, marqueur.to));
      decos.push(Decoration.replace({ widget: new Case(cochee) }).range(from, marqueur.to));
      if (cochee) decos.push(marque("cm-tache-faite").range(marqueur.to, tache.to));
    }
  } else if (noeud.parent?.parent?.name === "BulletList") {
    decos.push(puce.range(from, to));
  }
}

function lienExterne(c: Chantier, noeud: SyntaxNode): Suite {
  const url = noeud.getChild("URL");
  const marques = noeud.getChildren("LinkMark");
  if (!url || marques.length < 2) return false;
  const adresse = c.doc.sliceString(url.from, url.to);
  const [ouvrant, fermant] = marques;
  if (fermant.from > ouvrant.to) {
    c.decos.push(Decoration.mark({ class: "cm-lien", attributes: { "data-url": adresse } }).range(ouvrant.to, fermant.from));
  }
  if (!c.active(noeud.from, noeud.to)) {
    c.cacher(ouvrant.from, ouvrant.to);
    c.cacher(fermant.from, noeud.to);
  }
}

function adresseNue(c: Chantier, noeud: SyntaxNode): Suite {
  // Adresse nue ou entre chevrons : cliquable telle quelle.
  const parent = noeud.parent?.name;
  if (parent !== "Link" && parent !== "Image" && parent !== "LinkReference") {
    const adresse = c.doc.sliceString(noeud.from, noeud.to);
    c.decos.push(Decoration.mark({ class: "cm-lien", attributes: { "data-url": adresse } }).range(noeud.from, noeud.to));
  }
}

function image(c: Chantier, noeud: SyntaxNode): Suite {
  const { doc } = c;
  const url = noeud.getChild("URL");
  if (!url) return false;
  const src = doc.sliceString(url.from, url.to);
  const adresse = c.options.urlImage(c.etat, src);
  if (adresse === null) return false;
  const marques = noeud.getChildren("LinkMark");
  const texte = marques.length >= 2 ? doc.sliceString(marques[0].to, marques[1].from) : "";
  c.decos.push(Decoration.widget({ widget: new Image(adresse, texte, src), block: true, side: 1 }).range(doc.lineAt(noeud.to).to));
  if (!c.active(noeud.from, noeud.to)) c.cacher(noeud.from, noeud.to);
  return false;
}

/** Décorations d'un nœud de l'arbre Markdown. Le nœud complet (`ref.node`) n'est construit que pour les genres qui en ont besoin. */
function decorer(c: Chantier, ref: SyntaxNodeRef): Suite {
  const { doc, decos } = c;
  const { name, from, to } = ref;
  const titre = /^(?:ATX|Setext)Heading(\d)$/.exec(name);
  if (titre) {
    decos.push(ligne(`cm-titre cm-titre-${titre[1]}`).range(doc.lineAt(from).from));
    return;
  }
  switch (name) {
    case "Frontmatter":
      // Le nœud englobe le saut de ligne qui suit la clôture : on ne déborde pas sur la ligne d'après.
      c.surChaqueLigne(from, doc.sliceString(to - 1, to) === "\n" ? to - 1 : to, () => "cm-entete");
      return false;
    case "HeaderMark": {
      const parent = ref.node.parent;
      if (parent?.name.startsWith("ATX") && !c.active(from, to)) {
        c.cacher(from, from === parent.from ? c.avecEspace(to) : to);
      }
      return;
    }
    case "Emphasis":
      decos.push(marque("cm-italique").range(from, to));
      return;
    case "StrongEmphasis":
      decos.push(marque("cm-gras").range(from, to));
      return;
    case "Strikethrough":
      decos.push(marque("cm-barre").range(from, to));
      return;
    case "EmphasisMark":
    case "StrikethroughMark":
      if (!c.active(from, to)) c.cacher(from, to);
      return;
    case "InlineCode":
      return codeEnLigne(c, ref.node);
    case "FencedCode":
      return blocDeCode(c, ref.node);
    case "Table":
      return tableau(c, ref.node);
    case "Blockquote":
      c.surChaqueLigne(from, to, () => "cm-citation");
      return;
    case "QuoteMark":
      if (!c.active(from, to)) c.cacher(from, c.avecEspace(to));
      return;
    case "HorizontalRule":
      if (!c.active(from, to)) {
        decos.push(ligne("cm-filet").range(doc.lineAt(from).from));
        decos.push(marque("cm-filet-texte").range(from, to));
      }
      return;
    case "ListMark":
      return marqueDeListe(c, ref.node);
    case "Link":
      return lienExterne(c, ref.node);
    case "URL":
      return adresseNue(c, ref.node);
    case "Image":
      return image(c, ref.node);
  }
}

/** Liens internes et tags : repérés dans le texte, le Markdown standard ne les connaît pas. */
function liensInternesEtTags(c: Chantier, arbre: Tree) {
  const { doc, decos, options } = c;
  if (!options.lienInterne && !options.ouvrirTag) return;
  for (let n = 1; n <= doc.lines; n++) {
    const courante = doc.line(n);
    if (options.lienInterne && courante.text.includes("[[")) {
      for (const lien of liensDeLigne(courante.text)) {
        const from = courante.from + lien.debut;
        const to = courante.from + lien.fin;
        if (horsTexte(arbre, from)) continue;
        const classe = options.lienInterne.existe(c.etat, lien.cible) ? "cm-lien cm-lien-interne" : "cm-lien cm-lien-interne cm-lien-absent";
        const attributes = { "data-interne": lien.cible };
        if (c.active(from, to)) {
          decos.push(Decoration.mark({ class: classe, attributes }).range(from + 2, to - 2));
        } else {
          c.cacher(from, courante.from + lien.debutTexte);
          decos.push(Decoration.mark({ class: classe, attributes }).range(courante.from + lien.debutTexte, courante.from + lien.finTexte));
          c.cacher(courante.from + lien.finTexte, to);
        }
      }
    }
    if (options.ouvrirTag && courante.text.includes("#")) {
      for (const tag of tagsDeLigne(courante.text)) {
        const from = courante.from + tag.debut;
        if (horsTexte(arbre, from)) continue;
        decos.push(Decoration.mark({ class: "cm-tag", attributes: { "data-tag": tag.tag } }).range(from, courante.from + tag.fin));
      }
    }
  }
}

export function construire(etat: EditorState, arbre: Tree, options: OptionsApercu): Range<Decoration>[] {
  const c = chantier(etat, options);
  arbre.iterate({ enter: (ref) => decorer(c, ref) });
  liensInternesEtTags(c, arbre);
  return c.decos;
}

// --- Extension ---

const styles = EditorView.baseTheme({
  ".cm-titre": { fontWeight: "700", lineHeight: "1.3" },
  ".cm-titre-1": {
    fontSize: "1.7em",
    paddingTop: "0.5em",
    // Pas de marge sur une ligne : l'éditeur ne la mesure pas et les clics se décalent.
    paddingBottom: "0.25em",
    borderBottom: "1px solid var(--bord)",
  },
  ".cm-titre-2": { fontSize: "1.4em", paddingTop: "0.5em" },
  ".cm-titre-3": { fontSize: "1.2em", paddingTop: "0.4em" },
  ".cm-titre-4, .cm-titre-5, .cm-titre-6": { fontSize: "1.05em" },
  ".cm-gras": { fontWeight: "700" },
  ".cm-italique": { fontStyle: "italic" },
  ".cm-barre": { textDecoration: "line-through" },
  ".cm-entete": { color: "var(--texte-discret)", fontFamily: "var(--police-code)", fontSize: "0.85em" },
  ".cm-code-en-ligne": {
    fontFamily: "var(--police-code)",
    fontSize: "0.9em",
    color: "var(--code-en-ligne)",
    backgroundColor: "var(--code-fond)",
    borderRadius: "4px",
    padding: "1px 5px",
  },
  ".cm-bloc-code": {
    position: "relative",
    fontFamily: "var(--police-code)",
    fontSize: "0.88em",
    backgroundColor: "var(--code-fond)",
    paddingLeft: "12px",
    paddingRight: "12px",
  },
  ".cm-bloc-code-debut": { borderTopLeftRadius: "6px", borderTopRightRadius: "6px" },
  ".cm-bloc-code-fin": { borderBottomLeftRadius: "6px", borderBottomRightRadius: "6px" },
  ".cm-code-outils": {
    position: "absolute",
    top: "2px",
    right: "6px",
    display: "flex",
    alignItems: "center",
    gap: "8px",
    fontFamily: "-apple-system, BlinkMacSystemFont, sans-serif",
    fontSize: "11px",
    color: "var(--texte-discret)",
    userSelect: "none",
    "-webkit-user-select": "none",
  },
  ".cm-code-langue": { textTransform: "uppercase", letterSpacing: "0.05em", fontSize: "10px" },
  ".cm-code-outils button": {
    padding: "1px 8px",
    fontSize: "11px",
    cursor: "pointer",
    opacity: "0",
    transition: "opacity 0.1s",
  },
  ".cm-bloc-code-debut:hover .cm-code-outils button, .cm-code-outils button:focus-visible": { opacity: "1" },
  ".cm-citation": {
    borderLeft: "3px solid var(--accent)",
    paddingLeft: "14px",
    color: "var(--texte-discret)",
    backgroundColor: "var(--accent-doux)",
  },
  ".cm-filet": {
    backgroundImage: "linear-gradient(var(--bord), var(--bord))",
    backgroundSize: "100% 1px",
    backgroundPosition: "center",
    backgroundRepeat: "no-repeat",
  },
  // La coloration syntaxique pose sa propre couleur sur les tirets : elle est neutralisée aussi.
  ".cm-filet-texte, .cm-filet-texte span": { color: "transparent" },
  ".cm-puce": { color: "var(--accent)", fontWeight: "700" },
  ".cm-case": {
    width: "15px",
    height: "15px",
    margin: "0 6px 2px 0",
    verticalAlign: "middle",
    cursor: "pointer",
    accentColor: "var(--accent)",
  },
  ".cm-tache-faite": { color: "var(--texte-discret)", textDecoration: "line-through" },
  ".cm-lien": {
    color: "var(--accent)",
    textDecoration: "underline",
    textDecorationColor: "var(--accent-doux)",
    textUnderlineOffset: "3px",
    cursor: "pointer",
  },
  ".cm-lien-absent": { color: "var(--texte-discret)", textDecorationStyle: "dashed", textDecorationColor: "var(--texte-discret)" },
  ".cm-tag": {
    color: "var(--accent)",
    backgroundColor: "var(--accent-doux)",
    borderRadius: "9px",
    padding: "1px 7px",
    fontSize: "0.9em",
    cursor: "pointer",
  },
  ".cm-image": { padding: "4px 0" },
  ".cm-image img": { maxWidth: "100%", maxHeight: "70vh", borderRadius: "4px", display: "block" },
  ".cm-image-absente": { color: "var(--texte-discret)", fontSize: "0.85em", fontStyle: "italic" },
});

export function apercu(options: OptionsApercu): Extension {
  const calculer = (etat: EditorState) =>
    Decoration.set(construire(etat, syntaxTree(etat), options), true);

  const champ = StateField.define<{ decos: DecorationSet; signature: string }>({
    create: (etat) => ({ decos: calculer(etat), signature: signature(etat) }),
    update(valeur, tr) {
      const nouvelle = signature(tr.state);
      const inchange =
        !tr.docChanged &&
        nouvelle === valeur.signature &&
        syntaxTree(tr.state) === syntaxTree(tr.startState) &&
        !tr.effects.some((e) => e.is(actualiserApercu));
      return inchange ? valeur : { decos: calculer(tr.state), signature: nouvelle };
    },
    provide: (c) => EditorView.decorations.from(c, (v) => v.decos),
  });

  const clics = EditorView.domEventHandlers({
    mousedown(e, vue) {
      if (e.button !== 0 || !(e.target instanceof Element)) return false;
      const lien = e.target.closest<HTMLElement>(".cm-lien, .cm-tag");
      if (!lien) return false;
      const { url, interne, tag } = lien.dataset;
      if (!url && !interne && !tag) return false;
      // Sur la ligne en cours d'édition, un simple clic place le curseur ; Cmd+clic ouvre le lien.
      const position = vue.posAtDOM(lien);
      const enEdition = lignesActives(vue.state).some((p) => p.from <= position && position <= p.to);
      if (enEdition && !touchePrincipale(e)) return false;
      e.preventDefault();
      if (url) options.ouvrirLien(vue.state, url);
      else if (interne) options.lienInterne?.ouvrir(vue.state, interne);
      else if (tag) options.ouvrirTag?.(tag);
      return true;
    },
  });

  return [champ, clics, styles, stylesTableau, stylesMermaid];
}
