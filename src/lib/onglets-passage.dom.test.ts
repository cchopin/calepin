// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from "vitest";

const ecrites: string[] = [];
vi.mock("./api", () => ({
  lireNote: async (_espace: string, chemin: string) => {
    if (chemin === "Absente.md") throw new Error("introuvable");
    return `# ${chemin}\n`;
  },
  ecrireNote: async (_espace: string, chemin: string) => void ecrites.push(chemin),
}));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => ({}) }));

const { etat, fermerOnglets, garderOnglet, marquerModifie, ouvrirNote } = await import("./etat.svelte");

const barre = () => etat.onglets.map((o) => (o.provisoire ? `(${o.chemin})` : o.chemin));
const actif = () => etat.onglets.find((o) => o.id === etat.actif)?.chemin;

beforeEach(() => {
  etat.onglets.splice(0);
  etat.actif = null;
  etat.erreur = null;
  ecrites.length = 0;
});

describe("onglets de passage", () => {
  it("une note regardée remplace la précédente note regardée", async () => {
    await ouvrirNote("e", "A.md");
    expect(barre()).toEqual(["(A.md)"]);
    await ouvrirNote("e", "B.md");
    await ouvrirNote("e", "C.md");
    expect(barre()).toEqual(["(C.md)"]);
    expect(actif()).toBe("C.md");
  });

  it("un onglet gardé reste, et l'onglet de passage garde sa place dans la barre", async () => {
    await ouvrirNote("e", "A.md", true);
    await ouvrirNote("e", "B.md");
    await ouvrirNote("e", "C.md", true);
    expect(barre()).toEqual(["A.md", "(B.md)", "C.md"]);
    await ouvrirNote("e", "D.md");
    expect(barre()).toEqual(["A.md", "(D.md)", "C.md"]);
    expect(actif()).toBe("D.md");
  });

  it("cliquer dans la note, y écrire ou la rouvrir pour de bon la garde", async () => {
    await ouvrirNote("e", "A.md");
    garderOnglet();
    await ouvrirNote("e", "B.md");
    marquerModifie(etat.actif!);
    await ouvrirNote("e", "C.md");
    await ouvrirNote("e", "C.md", true);
    await ouvrirNote("e", "D.md");
    expect(barre()).toEqual(["A.md", "B.md", "C.md", "(D.md)"]);
  });

  it("rouvrir une note déjà ouverte ne change ni sa place ni son état", async () => {
    await ouvrirNote("e", "A.md", true);
    await ouvrirNote("e", "B.md");
    await ouvrirNote("e", "A.md");
    expect(barre()).toEqual(["A.md", "(B.md)"]);
    expect(actif()).toBe("A.md");
    await ouvrirNote("e", "B.md");
    expect(barre()).toEqual(["A.md", "(B.md)"]);
    expect(actif()).toBe("B.md");
  });

  it("une note introuvable ne ferme pas l'onglet de passage", async () => {
    await ouvrirNote("e", "A.md");
    await ouvrirNote("e", "Absente.md");
    expect(barre()).toEqual(["(A.md)"]);
    expect(actif()).toBe("A.md");
  });

  it("le même chemin dans deux espaces fait deux onglets", async () => {
    await ouvrirNote("e", "A.md", true);
    await ouvrirNote("f", "A.md", true);
    expect(etat.onglets.map((o) => o.espace)).toEqual(["e", "f"]);
  });

  it("deux ouvertures simultanées de la même note ne font qu'un onglet", async () => {
    await Promise.all([ouvrirNote("e", "A.md"), ouvrirNote("e", "A.md", true)]);
    expect(barre()).toEqual(["A.md"]);
  });

  it("ferme les autres, ceux de droite ou tous, et garde un onglet affiché", async () => {
    for (const chemin of ["A.md", "B.md", "C.md", "D.md"]) await ouvrirNote("e", chemin, true);
    const id = (chemin: string) => etat.onglets.find((o) => o.chemin === chemin)!.id;
    await fermerOnglets(id("B.md"), "a-droite");
    expect(barre()).toEqual(["A.md", "B.md"]);
    expect(actif()).toBe("B.md");
    await ouvrirNote("e", "C.md", true);
    await fermerOnglets(id("A.md"), "autres");
    expect(barre()).toEqual(["A.md"]);
    expect(actif()).toBe("A.md");
    await fermerOnglets(id("A.md"), "tous");
    expect(barre()).toEqual([]);
    expect(etat.actif).toBeNull();
  });
});
