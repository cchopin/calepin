import { describe, expect, it } from "vitest";
import { adresseCollee, cheminImage, classerLien, encoderCible, lienColle, resoudreRelatif } from "./liens";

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
    expect(classerLien("document.pdf", "")).toEqual({ genre: "fichier", chemin: "document.pdf" });
    expect(classerLien("assets/requ%C3%AAte%20(1).sql#l3", "Projets")).toEqual({
      genre: "fichier",
      chemin: "Projets/assets/requête (1).sql",
    });
    expect(classerLien("../../secret.txt", "a")).toEqual({ genre: "inconnue" });
    expect(classerLien("#ancre", "a")).toEqual({ genre: "inconnue" });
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

describe("collage d'une adresse", () => {
  it("reconnaît une adresse seule", () => {
    expect(adresseCollee("  https://exemple.fr/a?b=1#c \n")).toBe("https://exemple.fr/a?b=1#c");
    expect(adresseCollee("mailto:claire@exemple.fr")).toBe("mailto:claire@exemple.fr");
    expect(adresseCollee("https://fr.wikipedia.org/wiki/Git_(logiciel)")).toBe(
      "https://fr.wikipedia.org/wiki/Git_%28logiciel%29",
    );
    expect(adresseCollee("voir https://exemple.fr")).toBeNull();
    expect(adresseCollee("https://a.fr https://b.fr")).toBeNull();
    expect(adresseCollee("ftp://exemple.fr")).toBeNull();
    expect(adresseCollee("javascript:alert(1)")).toBeNull();
  });

  it("fait un lien de la sélection", () => {
    expect(lienColle("la doc", "https://exemple.fr")).toBe("[la doc](https://exemple.fr)");
    expect(lienColle("point [1]", "https://exemple.fr")).toBe("[point \\[1\\]](https://exemple.fr)");
    // Un crochet déjà échappé n'est pas échappé deux fois ; une barre oblique finale ne casse pas le lien.
    expect(lienColle("point \\[1\\]", "https://exemple.fr")).toBe("[point \\[1\\]](https://exemple.fr)");
    expect(lienColle("C:\\", "https://exemple.fr")).toBe("[C:\\\\](https://exemple.fr)");
    // Collage ordinaire : pas une adresse, plusieurs lignes, ou une adresse qui en remplace une autre.
    expect(lienColle("la doc", "du texte")).toBeNull();
    expect(lienColle("deux\nlignes", "https://exemple.fr")).toBeNull();
    expect(lienColle("https://ancien.fr", "https://exemple.fr")).toBeNull();
    expect(lienColle("  ", "https://exemple.fr")).toBeNull();
  });
});
