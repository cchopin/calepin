import { describe, expect, it } from "vitest";
import { ongletsAFermer } from "./onglets";

describe("ongletsAFermer", () => {
  const ids = [4, 9, 2, 7];

  it("ferme l'onglet, les autres, ceux de droite ou tous", () => {
    expect(ongletsAFermer(ids, 9, "celui-ci")).toEqual([9]);
    expect(ongletsAFermer(ids, 9, "autres")).toEqual([4, 2, 7]);
    expect(ongletsAFermer(ids, 9, "a-droite")).toEqual([2, 7]);
    expect(ongletsAFermer(ids, 9, "tous")).toEqual([4, 9, 2, 7]);
  });

  it("ne ferme rien de trop aux extrémités", () => {
    expect(ongletsAFermer(ids, 7, "a-droite")).toEqual([]);
    expect(ongletsAFermer(ids, 4, "a-droite")).toEqual([9, 2, 7]);
    expect(ongletsAFermer([5], 5, "autres")).toEqual([]);
    expect(ongletsAFermer([], 5, "tous")).toEqual([]);
  });

  it("ne ferme rien pour un onglet déjà fermé, sauf « tous »", () => {
    expect(ongletsAFermer(ids, 99, "celui-ci")).toEqual([]);
    expect(ongletsAFermer(ids, 99, "autres")).toEqual([]);
    expect(ongletsAFermer(ids, 99, "a-droite")).toEqual([]);
    expect(ongletsAFermer(ids, 99, "tous")).toEqual(ids);
  });

  it("ne modifie pas la liste reçue", () => {
    const copie = [...ids];
    ongletsAFermer(ids, 9, "tous").pop();
    expect(ids).toEqual(copie);
  });
});
