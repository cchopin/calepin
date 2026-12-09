import { describe, expect, it } from "vitest";
import { classer, decouper, noter, plier } from "./palette";

const e = (libelle: string, detail?: string) => ({ libelle, detail });

describe("plier", () => {
  it("retire les accents et la casse", () => {
    expect(plier("Comité Sécurité À Noël")).toBe("comite securite a noel");
  });
});

describe("noter", () => {
  it("accepte tout pour une requête vide", () => {
    expect(noter("  ", e("Nouvelle note"))).toBe(0);
  });
  it("exige tous les mots", () => {
    expect(noter("comite absent", e("Comité sécurité"))).toBeNull();
    expect(noter("secu comite", e("Comité sécurité"))).not.toBeNull();
  });
  it("préfère le début du libellé, puis un début de mot, puis le milieu", () => {
    const debut = noter("sec", e("Sécurité"))!;
    const mot = noter("sec", e("Comité sécurité"))!;
    const milieu = noter("cur", e("Comité sécurité"))!;
    expect(debut).toBeGreaterThan(mot);
    expect(mot).toBeGreaterThan(milieu);
  });
  it("cherche aussi dans la précision, avec moins de poids", () => {
    const parDetail = noter("pro", e("Sauvegardes", "pro / mssql"))!;
    expect(parDetail).toBeGreaterThan(0);
    expect(noter("pro", e("Procédure"))!).toBeGreaterThan(parDetail);
  });
  it("retrouve des lettres dispersées", () => {
    expect(noter("ctsec", e("Comité sécurité"))).not.toBeNull();
    expect(noter("zq", e("Comité sécurité"))).toBeNull();
  });
});

describe("classer", () => {
  const entrees = [e("Journal du jour"), e("Nouvelle note"), e("Note de réunion"), e("2026-12-09 - Comité", "pro / Réunions")];
  it("garde l'ordre de départ sans requête et respecte la limite", () => {
    expect(classer(entrees, "", 2).map((x) => x.libelle)).toEqual(["Journal du jour", "Nouvelle note"]);
  });
  it("met la meilleure correspondance en tête", () => {
    expect(classer(entrees, "note", 10).map((x) => x.libelle)).toEqual(["Note de réunion", "Nouvelle note"]);
    expect(classer(entrees, "reunion", 10).map((x) => x.libelle)).toEqual(["Note de réunion", "2026-12-09 - Comité"]);
  });
});

describe("decouper", () => {
  it("sépare les passages trouvés", () => {
    expect(decouper("# Sauvegardes du soir", [[2, 13]])).toEqual([
      { texte: "# ", marque: false },
      { texte: "Sauvegardes", marque: true },
      { texte: " du soir", marque: false },
    ]);
  });
  it("ignore les marques incohérentes", () => {
    expect(decouper("abc", [[1, 2], [0, 3], [2, 2]])).toEqual([
      { texte: "a", marque: false },
      { texte: "b", marque: true },
      { texte: "c", marque: false },
    ]);
    expect(decouper("abc", [])).toEqual([{ texte: "abc", marque: false }]);
  });
});
