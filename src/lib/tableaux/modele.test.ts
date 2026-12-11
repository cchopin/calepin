import { describe, expect, it } from "vitest";
import {
  aligner,
  analyser,
  creer,
  deplacerColonne,
  deplacerLigne,
  formater,
  insererColonne,
  insererLigne,
  supprimerColonne,
  supprimerLigne,
  trier,
  type Tableau,
} from "./modele";

const SOURCE = ["| Serveur | Rôle | CPU |", "|:--|:-:|--:|", "| sql01 | principal | 16 |", "| sql02 | réplica | 8 |"].join("\n");

const base = (): Tableau => analyser(SOURCE)!;

describe("analyse", () => {
  it("lit en-têtes, alignements et lignes", () => {
    expect(base()).toEqual({
      entetes: ["Serveur", "Rôle", "CPU"],
      alignements: ["gauche", "centre", "droite"],
      lignes: [
        ["sql01", "principal", "16"],
        ["sql02", "réplica", "8"],
      ],
    });
  });

  it("accepte l'absence de barres extérieures et les cellules manquantes", () => {
    const t = analyser("a | b | c\n---|---|---\n1 | 2\n1 | 2 | 3 | 4")!;
    expect(t.entetes).toEqual(["a", "b", "c"]);
    expect(t.alignements).toEqual([null, null, null]);
    expect(t.lignes).toEqual([
      ["1", "2", ""],
      ["1", "2", "3"],
    ]);
  });

  it("respecte les barres échappées", () => {
    const t = analyser("| cmd | sens |\n|---|---|\n| `a \\| b` | tube |\n| fin\\\\ | x |")!;
    expect(t.lignes[0]).toEqual(["`a | b`", "tube"]);
    expect(t.lignes[1]).toEqual(["fin\\\\", "x"]);
  });

  it("refuse ce qui n'est pas un tableau", () => {
    expect(analyser("| a | b |")).toBeNull();
    expect(analyser("| a | b |\n| 1 | 2 |")).toBeNull();
    expect(analyser("| a | b |\n|---|")).toBeNull();
    expect(analyser("")).toBeNull();
  });
});

describe("mise en forme", () => {
  it("aligne les colonnes selon leur alignement", () => {
    expect(formater(base())).toBe(
      [
        "| Serveur |   Rôle    | CPU |",
        "| :------ | :-------: | --: |",
        "| sql01   | principal |  16 |",
        "| sql02   |  réplica  |   8 |",
      ].join("\n"),
    );
  });

  it("est stable : reformater ne change plus rien", () => {
    const une = formater(base());
    expect(formater(analyser(une)!)).toBe(une);
  });

  it("échappe les barres et garde une largeur minimale", () => {
    const t: Tableau = { entetes: ["a", ""], alignements: [null, null], lignes: [["x | y", "deux\nlignes"]] };
    const texte = formater(t);
    expect(texte).toBe(["| a      |             |", "| ------ | ----------- |", "| x \\| y | deux lignes |"].join("\n"));
    expect(analyser(texte)!.lignes[0]).toEqual(["x | y", "deux lignes"]);
  });

  it("ne coupe pas une cellule où la barre est déjà échappée", () => {
    // Saisie `x \| y` dans une cellule : une seconde barre oblique donnerait `\\|`, lu comme une fin de cellule.
    const t: Tableau = { entetes: ["a", "b"], alignements: [null, null], lignes: [["x \\| y", "fin\\\\ | z"]] };
    const relu = analyser(formater(t))!;
    expect(relu.lignes).toEqual([["x | y", "fin\\\\ | z"]]);
    expect(formater(relu)).toBe(formater(analyser(formater(relu))!));
  });

  it("compte les caractères accentués et les émojis pour un", () => {
    const t = analyser("| é |\n|---|\n| 🙂🙂🙂🙂 |")!;
    expect(formater(t).split("\n").map((l) => [...l].length)).toEqual([8, 8, 8]);
  });

  it("crée un tableau vide valide", () => {
    const texte = formater(creer(2, 3));
    expect(texte.split("\n")).toHaveLength(4);
    expect(analyser(texte)).toEqual(creer(2, 3));
    expect(creer(0, 0).entetes).toHaveLength(1);
  });
});

describe("opérations", () => {
  it("insère, supprime et déplace des lignes", () => {
    expect(insererLigne(base(), 1).lignes).toEqual([
      ["sql01", "principal", "16"],
      ["", "", ""],
      ["sql02", "réplica", "8"],
    ]);
    expect(insererLigne(base(), 99).lignes).toHaveLength(3);
    expect(supprimerLigne(base(), 0).lignes).toEqual([["sql02", "réplica", "8"]]);
    expect(deplacerLigne(base(), 1, 0).lignes.map((l) => l[0])).toEqual(["sql02", "sql01"]);
    expect(deplacerLigne(base(), 1, 2)).toEqual(base());
  });

  it("insère, supprime et déplace des colonnes avec leur alignement", () => {
    const t = insererColonne(base(), 1);
    expect(t.entetes).toEqual(["Serveur", "", "Rôle", "CPU"]);
    expect(t.alignements).toEqual(["gauche", null, "centre", "droite"]);
    expect(t.lignes[0]).toEqual(["sql01", "", "principal", "16"]);

    const s = supprimerColonne(base(), 1);
    expect(s.entetes).toEqual(["Serveur", "CPU"]);
    expect(s.alignements).toEqual(["gauche", "droite"]);
    expect(s.lignes[1]).toEqual(["sql02", "8"]);

    const d = deplacerColonne(base(), 2, 0);
    expect(d.entetes).toEqual(["CPU", "Serveur", "Rôle"]);
    expect(d.alignements).toEqual(["droite", "gauche", "centre"]);
    expect(d.lignes[0]).toEqual(["16", "sql01", "principal"]);
  });

  it("garde toujours au moins une colonne", () => {
    const t = analyser("| a |\n|---|\n| 1 |")!;
    expect(supprimerColonne(t, 0)).toBe(t);
  });

  it("change l'alignement d'une colonne", () => {
    expect(aligner(base(), 0, "droite").alignements).toEqual(["droite", "centre", "droite"]);
    expect(aligner(base(), 1, null).alignements).toEqual(["gauche", null, "droite"]);
  });

  it("ne modifie pas le tableau d'origine", () => {
    const t = base();
    insererLigne(t, 0);
    insererColonne(t, 0);
    trier(t, 2, 1);
    expect(t).toEqual(base());
  });
});

describe("tri", () => {
  const colonne = (valeurs: string[]): Tableau => ({
    entetes: ["v", "rang"],
    alignements: [null, null],
    lignes: valeurs.map((v, i) => [v, String(i)]),
  });
  const valeurs = (t: Tableau) => t.lignes.map((l) => l[0]);

  it("trie les nombres comme des nombres", () => {
    const t = colonne(["10", "9", "1 234,5", "-3", "12 %"]);
    expect(valeurs(trier(t, 0, 1))).toEqual(["-3", "9", "10", "12 %", "1 234,5"]);
    expect(valeurs(trier(t, 0, -1))).toEqual(["1 234,5", "12 %", "10", "9", "-3"]);
  });

  it("trie le texte sans tenir compte de la casse ni des accents", () => {
    const t = colonne(["zèbre", "Écureuil", "abeille", "serveur10", "serveur2"]);
    expect(valeurs(trier(t, 0, 1))).toEqual(["abeille", "Écureuil", "serveur2", "serveur10", "zèbre"]);
  });

  it("laisse les cellules vides en bas dans les deux sens", () => {
    const t = colonne(["b", "", "a"]);
    expect(valeurs(trier(t, 0, 1))).toEqual(["a", "b", ""]);
    expect(valeurs(trier(t, 0, -1))).toEqual(["b", "a", ""]);
  });

  it("est stable", () => {
    const t = colonne(["x", "x", "a", "x"]);
    expect(trier(t, 0, 1).lignes.map((l) => l[1])).toEqual(["2", "0", "1", "3"]);
    expect(trier(t, 0, -1).lignes.map((l) => l[1])).toEqual(["0", "1", "3", "2"]);
  });

  it("trie les dates ISO dans l'ordre chronologique", () => {
    const t = colonne(["2026-12-09", "2026-02-10", "2025-12-31"]);
    expect(valeurs(trier(t, 0, 1))).toEqual(["2025-12-31", "2026-02-10", "2026-12-09"]);
  });
});
