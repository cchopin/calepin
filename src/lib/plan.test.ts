import { describe, expect, it } from "vitest";
import { titresDe } from "./plan";

describe("titresDe", () => {
  it("relève les titres avec leur niveau et leur ligne", () => {
    const texte = "# Un\n\ntexte\n\n## Deux ##\n   ### Trois\n#pas-un-titre\n#### \n####### sept\n";
    expect(titresDe(texte)).toEqual([
      { niveau: 1, texte: "Un", ligne: 1 },
      { niveau: 2, texte: "Deux", ligne: 5 },
      { niveau: 3, texte: "Trois", ligne: 6 },
    ]);
  });

  it("ignore l'en-tête et le code", () => {
    const texte = "---\ntitle: x\n# commentaire yaml\n---\n# Vrai\n```sh\n# commentaire\n```\n~~~~\n# autre\n```\n~~~~\n## Suite\r\n";
    expect(titresDe(texte).map((t) => t.texte)).toEqual(["Vrai", "Suite"]);
  });

  it("supporte les notes vides ou sans fin de bloc", () => {
    expect(titresDe("")).toEqual([]);
    expect(titresDe("---\nsans fin\n# Titre")).toEqual([{ niveau: 1, texte: "Titre", ligne: 3 }]);
    expect(titresDe("```\n# dans un bloc jamais fermé")).toEqual([]);
  });
});
