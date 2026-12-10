import { describe, expect, it } from "vitest";
import { borneLargeur, LARGEUR_BARRE, ongletsAFermer } from "./onglets";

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

describe("borneLargeur", () => {
  it("garde une largeur raisonnable", () => {
    expect(borneLargeur(300)).toBe(300);
    expect(borneLargeur(299.6)).toBe(300);
    expect(borneLargeur(10)).toBe(180);
    expect(borneLargeur(-50)).toBe(180);
    expect(borneLargeur(5000)).toBe(600);
  });

  it("ne dépasse pas la moitié de la fenêtre, sans passer sous le minimum", () => {
    expect(borneLargeur(500, 800)).toBe(400);
    expect(borneLargeur(500, 2000)).toBe(500);
    expect(borneLargeur(500, 200)).toBe(180);
  });

  it("revient à la largeur d'origine pour une valeur illisible", () => {
    expect(borneLargeur(Number.NaN)).toBe(LARGEUR_BARRE);
    expect(borneLargeur(Number("abc"))).toBe(LARGEUR_BARRE);
    expect(borneLargeur(Infinity)).toBe(LARGEUR_BARRE);
  });
});
