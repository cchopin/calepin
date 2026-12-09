import { describe, expect, it } from "vitest";
import { dossierParent, estDansDossier, nomDeBase, remplacerPrefixe, titre } from "./chemins";

describe("chemins", () => {
  it("extrait le nom et le dossier parent", () => {
    expect(nomDeBase("Projets/Sous/note.md")).toBe("note.md");
    expect(nomDeBase("note.md")).toBe("note.md");
    expect(dossierParent("Projets/Sous/note.md")).toBe("Projets/Sous");
    expect(dossierParent("note.md")).toBe("");
  });

  it("retire l'extension md du titre", () => {
    expect(titre("Réunion.md")).toBe("Réunion");
    expect(titre("LISEZMOI.MD")).toBe("LISEZMOI");
    expect(titre("Projets")).toBe("Projets");
    expect(titre("v1.2 notes.md")).toBe("v1.2 notes");
  });

  it("détecte l'appartenance à un dossier", () => {
    expect(estDansDossier("Projets/a.md", "Projets")).toBe(true);
    expect(estDansDossier("Projets2/a.md", "Projets")).toBe(false);
    expect(estDansDossier("Projets", "Projets")).toBe(false);
    expect(estDansDossier("a.md", "")).toBe(true);
  });

  it("recalcule les chemins après un renommage", () => {
    expect(remplacerPrefixe("a.md", "a.md", "b.md")).toBe("b.md");
    expect(remplacerPrefixe("Projets/Sous/a.md", "Projets", "Archives")).toBe("Archives/Sous/a.md");
    expect(remplacerPrefixe("Projets2/a.md", "Projets", "Archives")).toBeNull();
  });
});
