// Apparence de l'éditeur. Les couleurs viennent des variables CSS, qui suivent le thème macOS.

import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
import type { Extension } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { tags as t } from "@lezer/highlight";

const couleurs = HighlightStyle.define([
  { tag: [t.processingInstruction, t.meta, t.contentSeparator], color: "var(--texte-discret)" },
  { tag: t.monospace, fontFamily: "var(--police-code)" },
  { tag: [t.keyword, t.operatorKeyword, t.modifier, t.controlKeyword], color: "var(--code-motcle)" },
  { tag: [t.string, t.special(t.string), t.regexp], color: "var(--code-chaine)" },
  { tag: [t.comment, t.lineComment, t.blockComment], color: "var(--code-commentaire)", fontStyle: "italic" },
  { tag: [t.number, t.bool, t.null, t.atom], color: "var(--code-nombre)" },
  { tag: [t.typeName, t.className, t.namespace], color: "var(--code-type)" },
  { tag: [t.function(t.variableName), t.function(t.propertyName), t.standard(t.name)], color: "var(--code-fonction)" },
  { tag: [t.propertyName, t.attributeName, t.definition(t.propertyName)], color: "var(--code-propriete)" },
  { tag: [t.special(t.variableName), t.variableName], color: "var(--code-variable)" },
  { tag: [t.inserted], color: "var(--code-chaine)" },
  { tag: [t.deleted], color: "var(--code-motcle)" },
]);

const base = EditorView.theme({
  "&": { height: "100%", fontSize: "15px", backgroundColor: "var(--fond)", color: "var(--texte)" },
  "&.cm-focused": { outline: "none" },
  ".cm-scroller": { fontFamily: "inherit", lineHeight: "1.6", overflow: "auto" },
  ".cm-content": { maxWidth: "820px", margin: "0 auto", padding: "24px 32px 40vh", caretColor: "var(--texte)" },
  ".cm-cursor": { borderLeftColor: "var(--texte)" },
  "&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground": {
    backgroundColor: "var(--fond-actif)",
  },
});

export const theme: Extension = [base, syntaxHighlighting(couleurs)];
