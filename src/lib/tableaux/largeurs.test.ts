import { beforeEach, describe, expect, it } from "vitest";
import { borner, ecrireLargeurs, LARGEUR_MAX, LARGEUR_MIN, lireLargeurs, signature } from "./largeurs";

class Stock implements Storage {
  donnees = new Map<string, string>();
  plein = false;
  get length() {
    return this.donnees.size;
  }
  clear = () => this.donnees.clear();
  getItem = (cle: string) => this.donnees.get(cle) ?? null;
  key = (i: number) => [...this.donnees.keys()][i] ?? null;
  removeItem = (cle: string) => void this.donnees.delete(cle);
  setItem = (cle: string, valeur: string) => {
    if (this.plein) throw new Error("quota");
    this.donnees.set(cle, valeur);
  };
}

let stock: Stock;
beforeEach(() => (stock = new Stock()));

describe("largeurs des colonnes", () => {
  it("garde et relit les largeurs d'un tableau, par note et par en-têtes", () => {
    ecrireLargeurs(stock, "pro:Bases.md", ["Base", "Taille"], [200, null]);
    ecrireLargeurs(stock, "pro:Bases.md", ["Nom", "Rôle", "Note"], [null, 120.4, 300]);
    ecrireLargeurs(stock, "perso:Bases.md", ["Base", "Taille"], [90, 90]);
    expect(lireLargeurs(stock, "pro:Bases.md", ["Base", "Taille"])).toEqual([200, null]);
    expect(lireLargeurs(stock, "pro:Bases.md", ["Nom", "Rôle", "Note"])).toEqual([null, 120, 300]);
    expect(lireLargeurs(stock, "perso:Bases.md", ["Base", "Taille"])).toEqual([90, 90]);
    expect(lireLargeurs(stock, "pro:Autre.md", ["Base", "Taille"])).toBeNull();
  });

  it("reconnaît le tableau malgré des espaces autour des en-têtes, pas après un renommage", () => {
    ecrireLargeurs(stock, "n", ["Base", "Taille"], [200, 100]);
    expect(lireLargeurs(stock, "n", [" Base ", "Taille  "])).toEqual([200, 100]);
    expect(lireLargeurs(stock, "n", ["Bases", "Taille"])).toBeNull();
    expect(lireLargeurs(stock, "n", ["Taille", "Base"])).toBeNull();
    expect(lireLargeurs(stock, "n", ["Base", "Taille", "Plus"])).toBeNull();
    expect(signature(["a", "b"])).not.toBe(signature(["ab"]));
  });

  it("borne les largeurs", () => {
    expect(borner(5)).toBe(LARGEUR_MIN);
    expect(borner(99999)).toBe(LARGEUR_MAX);
    ecrireLargeurs(stock, "n", ["a", "b"], [1, 5000]);
    expect(lireLargeurs(stock, "n", ["a", "b"])).toEqual([LARGEUR_MIN, LARGEUR_MAX]);
  });

  it("oublie un tableau revenu à ses largeurs naturelles", () => {
    ecrireLargeurs(stock, "n", ["a", "b"], [100, 100]);
    ecrireLargeurs(stock, "n", ["a", "b"], [null, null]);
    expect(lireLargeurs(stock, "n", ["a", "b"])).toBeNull();
    expect(stock.getItem("largeurs-tableaux")).toBe("{}");
  });

  it("ignore un registre abîmé sans le faire échouer", () => {
    for (const abime of ["pas du json", "[]", "null", "3", '{"n":3}', '{"n":{"a\\u0001b":"x"}}', '{"n":{"a\\u0001b":[1]}}', '{"n":{"a\\u0001b":["x",null]}}']) {
      stock.setItem("largeurs-tableaux", abime);
      expect(lireLargeurs(stock, "n", ["a", "b"]), abime).toBeNull();
      ecrireLargeurs(stock, "n", ["a", "b"], [100, null]);
      expect(lireLargeurs(stock, "n", ["a", "b"]), abime).toEqual([100, null]);
    }
    // Des valeurs non numériques isolées redeviennent « largeur naturelle ».
    stock.setItem("largeurs-tableaux", JSON.stringify({ n: { [signature(["a", "b"])]: ["x", 120] } }));
    expect(lireLargeurs(stock, "n", ["a", "b"])).toEqual([null, 120]);
  });

  it("ne garde pas indéfiniment les notes, et survit à un stockage plein", () => {
    for (let i = 0; i < 320; i++) ecrireLargeurs(stock, `n${i}`, ["a"], [100]);
    expect(lireLargeurs(stock, "n0", ["a"])).toBeNull();
    expect(lireLargeurs(stock, "n319", ["a"])).toEqual([100]);
    expect(Object.keys(JSON.parse(stock.getItem("largeurs-tableaux")!)).length).toBe(300);
    stock.plein = true;
    expect(() => ecrireLargeurs(stock, "n", ["a"], [100])).not.toThrow();
  });
});
