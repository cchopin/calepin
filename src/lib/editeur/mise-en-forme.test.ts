import { EditorSelection, EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { basculerCase, basculerMarque, caseBasculee, type Marque } from "./mise-en-forme";

/** Applique la marque à un texte où `[` et `]` bornent la sélection et `|` place le curseur. */
function marquer(source: string, marque: Marque): string {
  const de = source.search(/[[|]/);
  const curseur = source[de] === "|";
  const texte = source.replace(/[[\]|]/g, "");
  const a = curseur ? de : source.indexOf("]") - 1;
  let etat = EditorState.create({ doc: texte, selection: EditorSelection.single(de, a) });
  etat = etat.update(basculerMarque(etat, marque)).state;
  const { from, to } = etat.selection.main;
  const doc = etat.doc.toString();
  return from === to
    ? `${doc.slice(0, from)}|${doc.slice(from)}`
    : `${doc.slice(0, from)}[${doc.slice(from, to)}]${doc.slice(to)}`;
}

describe("basculerMarque", () => {
  it("entoure la sélection puis la libère", () => {
    expect(marquer("un [mot] ici", "**")).toBe("un **[mot]** ici");
    expect(marquer("un **[mot]** ici", "**")).toBe("un [mot] ici");
    expect(marquer("un [**mot**] ici", "**")).toBe("un [mot] ici");
    expect(marquer("[code]", "`")).toBe("`[code]`");
    expect(marquer("`[code]`", "`")).toBe("[code]");
    expect(marquer("~~[vieux]~~", "~~")).toBe("[vieux]");
  });

  it("distingue le gras de l'italique", () => {
    expect(marquer("**[mot]**", "*")).toBe("***[mot]***");
    expect(marquer("***[mot]***", "*")).toBe("**[mot]**");
    expect(marquer("***[mot]***", "**")).toBe("*[mot]*");
    expect(marquer("*[mot]*", "**")).toBe("***[mot]***");
    expect(marquer("[**mot**]", "*")).toBe("*[**mot**]*");
  });

  it("sans sélection, prend le mot sous le curseur ou ouvre la marque", () => {
    expect(marquer("un mo|t ici", "**")).toBe("un **mo|t** ici");
    expect(marquer("un **mo|t** ici", "**")).toBe("un mo|t ici");
    expect(marquer("un | ici", "*")).toBe("un *|* ici");
    expect(marquer("un *|* ici", "*")).toBe("un | ici");
    expect(marquer("|", "`")).toBe("`|`");
    expect(marquer("déjà vu|", "~~")).toBe("déjà ~~vu|~~");
  });

  it("traite chaque curseur d'une sélection multiple", () => {
    let etat = EditorState.create({
      doc: "un deux",
      selection: EditorSelection.create([EditorSelection.range(0, 2), EditorSelection.range(3, 7)]),
      extensions: EditorState.allowMultipleSelections.of(true),
    });
    etat = etat.update(basculerMarque(etat, "**")).state;
    expect(etat.doc.toString()).toBe("**un** **deux**");
  });
});

describe("cases à cocher", () => {
  it("coche, décoche ou crée la case", () => {
    expect(caseBasculee("- [ ] faire")).toBe("- [x] faire");
    expect(caseBasculee("  * [X] fait")).toBe("  * [ ] fait");
    expect(caseBasculee("> 1. [ ] cité")).toBe("> 1. [x] cité");
    expect(caseBasculee("- simple")).toBe("- [ ] simple");
    expect(caseBasculee("  texte")).toBe("  - [ ] texte");
    expect(caseBasculee("")).toBe("- [ ] ");
  });

  it("agit sur toutes les lignes sélectionnées, sauf les vides", () => {
    let etat = EditorState.create({ doc: "- [ ] a\n\n- b\nc", selection: EditorSelection.single(2, 14) });
    etat = etat.update(basculerCase(etat)).state;
    expect(etat.doc.toString()).toBe("- [x] a\n\n- [ ] b\n- [ ] c");
    // Le curseur seul sur une ligne vide y ouvre une case.
    etat = EditorState.create({ doc: "a\n", selection: EditorSelection.cursor(2) });
    etat = etat.update(basculerCase(etat)).state;
    expect(etat.doc.toString()).toBe("a\n- [ ] ");
    expect(etat.selection.main.head).toBe(8);
    // La sélection d'un mot survit à la bascule.
    etat = EditorState.create({ doc: "- [ ] un mot", selection: EditorSelection.single(9, 12) });
    etat = etat.update(basculerCase(etat)).state;
    expect(etat.doc.toString()).toBe("- [x] un mot");
    expect(etat.sliceDoc(etat.selection.main.from, etat.selection.main.to)).toBe("mot");
    etat = EditorState.create({ doc: "un mot", selection: EditorSelection.single(3, 6) });
    etat = etat.update(basculerCase(etat)).state;
    expect(etat.sliceDoc(etat.selection.main.from, etat.selection.main.to)).toBe("mot");
  });
});
