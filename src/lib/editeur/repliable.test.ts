import { describe, expect, it } from "vitest";
import { blocRepliable, reperer, texteDuResume } from "./repliable";

const lignes = (texte: string) => texte.split("\n");

describe("reperer", () => {
  it("reconnaît un bloc avec son résumé sur la ligne suivante", () => {
    expect(reperer(lignes("avant\n<details>\n<summary>Réponse 1</summary>\n\n**B.** Texte\n\n</details>\naprès"))).toEqual([
      { debut: 1, entete: 2, fin: 6, resume: "Réponse 1", ouvert: false },
    ]);
  });

  it("reconnaît le résumé sur la même ligne, l'attribut open et un bloc sans résumé", () => {
    expect(reperer(lignes("<details open><summary>A</summary>\nx\n</details>\n<details>\ny\n</details>"))).toEqual([
      { debut: 0, entete: 0, fin: 2, resume: "A", ouvert: true },
      { debut: 3, entete: 3, fin: 5, resume: null, ouvert: false },
    ]);
  });

  it("suit les blocs imbriqués, dans l'ordre du texte", () => {
    const blocs = reperer(lignes("<details>\n<summary>dehors</summary>\n<details>\n<summary>dedans</summary>\nx\n</details>\n</details>"));
    expect(blocs.map((b) => [b.resume, b.debut, b.fin])).toEqual([
      ["dehors", 0, 6],
      ["dedans", 2, 5],
    ]);
  });

  it("ignore le code, un bloc jamais fermé et une fermeture orpheline", () => {
    expect(reperer(lignes("```html\n<details>\n</details>\n```\n</details>\n<details>\n<summary>sans fin</summary>"))).toEqual([]);
    expect(reperer(lignes("~~~~\n```\n<details>\n</details>\n~~~~\n<details>\nx\n</details>"))).toEqual([
      { debut: 5, entete: 5, fin: 7, resume: null, ouvert: false },
    ]);
  });

  it("laisse de côté une forme qu'il ne sait pas dessiner, sans fausser les blocs voisins", () => {
    expect(reperer(lignes("<details>\n<details>texte\nx\n</details>\n</details>")).map((b) => [b.debut, b.fin])).toEqual([[0, 4]]);
    expect(reperer(lignes("<details><summary>a</summary>b</details>"))).toEqual([]);
  });

  it("reste rapide sur une très longue ligne", () => {
    const longue = `<details ${"a ".repeat(200_000)}`;
    const debut = performance.now();
    expect(reperer([longue, `<summary>${"</summary> ".repeat(50_000)}x`, "</details>"])).toEqual([]);
    expect(performance.now() - debut).toBeLessThan(500);
  });
});

describe("texteDuResume", () => {
  it("retire les balises et décode les entités courantes", () => {
    expect(texteDuResume(" <strong>Réponse</strong> 1 &amp; 2 &lt;3 ")).toBe("Réponse 1 & 2 <3");
  });
});

describe("blocRepliable", () => {
  it("écrit un bloc que reperer reconnaît", () => {
    expect(reperer(lignes(blocRepliable("Titre", "Texte")))).toEqual([{ debut: 0, entete: 1, fin: 5, resume: "Titre", ouvert: false }]);
  });
});
