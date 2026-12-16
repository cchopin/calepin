// @vitest-environment jsdom
import { flushSync, mount, tick, unmount } from "svelte";
import { afterEach, describe, expect, it, vi } from "vitest";

const importer = vi.fn();
const choisir = vi.fn();
vi.mock("./api", () => ({
  dossierDesEspaces: () => Promise.resolve({ dossier: "/notes", partage: true, distant: "git@exemple:n.git" }),
  importerObsidian: importer,
  listerNotes: () => Promise.resolve([]),
}));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => ({}) }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: choisir }));

const { etat } = await import("./etat.svelte");
const { default: Dialogue } = await import("./composants/DialogueObsidian.svelte");

const BILAN = { notes: 3, pieces: 1, modeles: 1, journal: 1, liens: 4, inclusions: 1, ignores: 0, introuvables: ["Atlas : perdue.png"], illisibles: [], non_repris: [], demesurees: [], trop_gros: [] };
const attendre = async () => {
  for (let i = 0; i < 20; i++) await tick();
  await new Promise((r) => setTimeout(r));
  flushSync();
};
let dialogue: ReturnType<typeof mount> | undefined;

async function ouvrir() {
  etat.dialogueObsidian = true;
  etat.erreur = null;
  choisir.mockResolvedValue("/Users/x/Mon coffre");
  dialogue = mount(Dialogue, { target: document.body });
  await attendre();
  document.querySelector<HTMLButtonElement>(".dossier button")!.click();
  await attendre();
}
const envoyer = async () => {
  document.querySelector("form")!.dispatchEvent(new SubmitEvent("submit", { cancelable: true, bubbles: true }));
  await attendre();
};

afterEach(() => {
  if (dialogue) void unmount(dialogue);
  document.body.innerHTML = "";
  importer.mockReset();
});

describe("import d'un coffre Obsidian", () => {
  it("propose nom et dossier d'après le coffre, prévient de l'envoi, puis montre le bilan", async () => {
    await ouvrir();
    expect([...document.querySelectorAll("input")].map((i) => i.value)).toEqual(["/Users/x/Mon coffre", "Mon coffre", "/notes/Mon coffre"]);
    expect(document.body.textContent).toContain("git@exemple:n.git");
    importer.mockResolvedValue({ config: { espaces: [], espace_actif: null }, bilan: BILAN });
    await envoyer();
    expect(importer).toHaveBeenCalledWith("/Users/x/Mon coffre", "Mon coffre", "/notes/Mon coffre");
    expect(document.querySelector("h2")!.textContent).toBe("Import terminé");
    expect([...document.querySelectorAll("li")].map((l) => l.textContent)).toEqual(["Atlas : perdue.png"]);
    await envoyer();
    expect(etat.dialogueObsidian).toBe(false);
  });

  it("garde la saisie et signale l'erreur si l'import échoue", async () => {
    await ouvrir();
    importer.mockRejectedValue("ce dossier n'est pas un coffre Obsidian");
    await envoyer();
    expect(etat.erreur).toContain("coffre Obsidian");
    expect(etat.dialogueObsidian).toBe(true);
    expect(document.querySelector("input")!.value).toBe("/Users/x/Mon coffre");
    // Un nouvel essai réussi efface l'erreur.
    importer.mockResolvedValue({ config: { espaces: [], espace_actif: null }, bilan: BILAN });
    await envoyer();
    expect(etat.erreur).toBeNull();
  });
});
