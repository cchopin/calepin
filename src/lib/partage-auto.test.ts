import { describe, expect, it } from "vitest";
import { actualiserPartages, arreterPartages, type Actualisation, type Outils } from "./partage-auto";

function monde(notes: Record<string, string>, issue: (chemin: string, contenu: string) => Actualisation | Error) {
  const envois: string[] = [];
  const messages: string[] = [];
  const outils: Outils = {
    lister: async () => Object.keys(notes),
    lire: async (_e, chemin) => {
      if (notes[chemin] === "<absente>") throw new Error("introuvable");
      return notes[chemin];
    },
    preparer: async (_e, brut, chemin) => ({ titre: chemin, contenu: brut.toUpperCase(), images: [`${brut}.png`] }),
    actualiser: async (_e, chemin, _t, contenu, images) => {
      envois.push(`${chemin}=${contenu}+${images.join()}`);
      const r = issue(chemin, contenu);
      if (r instanceof Error) throw r;
      return r;
    },
    signaler: (m) => messages.push(m),
  };
  return { outils, envois, messages };
}

describe("mise à jour automatique des liens de partage", () => {
  it("envoie le texte préparé de chaque note partagée et compte les liens mis à jour", async () => {
    const m = monde({ "A.md": "a", "Projets/B.md": "b" }, (chemin) => (chemin === "A.md" ? "publiee" : "inchangee"));
    expect(await actualiserPartages("pro", m.outils, new Set())).toBe(1);
    expect(m.envois).toEqual(["A.md=A+a.png", "Projets/B.md=B+b.png"]);
    expect(m.messages).toEqual([]);
  });

  it("passe une note supprimée et continue avec les autres", async () => {
    const m = monde({ "A.md": "<absente>", "B.md": "b" }, () => "publiee");
    expect(await actualiserPartages("pro", m.outils, new Set())).toBe(1);
    expect(m.envois).toEqual(["B.md=B+b.png"]);
    expect(m.messages).toEqual([]);
  });

  it("ne dit rien quand ce Mac n'a pas de token", async () => {
    const m = monde({ "A.md": "a" }, () => "sans_token");
    expect(await actualiserPartages("pro", m.outils, new Set())).toBe(0);
    expect(m.messages).toEqual([]);
  });

  it("signale un refus une seule fois, puis de nouveau s'il revient après un succès", async () => {
    let issue: Actualisation | Error = new Error("la ligne 3 contient ce qui ressemble à un secret");
    const m = monde({ "Projets/A.md": "a", "B.md": "b" }, (chemin) => (chemin === "B.md" ? "publiee" : issue));
    const dejaDit = new Set<string>();
    expect(await actualiserPartages("pro", m.outils, dejaDit)).toBe(1);
    await actualiserPartages("pro", m.outils, dejaDit);
    expect(m.messages).toEqual(["Le lien de « A » n'a pas été mis à jour : la ligne 3 contient ce qui ressemble à un secret"]);
    issue = "publiee";
    await actualiserPartages("pro", m.outils, dejaDit);
    issue = new Error("la ligne 3 contient ce qui ressemble à un secret");
    await actualiserPartages("pro", m.outils, dejaDit);
    expect(m.messages).toHaveLength(2);
  });

  it("signale un lien disparu de GitHub sans le recréer", async () => {
    const m = monde({ "A.md": "a" }, () => "disparue");
    const dejaDit = new Set<string>();
    await actualiserPartages("pro", m.outils, dejaDit);
    await actualiserPartages("pro", m.outils, dejaDit);
    expect(m.messages).toHaveLength(1);
    expect(m.messages[0]).toContain("n'existe plus sur GitHub");
  });

  it("n'échoue pas si la liste des partages est illisible", async () => {
    const m = monde({}, () => "publiee");
    m.outils.lister = async () => {
      throw new Error("registre illisible");
    };
    expect(await actualiserPartages("pro", m.outils, new Set())).toBe(0);
  });
});

describe("arrêt du partage des notes supprimées", () => {
  it("ne dit rien si aucune note supprimée n'était partagée", async () => {
    expect(await arreterPartages([], async () => {})).toBeNull();
  });

  it("arrête chaque lien et le confirme", async () => {
    const arretes: string[] = [];
    const arreter = async (chemin: string) => void arretes.push(chemin);
    expect(await arreterPartages(["A.md"], arreter)).toBe("Cette note était partagée : son lien est supprimé.");
    expect(await arreterPartages(["d/B.md", "d/C.md"], arreter)).toBe(
      "2 notes supprimées étaient partagées : leurs liens sont supprimés.",
    );
    expect(arretes).toEqual(["A.md", "d/B.md", "d/C.md"]);
  });

  it("signale les liens restés en ligne, avec la cause, et continue après un échec", async () => {
    const arretes: string[] = [];
    const arreter = async (chemin: string) => {
      if (chemin !== "d/C.md") throw "aucun token GitHub pour le partage";
      arretes.push(chemin);
    };
    expect(await arreterPartages(["A.md"], arreter)).toBe(
      "Cette note était partagée et son lien est toujours en ligne. Arrêtez-le depuis Fichier, Partager par un lien (aucun token GitHub pour le partage).",
    );
    expect(await arreterPartages(["d/B.md", "d/C.md"], arreter)).toContain("Le lien d'une note supprimée est toujours en ligne.");
    expect(await arreterPartages(["d/A.md", "d/B.md", "d/C.md"], arreter)).toContain(
      "Les liens de 2 notes supprimées sont toujours en ligne. Arrêtez-les",
    );
    expect(arretes).toEqual(["d/C.md", "d/C.md"]);
  });
});
