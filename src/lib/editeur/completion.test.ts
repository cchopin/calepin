import { describe, expect, it } from "vitest";
import { enCours } from "./completion";

describe("enCours", () => {
  it("reconnaît un lien en cours de frappe", () => {
    expect(enCours("voir [[")).toEqual({ genre: "lien", saisie: "" });
    expect(enCours("voir [[Comité sé")).toEqual({ genre: "lien", saisie: "Comité sé" });
    expect(enCours("voir [[A]] et [[B")).toEqual({ genre: "lien", saisie: "B" });
  });
  it("ne propose rien une fois le lien fermé ou le libellé commencé", () => {
    expect(enCours("voir [[A]]")).toBeNull();
    expect(enCours("voir [[A|lib")).toBeNull();
    expect(enCours("voir [A")).toBeNull();
  });
  it("reconnaît un tag après au moins une lettre", () => {
    expect(enCours("un #pro")).toEqual({ genre: "tag", saisie: "pro" });
    expect(enCours("#projet/al")).toEqual({ genre: "tag", saisie: "projet/al" });
    expect(enCours("#")).toBeNull();
    expect(enCours("# Titre")).toBeNull();
    expect(enCours("a#b")).toBeNull();
  });
});
