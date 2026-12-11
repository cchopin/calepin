import { describe, expect, it } from "vitest";
import { decaler, grilleDuMois, joursDuJournal, memeMois } from "./journal";

describe("calendrier du journal", () => {
  it("relève les jours qui ont une note", () => {
    const jours = joursDuJournal([
      "Journal/2026/2026-12-09.md",
      "Journal/2025/2025-01-31.md",
      "Journal/2026/notes.md",
      "Projets/2026-12-10.md",
      "Journal/2026/Sous/2026-12-11.md",
    ]);
    expect([...jours].sort()).toEqual(["2025-01-31", "2026-12-09"]);
  });

  it("dessine le mois du lundi au dimanche, complété par les mois voisins", () => {
    const decembre = grilleDuMois("2026-12-11");
    expect(decembre).toHaveLength(5);
    expect(decembre[0]).toEqual(["2026-11-30", "2026-12-01", "2026-12-02", "2026-12-03", "2026-12-04", "2026-12-05", "2026-12-06"]);
    expect(decembre[4][6]).toBe("2027-01-03");
    // Février 2027 commence un lundi et tient en quatre semaines ; mars 2026 finit sur une sixième.
    expect(grilleDuMois("2027-02-15")).toHaveLength(4);
    expect(grilleDuMois("2027-02-15")[0][0]).toBe("2027-02-01");
    expect(grilleDuMois("2026-08-01")).toHaveLength(6);
    expect(grilleDuMois("2026-08-01")[5]).toContain("2026-08-31");
  });

  it("décale d'un jour, d'une semaine ou d'un mois", () => {
    expect(decaler("2026-12-31", 1)).toBe("2027-01-01");
    expect(decaler("2026-03-01", -7)).toBe("2026-02-22");
    expect(decaler("2026-12-11", 0, -1)).toBe("2026-11-11");
    expect(decaler("2026-01-31", 0, 1)).toBe("2026-02-28");
    expect(decaler("2026-12-15", 0, 1)).toBe("2027-01-15");
  });

  it("compare les mois", () => {
    expect(memeMois("2026-12-01", "2026-12-31")).toBe(true);
    expect(memeMois("2026-12-01", "2027-12-01")).toBe(false);
  });
});
