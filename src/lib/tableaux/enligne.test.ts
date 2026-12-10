import { describe, expect, it } from "vitest";
import { morceaux } from "./enligne";

const formes = (texte: string) =>
  morceaux(texte)
    .filter((m) => m.genre !== "texte" && m.genre !== "marque")
    .map((m) => `${m.genre}:${m.texte}`);

describe("mise en forme d'une cellule", () => {
  it("redonne toujours le source", () => {
    for (const texte of ["`sys.query_store_plan`", "a **b** _c_ ~~d~~ `e`", "rien", "", "`pas fermé", "2 * 3 * 4", "``a ` b``"]) {
      expect(morceaux(texte).map((m) => m.texte).join("")).toBe(texte);
    }
  });

  it("reconnaît le code, sans interpréter ce qu'il contient", () => {
    expect(morceaux("`sys.query_store_plan`")).toEqual([
      { genre: "marque", texte: "`" },
      { genre: "code", texte: "sys.query_store_plan" },
      { genre: "marque", texte: "`" },
    ]);
    expect(formes("clé `a_b_c` et `**x**`")).toEqual(["code:a_b_c", "code:**x**"]);
    expect(formes("``a ` b``")).toEqual(["code:a ` b"]);
  });

  it("reconnaît le gras, l'italique et le barré", () => {
    expect(formes("**gras** __aussi__ *penché* _aussi_ ~~barré~~")).toEqual([
      "gras:gras",
      "gras:aussi",
      "italique:penché",
      "italique:aussi",
      "barre:barré",
    ]);
  });

  it("laisse tranquilles les noms à tirets bas et les opérations", () => {
    expect(formes("runtime_stats_interval_id")).toEqual([]);
    expect(formes("avg_duration et max_duration")).toEqual([]);
    expect(formes("2 * 3 * 4")).toEqual([]);
    expect(formes("`pas fermé")).toEqual([]);
    expect(formes("**")).toEqual([]);
  });
});
