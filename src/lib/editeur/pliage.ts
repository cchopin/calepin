// Repli des sections d'une note : un chevron devant chaque titre cache ou montre ce qui le suit,
// jusqu'au prochain titre de même niveau ou de niveau supérieur. Rien n'est écrit dans la note.

import { codeFolding, ensureSyntaxTree, foldEffect, foldedRanges, syntaxTree, unfoldEffect } from "@codemirror/language";
import { type EditorState, type Extension, type Range, type StateEffect } from "@codemirror/state";
import { Decoration, type DecorationSet, EditorView, ViewPlugin, type ViewUpdate, WidgetType } from "@codemirror/view";

export interface Section {
  /** Niveau du titre, de 1 à 6. */
  niveau: number;
  /** Début de la ligne du titre. */
  debut: number;
  /** Ce qui se replie : de la fin de la ligne du titre à la fin de la section. */
  de: number;
  a: number;
}

interface Textes {
  replier: string;
  deplier: string;
}

/**
 * Sections repliables de la note. Seuls comptent les titres du texte courant : pas ceux d'une
 * citation ou d'une liste. Une section sans contenu n'est pas repliable.
 */
export function sections(etat: EditorState): Section[] {
  const arbre = ensureSyntaxTree(etat, etat.doc.length, 50) ?? syntaxTree(etat);
  const titres: { niveau: number; debut: number; fin: number }[] = [];
  arbre.iterate({
    enter(noeud) {
      const titre = /^(?:ATX|Setext)Heading(\d)$/.exec(noeud.name);
      if (titre) {
        if (noeud.node.parent?.name === "Document") {
          titres.push({ niveau: Number(titre[1]), debut: etat.doc.lineAt(noeud.from).from, fin: etat.doc.lineAt(noeud.to).to });
        }
        return false;
      }
      // Rien à chercher dans les autres blocs du texte courant.
      return noeud.name === "Document" || noeud.node.parent?.name !== "Document";
    },
  });
  const resultat: Section[] = [];
  titres.forEach((titre, i) => {
    const suivant = titres.slice(i + 1).find((t) => t.niveau <= titre.niveau);
    let a = suivant ? suivant.debut - 1 : etat.doc.length;
    // Les lignes vides de la fin restent visibles : elles séparent le titre replié du suivant.
    while (a > titre.fin && /\s/.test(etat.doc.sliceString(a - 1, a))) a--;
    if (a > titre.fin) resultat.push({ niveau: titre.niveau, debut: titre.debut, de: titre.fin, a });
  });
  return resultat;
}

/** Repli en place sur le titre de cette section, s'il y en a un. */
function repli(etat: EditorState, section: Section): { from: number; to: number } | null {
  let trouve: { from: number; to: number } | null = null;
  foldedRanges(etat).between(section.debut, section.de, (from, to) => {
    if (from >= section.debut && from <= section.de && to > section.de) trouve = { from, to };
  });
  return trouve;
}

/** Section dont le titre est sur la ligne de `position`, sinon la plus petite qui la contient. */
export function sectionA(etat: EditorState, position: number): Section | null {
  const toutes = sections(etat);
  const ligne = etat.doc.lineAt(position).from;
  return toutes.find((s) => s.debut === ligne) ?? toutes.filter((s) => s.debut <= position && position <= s.a).pop() ?? null;
}

/** Replie la section si elle est dépliée, la déplie sinon. */
export function basculerSection(vue: EditorView, section: Section) {
  const enPlace = repli(vue.state, section);
  if (enPlace) {
    vue.dispatch({ effects: unfoldEffect.of(enPlace) });
    return;
  }
  // Le curseur ne reste pas dans ce qui disparaît : il déplierait aussitôt la section.
  const { head } = vue.state.selection.main;
  vue.dispatch({
    effects: foldEffect.of({ from: section.de, to: section.a }),
    selection: head > section.de && head <= section.a ? { anchor: section.de } : undefined,
  });
}

/** Replie ou déplie la section où se trouve le curseur. Faux s'il n'y en a pas. */
export function basculerSectionCourante(vue: EditorView): boolean {
  const section = sectionA(vue.state, vue.state.selection.main.head);
  if (!section) return false;
  basculerSection(vue, section);
  return true;
}

/** Replie toutes les sections de la note. */
export function toutReplier(vue: EditorView) {
  const effets: StateEffect<unknown>[] = sections(vue.state)
    .filter((section) => !repli(vue.state, section))
    .map((section) => foldEffect.of({ from: section.de, to: section.a }));
  if (effets.length === 0) return;
  // Le curseur remonte sur le titre de premier rang qui le contient.
  const { head } = vue.state.selection.main;
  const autour = sections(vue.state).find((s) => head > s.de && head <= s.a);
  vue.dispatch({ effects: effets, selection: autour ? { anchor: autour.de } : undefined });
}

/** Déplie toutes les sections de la note. */
export function toutDeplier(vue: EditorView) {
  const effets: StateEffect<unknown>[] = [];
  foldedRanges(vue.state).between(0, vue.state.doc.length, (from, to) => {
    effets.push(unfoldEffect.of({ from, to }));
  });
  if (effets.length > 0) vue.dispatch({ effects: effets });
}

const CHEVRON = "http://www.w3.org/2000/svg";

class Chevron extends WidgetType {
  constructor(
    private readonly replie: boolean,
    private readonly textes: Textes,
  ) {
    super();
  }
  override eq(autre: Chevron) {
    return autre.replie === this.replie;
  }
  toDOM(vue: EditorView) {
    const bouton = document.createElement("span");
    bouton.className = this.replie ? "cm-pli cm-pli-replie" : "cm-pli";
    bouton.title = this.replie ? this.textes.deplier : this.textes.replier;
    bouton.setAttribute("aria-hidden", "true");
    const dessin = bouton.appendChild(document.createElementNS(CHEVRON, "svg"));
    dessin.setAttribute("viewBox", "0 0 24 24");
    dessin.setAttribute("width", "13");
    dessin.setAttribute("height", "13");
    const trait = dessin.appendChild(document.createElementNS(CHEVRON, "path"));
    trait.setAttribute("d", this.replie ? "M9 6l6 6-6 6" : "M6 9l6 6 6-6");
    bouton.addEventListener("mousedown", (e) => {
      if (e.button !== 0) return;
      e.preventDefault();
      const section = sectionA(vue.state, vue.posAtDOM(bouton));
      if (section) basculerSection(vue, section);
    });
    return bouton;
  }
  override ignoreEvent() {
    return true;
  }
}

function chevrons(etat: EditorState, textes: Textes): DecorationSet {
  const decos: Range<Decoration>[] = sections(etat).map((section) =>
    Decoration.widget({ widget: new Chevron(repli(etat, section) !== null, textes), side: -1 }).range(section.debut),
  );
  return Decoration.set(decos, true);
}

const styles = EditorView.baseTheme({
  ".cm-titre": { position: "relative" },
  ".cm-pli": {
    position: "absolute",
    left: "-16px",
    width: "18px",
    height: "1.3em",
    display: "inline-flex",
    alignItems: "center",
    justifyContent: "center",
    color: "var(--texte-discret)",
    cursor: "pointer",
    opacity: "0",
    transition: "opacity 0.1s",
  },
  ".cm-pli svg": { fill: "none", stroke: "currentColor", strokeWidth: "2", strokeLinecap: "round", strokeLinejoin: "round" },
  ".cm-titre:hover .cm-pli, .cm-pli-replie": { opacity: "1" },
  ".cm-pli:hover": { color: "var(--texte)" },
  ".cm-pli-replie": { color: "var(--accent)" },
  ".cm-pli-suite": {
    marginLeft: "8px",
    padding: "0 6px",
    borderRadius: "4px",
    backgroundColor: "var(--fond-survol)",
    color: "var(--texte-discret)",
    fontSize: "13px",
    fontWeight: "400",
    cursor: "pointer",
    verticalAlign: "middle",
  },
});

/** Repli des sections par titre : chevrons devant les titres et marque « ... » à la place du contenu replié. */
export function pliage(textes: Textes): Extension {
  return [
    codeFolding({
      placeholderDOM(_vue, deplier) {
        const suite = document.createElement("span");
        suite.className = "cm-pli-suite";
        suite.textContent = "...";
        suite.title = textes.deplier;
        suite.setAttribute("aria-label", textes.deplier);
        suite.onclick = deplier;
        return suite;
      },
    }),
    ViewPlugin.fromClass(
      class {
        decorations: DecorationSet;
        constructor(vue: EditorView) {
          this.decorations = chevrons(vue.state, textes);
        }
        update(maj: ViewUpdate) {
          if (
            maj.docChanged ||
            syntaxTree(maj.startState) !== syntaxTree(maj.state) ||
            foldedRanges(maj.startState) !== foldedRanges(maj.state)
          ) {
            this.decorations = chevrons(maj.state, textes);
          }
        }
      },
      { decorations: (plugin) => plugin.decorations },
    ),
    styles,
  ];
}
