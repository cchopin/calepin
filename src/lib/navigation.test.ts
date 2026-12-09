import { describe, expect, it } from "vitest";
import { ajouterRecent, lireLieux, Parcours } from "./navigation";

const lieu = (chemin: string, espace = "pro") => ({ espace, chemin });
const tout = () => true;

describe("Parcours", () => {
  it("recule et avance comme un navigateur", () => {
    const p = new Parcours();
    for (const c of ["a.md", "b.md", "c.md"]) p.visiter(lieu(c));
    expect(p.aller(-1, tout)).toEqual(lieu("b.md"));
    expect(p.aller(-1, tout)).toEqual(lieu("a.md"));
    expect(p.aller(-1, tout)).toBeNull();
    expect(p.aller(1, tout)).toEqual(lieu("b.md"));
    // Rouvrir la note courante ne casse pas la suite.
    p.visiter(lieu("b.md"));
    expect(p.aller(1, tout)).toEqual(lieu("c.md"));
    expect(p.aller(1, tout)).toBeNull();
  });

  it("oublie la suite quand on part ailleurs", () => {
    const p = new Parcours();
    for (const c of ["a.md", "b.md", "c.md"]) p.visiter(lieu(c));
    p.aller(-1, tout);
    p.visiter(lieu("d.md"));
    expect(p.aller(1, tout)).toBeNull();
    expect(p.aller(-1, tout)).toEqual(lieu("b.md"));
  });

  it("saute les notes disparues", () => {
    const p = new Parcours();
    for (const c of ["a.md", "b.md", "c.md"]) p.visiter(lieu(c));
    expect(p.aller(-1, (l) => l.chemin !== "b.md")).toEqual(lieu("a.md"));
    expect(p.aller(1, (l) => l.chemin !== "b.md")).toEqual(lieu("c.md"));
  });

  it("distingue les espaces", () => {
    const p = new Parcours();
    p.visiter(lieu("a.md", "pro"));
    p.visiter(lieu("a.md", "perso"));
    expect(p.aller(-1, tout)).toEqual(lieu("a.md", "pro"));
  });
});

describe("récents", () => {
  it("place la dernière visite en tête, sans doublon, avec une limite", () => {
    let recents = [lieu("a.md"), lieu("b.md")];
    recents = ajouterRecent(recents, lieu("b.md"));
    expect(recents).toEqual([lieu("b.md"), lieu("a.md")]);
    recents = ajouterRecent(recents, lieu("c.md"), 2);
    expect(recents).toEqual([lieu("c.md"), lieu("b.md")]);
  });

  it("relit une liste enregistrée sans se fier à sa forme", () => {
    expect(lireLieux('[{"espace":"pro","chemin":"a.md","x":1},{"chemin":3},null,"z"]')).toEqual([lieu("a.md")]);
    expect(lireLieux("pas du json")).toEqual([]);
    expect(lireLieux(null)).toEqual([]);
    expect(lireLieux('{"espace":"pro"}')).toEqual([]);
  });
});
