import { describe, expect, it } from "vitest";
import { aplatir, compterDues, dateLisible, enRetard, filtrer, filtresVides, jour, personnes, type ActionSituee } from "./actions";

const action = (texte: string, echeance: string | null, noms: string[] = [], espace = "pro"): ActionSituee => ({
  espace,
  chemin: "Réunions/a.md",
  ligne: 1,
  texte,
  personnes: noms,
  echeance,
});

const AUJOURDHUI = "2026-12-09";
const toutes = [
  action("sans date", null, ["claire"]),
  action("en retard", "2026-12-01", ["Paul"]),
  action("du jour", "2026-12-09", ["Claire", "paul"]),
  action("dans 7 jours", "2026-12-16", [], "perso"),
  action("dans 8 jours", "2026-12-17"),
];
const textes = (liste: ActionSituee[]) => liste.map((a) => a.texte);

describe("actions ouvertes", () => {
  it("met les actions à plat avec leur espace", () => {
    const { espace: _, ...nue } = action("x", null);
    expect(aplatir([{ espace: "pro", actions: [nue] }, { espace: "perso", actions: [] }])).toEqual([action("x", null)]);
  });

  it("trie par échéance, sans échéance en dernier", () => {
    expect(textes(filtrer(toutes, filtresVides(), AUJOURDHUI))).toEqual([
      "en retard",
      "du jour",
      "dans 7 jours",
      "dans 8 jours",
      "sans date",
    ]);
  });

  it("filtre par espace et par personne, sans tenir compte de la casse", () => {
    expect(textes(filtrer(toutes, { ...filtresVides(), espace: "perso" }, AUJOURDHUI))).toEqual(["dans 7 jours"]);
    expect(textes(filtrer(toutes, { ...filtresVides(), personne: "claire" }, AUJOURDHUI))).toEqual(["du jour", "sans date"]);
  });

  it("filtre par échéance", () => {
    const par = (echeance: Parameters<typeof filtrer>[1]["echeance"]) =>
      textes(filtrer(toutes, { ...filtresVides(), echeance }, AUJOURDHUI));
    expect(par("retard")).toEqual(["en retard"]);
    expect(par("aujourdhui")).toEqual(["du jour"]);
    expect(par("semaine")).toEqual(["du jour", "dans 7 jours"]);
    expect(par("sans")).toEqual(["sans date"]);
  });

  it("liste les personnes sans doublon", () => {
    expect(personnes(toutes)).toEqual(["claire", "Paul"]);
  });

  it("formate les dates", () => {
    expect(jour(new Date(2026, 0, 5))).toBe("2026-01-05");
    expect(dateLisible("2026-12-09")).toBe("09/12/2026");
    expect(enRetard(toutes[1], AUJOURDHUI)).toBe(true);
    expect(enRetard(toutes[2], AUJOURDHUI)).toBe(false);
    expect(enRetard(toutes[0], AUJOURDHUI)).toBe(false);
  });

  it("passe d'un mois à l'autre pour les 7 jours", () => {
    const fin = [action("janvier", "2027-01-02"), action("trop loin", "2027-01-06")];
    expect(textes(filtrer(fin, { ...filtresVides(), echeance: "semaine" }, "2026-12-29"))).toEqual(["janvier"]);
  });
});

describe("actions qui pressent", () => {
  it("réunit le jour et les retards", () => {
    const retenues = filtrer(toutes, { ...filtresVides(), echeance: "afaire" }, AUJOURDHUI).map((a) => a.texte);
    expect(retenues).toEqual(["en retard", "du jour"]);
    expect(compterDues(toutes, AUJOURDHUI)).toBe(2);
    expect(compterDues([], AUJOURDHUI)).toBe(0);
  });

  it("ne compte que l'espace demandé", () => {
    const melange = toutes.map((a, i) => ({ ...a, espace: i === 1 ? "ici" : "ailleurs" }));
    const dues = melange.filter((a) => a.echeance !== null && a.echeance <= AUJOURDHUI);
    expect(compterDues(melange, AUJOURDHUI, "ici")).toBe(dues.filter((a) => a.espace === "ici").length);
    expect(compterDues(melange, AUJOURDHUI, "vide")).toBe(0);
  });
});
