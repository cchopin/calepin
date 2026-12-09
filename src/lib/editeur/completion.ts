// Autocomplétion des liens internes (après `[[`) et des tags (après `#`).

import { autocompletion, type Completion, type CompletionContext, type CompletionResult } from "@codemirror/autocomplete";
import { syntaxTree } from "@codemirror/language";
import type { EditorState, Extension } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { classer } from "../palette";

export interface NoteProposee {
  /** Texte écrit entre les crochets. */
  cible: string;
  titre: string;
  dossier: string;
}

export interface SourcesCompletion {
  /** Notes de l'espace de la note en cours d'édition. */
  notes: (etat: EditorState) => NoteProposee[];
  tags: () => string[];
}

const LIMITE = 30;

function dansDuCode(etat: EditorState, position: number): boolean {
  let noeud = syntaxTree(etat).resolveInner(position, -1);
  for (;;) {
    if (/^(FencedCode|CodeBlock|InlineCode|Frontmatter)$/.test(noeud.name)) return true;
    if (!noeud.parent) return false;
    noeud = noeud.parent;
  }
}

/** Ce qui est en cours de frappe avant le curseur : un lien, un tag, ou rien. */
export function enCours(avant: string): { genre: "lien" | "tag"; saisie: string } | null {
  const lien = /\[\[([^\[\]|\n]*)$/.exec(avant);
  if (lien) return { genre: "lien", saisie: lien[1] };
  const tag = /(?:^|[\s(])#(\p{L}[\p{L}\d_/-]*)$/u.exec(avant);
  return tag ? { genre: "tag", saisie: tag[1] } : null;
}

function source(sources: SourcesCompletion) {
  return (contexte: CompletionContext): CompletionResult | null => {
    const ligne = contexte.state.doc.lineAt(contexte.pos);
    const frappe = enCours(ligne.text.slice(0, contexte.pos - ligne.from));
    if (!frappe || dansDuCode(contexte.state, contexte.pos)) return null;
    const from = contexte.pos - frappe.saisie.length;

    if (frappe.genre === "tag") {
      const tags = classer(
        sources.tags().map((tag) => ({ libelle: tag })),
        frappe.saisie,
        LIMITE,
      ).filter((t) => t.libelle !== frappe.saisie.toLowerCase());
      if (tags.length === 0) return null;
      return { from, filter: false, options: tags.map((t, i): Completion => ({ label: t.libelle, type: "tag", boost: -i })) };
    }

    const notes = classer(
      sources.notes(contexte.state).map((n) => ({ libelle: n.titre, detail: n.dossier, note: n })),
      frappe.saisie,
      LIMITE,
    );
    if (notes.length === 0) return null;
    return {
      from,
      filter: false,
      options: notes.map(
        ({ note }, i): Completion => ({
          label: note.titre,
          detail: note.dossier,
          type: "note",
          boost: -i,
          apply(vue, _choix, debut, fin) {
            // Les crochets fermants ne sont ajoutés que s'ils manquent.
            const fermes = vue.state.sliceDoc(fin, fin + 2) === "]]";
            vue.dispatch({
              changes: { from: debut, to: fin, insert: note.cible + (fermes ? "" : "]]") },
              selection: { anchor: debut + note.cible.length + 2 },
              userEvent: "input.complete",
            });
          },
        }),
      ),
    };
  };
}

const styles = EditorView.baseTheme({
  ".cm-tooltip.cm-tooltip-autocomplete": {
    border: "1px solid var(--bord)",
    borderRadius: "8px",
    backgroundColor: "var(--fond-flottant)",
    color: "var(--texte)",
    boxShadow: "var(--ombre)",
    overflow: "hidden",
  },
  ".cm-tooltip.cm-tooltip-autocomplete > ul": {
    maxHeight: "16em",
    padding: "4px",
  },
  ".cm-tooltip.cm-tooltip-autocomplete > ul > li": {
    padding: "4px 8px",
    borderRadius: "5px",
    fontFamily: "-apple-system, BlinkMacSystemFont, sans-serif",
    fontSize: "13px",
  },
  ".cm-tooltip.cm-tooltip-autocomplete > ul > li[aria-selected]": {
    backgroundColor: "var(--fond-actif)",
    color: "var(--texte)",
  },
  ".cm-completionDetail": { color: "var(--texte-discret)", fontStyle: "normal", fontSize: "0.85em", marginLeft: "10px" },
});

export function completion(sources: SourcesCompletion): Extension {
  return [autocompletion({ override: [source(sources)], icons: false, activateOnTyping: true }), styles];
}
