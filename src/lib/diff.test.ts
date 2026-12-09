import { describe, expect, it } from "vitest";
import { comparer } from "./diff";

const changes = (l: { texte: string; change: boolean }[]) => l.filter((x) => x.change).map((x) => x.texte);

describe("comparer", () => {
  it("ne marque rien pour deux textes identiques", () => {
    const c = comparer("a\nb\n", "a\nb\n");
    expect(c.gauche).toEqual([
      { texte: "a", change: false },
      { texte: "b", change: false },
    ]);
    expect(changes(c.droite)).toEqual([]);
  });

  it("marque la ligne modifiée des deux côtés", () => {
    const c = comparer("titre\nversion de B\nfin\n", "titre\nversion de A\nfin\n");
    expect(changes(c.gauche)).toEqual(["version de B"]);
    expect(changes(c.droite)).toEqual(["version de A"]);
  });

  it("marque les lignes ajoutées d'un seul côté", () => {
    const c = comparer("a\nb\nc", "a\nc");
    expect(changes(c.gauche)).toEqual(["b"]);
    expect(changes(c.droite)).toEqual([]);
  });

  it("retrouve les lignes communes entre deux zones modifiées", () => {
    const c = comparer("x\na\ny\nb\nz", "1\na\n2\nb\n3");
    expect(changes(c.gauche)).toEqual(["x", "y", "z"]);
    expect(changes(c.droite)).toEqual(["1", "2", "3"]);
  });

  it("gère un texte vide", () => {
    const c = comparer("", "a\nb\n");
    expect(c.gauche).toEqual([]);
    expect(changes(c.droite)).toEqual(["a", "b"]);
  });

  it("garde les lignes vides intérieures", () => {
    expect(comparer("a\n\nb\n", "a\n\nb\n").gauche.map((l) => l.texte)).toEqual(["a", "", "b"]);
  });
});
