// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import { depuisHTML, depuisTSV, tableauColle } from "./coller";
import { formater } from "./modele";

describe("coller du texte tabulé", () => {
  it("convertit une plage Excel", () => {
    const t = depuisTSV("Base\tTaille (Go)\tÉtat\r\nventes\t120\tEN LIGNE\r\nrh\t8\tRESTAURATION\r\n")!;
    expect(formater(t)).toBe(
      [
        "| Base   | Taille (Go) | État         |",
        "| ------ | ----------- | ------------ |",
        "| ventes | 120         | EN LIGNE     |",
        "| rh     | 8           | RESTAURATION |",
      ].join("\n"),
    );
  });

  it("garde les cellules vides et échappe les barres", () => {
    const t = depuisTSV("a\tb\tc\n1\t\t3\n\tx|y\t")!;
    expect(t.lignes).toEqual([
      ["1", "", "3"],
      ["", "x|y", ""],
    ]);
    expect(formater(t)).toContain("x\\|y");
  });

  it("comprend les cellules multilignes entre guillemets", () => {
    const t = depuisTSV('Nom\tNote\nA\t"ligne 1\nligne 2 ""citée"""\nB\tsimple "tel quel"\n')!;
    expect(t.lignes).toEqual([
      ["A", 'ligne 1 ligne 2 "citée"'],
      ["B", 'simple "tel quel"'],
    ]);
  });

  it("accepte une seule ligne de plusieurs cellules", () => {
    expect(depuisTSV("a\tb")).toEqual({ entetes: ["a", "b"], alignements: [null, null], lignes: [] });
  });

  it("ignore le texte qui n'est pas tabulaire", () => {
    expect(depuisTSV("du texte simple")).toBeNull();
    expect(depuisTSV("a\tb\nc")).toBeNull();
    expect(depuisTSV("def f():\n\treturn 1")).toBeNull();
    expect(depuisTSV("\tif x:\n\treturn 1\n")).toBeNull();
  });
});

describe("coller du HTML", () => {
  it("convertit un tableau Excel ou web", () => {
    const html = `<html><head><style>td{color:red}</style></head><body>
      <table><tr><th>Hôte</th><th>Port</th></tr>
      <tr><td>sql01</td><td> 1433 </td></tr>
      <tr><td>sql02<br>secours</td><td>1434</td></tr></table></body></html>`;
    expect(depuisHTML(html)).toEqual({
      entetes: ["Hôte", "Port"],
      alignements: [null, null],
      lignes: [
        ["sql01", "1433"],
        ["sql02 secours", "1434"],
      ],
    });
  });

  it("gère les cellules fusionnées et les lignes vides", () => {
    const html = `<table><tr><td colspan="2">Titre</td><td>C</td></tr><tr><td></td><td></td><td></td></tr>
      <tr><td>1</td><td>2</td><td>3</td></tr></table>`;
    const t = depuisHTML(html)!;
    expect(t.entetes).toEqual(["Titre", "", "C"]);
    expect(t.lignes).toEqual([["1", "2", "3"]]);
  });

  it("ignore le HTML sans tableau, ou avec du texte autour", () => {
    expect(depuisHTML("<p>bonjour</p>")).toBeNull();
    expect(depuisHTML("<p>Voir ci-dessous</p><table><tr><td>a</td><td>b</td></tr></table>")).toBeNull();
    expect(depuisHTML("<table><tr><td>une seule cellule</td></tr></table>")).toBeNull();
    expect(depuisHTML("")).toBeNull();
  });

  it("préfère le HTML au texte, et retombe sur le texte", () => {
    const presse = (html: string, texte: string) =>
      ({ getData: (type: string) => (type === "text/html" ? html : texte) }) as unknown as DataTransfer;
    const html = "<table><tr><td>h1</td><td>h2</td></tr></table>";
    expect(tableauColle(presse(html, "t1\tt2"))!.entetes).toEqual(["h1", "h2"]);
    expect(tableauColle(presse("<b>gras</b>", "t1\tt2"))!.entetes).toEqual(["t1", "t2"]);
    expect(tableauColle(presse("", "texte"))).toBeNull();
    expect(tableauColle(null)).toBeNull();
  });
});
