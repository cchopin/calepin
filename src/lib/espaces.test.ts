import { describe, expect, it } from "vitest";
import { compterNotes, couleurEspace, ICONES_ESPACE, iconeEspace, initiale, statistiques } from "./espaces";

describe("habillage des espaces", () => {
  it("attribue une couleur stable", () => {
    expect(couleurEspace("pro")).toBe(couleurEspace("pro"));
    expect(couleurEspace("pro")).toMatch(/^#[0-9a-f]{6}$/);
    expect(new Set(["pro", "perso", "autres"].map(couleurEspace)).size).toBeGreaterThan(1);
  });

  it("ne retient qu'une icône connue, au nom accepté par l'application", () => {
    expect(iconeEspace("maison")).toBe("maison");
    expect(iconeEspace("inconnue")).toBeNull();
    expect(iconeEspace(null)).toBeNull();
    for (const [nom, libelle] of ICONES_ESPACE) {
      expect(nom).toMatch(/^[a-z-]{1,24}$/);
      expect(libelle).not.toBe("");
    }
    expect(new Set(ICONES_ESPACE.map(([nom]) => nom)).size).toBe(ICONES_ESPACE.length);
  });

  it("donne l'initiale en majuscule", () => {
    expect(initiale("pro")).toBe("P");
    expect(initiale(" équipe")).toBe("É");
    expect(initiale("")).toBe("?");
  });

  it("compte les notes dans les sous-dossiers", () => {
    const note = { dossier: false, enfants: [] };
    expect(compterNotes([note, { dossier: true, enfants: [note, { dossier: true, enfants: [note] }] }])).toBe(3);
    expect(compterNotes([])).toBe(0);
  });

  it("compte mots et caractères hors front matter", () => {
    expect(statistiques("---\ntags: [a]\n---\n# L'état du serveur sql-01\n")).toEqual({ mots: 4, caracteres: 22 });
    expect(statistiques("")).toEqual({ mots: 0, caracteres: 0 });
  });
});
