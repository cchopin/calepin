import { describe, expect, it } from "vitest";
import { cheminImage, classerLien, encoderCible, resoudreRelatif } from "./liens";

describe("liens", () => {
  it("résout les chemins relatifs sans sortir de l'espace", () => {
    expect(resoudreRelatif("Projets/Sous", "assets/a.png")).toBe("Projets/Sous/assets/a.png");
    expect(resoudreRelatif("Projets/Sous", "../autre.md")).toBe("Projets/autre.md");
    expect(resoudreRelatif("Projets", "./a.md")).toBe("Projets/a.md");
    expect(resoudreRelatif("Projets", "/racine.md")).toBe("racine.md");
    expect(resoudreRelatif("", "../dehors.md")).toBeNull();
    expect(resoudreRelatif("Projets", "../../dehors.md")).toBeNull();
  });

  it("classe les liens", () => {
    expect(classerLien("https://exemple.fr/a", "")).toEqual({ genre: "externe", url: "https://exemple.fr/a" });
    expect(classerLien("mailto:a@b.fr", "")).toEqual({ genre: "externe", url: "mailto:a@b.fr" });
    expect(classerLien("file:///etc/passwd", "")).toEqual({ genre: "inconnue" });
    expect(classerLien("javascript:alert(1)", "")).toEqual({ genre: "inconnue" });
    expect(classerLien("Suivi%20projet.md#actions", "Réunions")).toEqual({
      genre: "note",
      chemin: "Réunions/Suivi projet.md",
    });
    expect(classerLien("../../x.md", "a")).toEqual({ genre: "inconnue" });
    expect(classerLien("document.pdf", "")).toEqual({ genre: "inconnue" });
  });

  it("ne rend que les images locales de l'espace", () => {
    expect(cheminImage("assets/capture%201.png", "Notes")).toBe("Notes/assets/capture 1.png");
    expect(cheminImage("https://exemple.fr/a.png", "Notes")).toBeNull();
    expect(cheminImage("//exemple.fr/a.png", "Notes")).toBeNull();
    expect(cheminImage("data:image/png;base64,AAAA", "Notes")).toBeNull();
    expect(cheminImage("../../a.png", "Notes")).toBeNull();
  });

  it("encode les cibles pour le Markdown", () => {
    expect(encoderCible("assets/ma capture (1).png")).toBe("assets/ma%20capture%20%281%29.png");
    expect(encoderCible("assets/été.png")).toBe("assets/été.png");
  });
});
