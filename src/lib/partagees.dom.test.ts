// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from "vitest";

const reponses = new Map<string, { promesse: Promise<string[]>; rendre: (v: string[]) => void; refuser: (e: unknown) => void }>();

function attente(espace: string) {
  let rendre!: (v: string[]) => void;
  let refuser!: (e: unknown) => void;
  const promesse = new Promise<string[]>((oui, non) => {
    rendre = oui;
    refuser = non;
  });
  reponses.set(espace, { promesse, rendre, refuser });
  return promesse;
}

vi.mock("./api", () => ({ notesPartagees: (espace: string) => attente(espace) }));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => ({}) }));

const { actualiserPartagees, estPartagee, etat } = await import("./etat.svelte");

beforeEach(() => {
  reponses.clear();
  etat.partagees = { espace: null, chemins: [] };
});

describe("notes partagées de la note ouverte", () => {
  it("reconnaît une note partagée dans son espace seulement", async () => {
    const fin = actualiserPartagees("pro");
    reponses.get("pro")!.rendre(["Projets/Audit.md"]);
    await fin;
    expect(estPartagee("pro", "Projets/Audit.md")).toBe(true);
    expect(estPartagee("pro", "Projets/Autre.md")).toBe(false);
    // Le même chemin dans un autre espace n'est pas partagé.
    expect(estPartagee("perso", "Projets/Audit.md")).toBe(false);
  });

  it("ignore une réponse arrivée après une demande plus récente", async () => {
    const ancienne = actualiserPartagees("pro");
    const recente = actualiserPartagees("perso");
    reponses.get("perso")!.rendre(["Liste.md"]);
    await recente;
    reponses.get("pro")!.rendre(["Projets/Audit.md"]);
    await ancienne;
    expect(etat.partagees).toEqual({ espace: "perso", chemins: ["Liste.md"] });
  });

  it("n'affiche aucune note partagée si la liste est illisible", async () => {
    etat.partagees = { espace: "pro", chemins: ["Projets/Audit.md"] };
    const fin = actualiserPartagees("pro");
    reponses.get("pro")!.refuser("registre illisible");
    await fin;
    expect(estPartagee("pro", "Projets/Audit.md")).toBe(false);
  });
});
