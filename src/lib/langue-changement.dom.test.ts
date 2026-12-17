// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ReglageLangue } from "./langue";

const etapes: string[] = [];
let ecritureRefusee = false;
vi.mock("./api", () => ({
  ecrireNote: async () => {
    if (ecritureRefusee) throw "disque plein";
    etapes.push("note enregistrée");
  },
  // Le système d'essai est en français.
  definirLangue: async (reglage: ReglageLangue) => {
    etapes.push(`réglage ${reglage}`);
    return reglage === "en" ? "en" : "fr";
  },
}));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => ({}) }));
vi.stubGlobal("location", { reload: () => void etapes.push("rechargement") });

const { changerLangue, etat, pont } = await import("./etat.svelte");

beforeEach(() => {
  etapes.length = 0;
  ecritureRefusee = false;
  etat.langue = "systeme";
  etat.onglets.splice(0);
});

// Texte en cours dans l'éditeur.
pont.texte = () => "après";

const noteModifiee = () => etat.onglets.push({ id: 1, espace: "e", chemin: "A.md", contenu: "avant", modifie: true });

describe("changement de langue", () => {
  it("enregistre les notes avant de recharger l'interface", async () => {
    noteModifiee();
    await changerLangue("en");
    expect(etapes).toEqual(["note enregistrée", "réglage en", "rechargement"]);
    expect(etat.langue).toBe("en");
  });

  it("ne recharge rien quand la langue affichée est déjà la bonne", async () => {
    await changerLangue("fr");
    expect(etapes).toEqual(["réglage fr"]);
    expect(etat.langue).toBe("fr");
  });

  it("garde la langue et le texte d'une note qui ne s'enregistre pas", async () => {
    ecritureRefusee = true;
    noteModifiee();
    await changerLangue("en");
    expect(etapes).toEqual(["réglage systeme"]);
    expect(etat.langue).toBe("systeme");
    expect(etat.onglets[0].modifie).toBe(true);
  });
});
