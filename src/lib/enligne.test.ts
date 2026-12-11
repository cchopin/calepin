import { describe, expect, it } from "vitest";
import { morceauxEnLigne, texteNu, type Morceau } from "./enligne";

const nu = { gras: false, italique: false, barre: false, code: false, lien: null };
const m = (texte: string, style: Partial<Morceau> = {}): Morceau => ({ ...nu, ...style, texte });

describe("texte en ligne", () => {
  it("laisse un texte simple tel quel", () => {
    expect(morceauxEnLigne("@claire vérifier les sauvegardes")).toEqual([m("@claire vérifier les sauvegardes")]);
  });

  it("montre le libellé d'un lien et garde sa cible", () => {
    expect(morceauxEnLigne("@c faire le [SRP](https://exemple.fr/srp_1/) [kill](https://exemple.fr/k)")).toEqual([
      m("@c faire le "),
      m("SRP", { lien: { genre: "adresse", cible: "https://exemple.fr/srp_1/" } }),
      m(" "),
      m("kill", { lien: { genre: "adresse", cible: "https://exemple.fr/k" } }),
    ]);
  });

  it("garde telle qu'écrite la cible d'un lien vers une note", () => {
    expect(morceauxEnLigne("voir [le plan](../Projet/Plan%20A.md)")[1].lien).toEqual({ genre: "adresse", cible: "../Projet/Plan%20A.md" });
  });

  it("reconnaît une adresse écrite sans crochets", () => {
    expect(morceauxEnLigne("lire https://exemple.fr/a puis")).toEqual([
      m("lire "),
      m("https://exemple.fr/a", { lien: { genre: "adresse", cible: "https://exemple.fr/a" } }),
      m(" puis"),
    ]);
  });

  it("reconnaît les liens internes, avec ou sans libellé", () => {
    expect(morceauxEnLigne("relire [[Projet Atlas]] et [[Point Atlas#Suites|le point]]")).toEqual([
      m("relire "),
      m("Projet Atlas", { lien: { genre: "interne", cible: "Projet Atlas" } }),
      m(" et "),
      m("le point", { lien: { genre: "interne", cible: "Point Atlas" } }),
    ]);
  });

  it("rend le gras, l'italique, le barré et le code", () => {
    expect(morceauxEnLigne("**gras** *italique* ~~barré~~ `code`")).toEqual([
      m("gras", { gras: true }),
      m(" "),
      m("italique", { italique: true }),
      m(" "),
      m("barré", { barre: true }),
      m(" "),
      m("code", { code: true }),
    ]);
  });

  it("cumule les mises en forme imbriquées", () => {
    expect(morceauxEnLigne("**[kill](https://exemple.fr) *vite***")).toEqual([
      m("kill", { gras: true, lien: { genre: "adresse", cible: "https://exemple.fr" } }),
      m(" ", { gras: true }),
      m("vite", { gras: true, italique: true }),
    ]);
  });

  it("ne lit rien dans le code", () => {
    expect(morceauxEnLigne("`[[note]] **x** <b>`")).toEqual([m("[[note]] **x** <b>", { code: true })]);
  });

  it("garde les signes qui ne sont pas du Markdown", () => {
    expect(texteNu("a < b & c, 2 * 3 * 4, snake_case_nom, \\*pas italique\\*")).toBe("a < b & c, 2 * 3 * 4, snake_case_nom, *pas italique*");
    expect(texteNu("un <b>mot</b> et [pas un lien]")).toBe("un <b>mot</b> et [pas un lien]");
  });

  it("remplace une image par son texte", () => {
    expect(texteNu("voir ![le schéma](assets/s.png)")).toBe("voir le schéma");
  });

  it("donne le texte sans les signes", () => {
    expect(texteNu("faire le [SRP](https://exemple.fr) avec **soin**")).toBe("faire le SRP avec soin");
  });
});
