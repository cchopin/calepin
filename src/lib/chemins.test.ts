import { describe, expect, it } from "vitest";
import { dossierParent, estDansDossier, estLienDePartage, nomDeBase, partagesOrphelins, remplacerPrefixe, titre } from "./chemins";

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


describe("partage par un lien", () => {
  it("compte les liens laissés par une suppression", () => {
    const partages = [
      { chemin: "a/Plan.md", existe: false },
      { chemin: "a/b/Autre.md", existe: false },
      { chemin: "a/Reste.md", existe: true },
      { chemin: "ab/Voisin.md", existe: false },
    ];
    expect(partagesOrphelins(partages, "a/Plan.md")).toEqual(["a/Plan.md"]);
    expect(partagesOrphelins(partages, "a")).toHaveLength(2);
    expect(partagesOrphelins(partages, "a/Reste.md")).toEqual([]);
    expect(partagesOrphelins(partages, "z")).toEqual([]);
  });

  it("ne reconnaît que les adresses de gist", () => {
    expect(estLienDePartage("https://gist.github.com/quelquun/0123abcd")).toBe(true);
    for (const faux of [
      "http://gist.github.com/q/1",
      "https://gist.github.com.exemple.fr/q/1",
      "https://exemple.fr/https://gist.github.com/q/1",
      "file:///etc/passwd",
      "https://gist.github.com/q/1?x=<script>",
      "https://gist.github.com/q/1 autre",
      "",
    ]) {
      expect(estLienDePartage(faux)).toBe(false);
    }
  });
});
