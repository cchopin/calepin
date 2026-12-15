import { describe, expect, it } from "vitest";
import { compteRendu } from "./compte-rendu";
import { titreDocument } from "./export";
import { titresDe } from "./plan";
import { morceaux } from "./tableaux/enligne";
import { sansFermeture } from "./titres";

describe("sansFermeture", () => {
  it("retire les dièses de fermeture", () => {
    expect(sansFermeture("Plan ##  ")).toBe("Plan");
    expect(sansFermeture("C#")).toBe("C#");
    expect(sansFermeture("##")).toBe("##");
    expect(sansFermeture("Plan##", true)).toBe("Plan");
  });
});

describe("lignes hostiles", () => {
  const vide = " ".repeat(200_000);

  it("ne figent ni le plan, ni le compte rendu, ni l'export, ni les tableaux", () => {
    const depart = performance.now();
    expect(titresDe(`# a${vide}x`)).toHaveLength(1);
    compteRendu(`# a${vide}x\n## Actions\n- [ ] a${vide}x`, "note.md");
    titreDocument(`# a${" #".repeat(100_000)}x`, "note");
    for (const hostile of [" *a".repeat(60_000), "`".repeat(200_000), "**a".repeat(60_000)]) {
      expect(morceaux(hostile).map((m) => m.texte).join("")).toBe(hostile);
    }
    expect(performance.now() - depart).toBeLessThan(2000);
  });
});
