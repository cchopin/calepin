// @vitest-environment jsdom
import { afterEach, describe, expect, it } from "vitest";
import { garderLeClavier } from "./modales";

const attendre = () => new Promise((fin) => setTimeout(fin, 0));

let arreter: (() => void) | undefined;
afterEach(() => {
  arreter?.();
  document.body.innerHTML = "";
});

function page() {
  document.body.innerHTML = `<div class="cm-content" tabindex="0"></div><button id="autre">x</button>`;
  const note = document.querySelector<HTMLElement>(".cm-content")!;
  note.focus();
  arreter = garderLeClavier();
  return note;
}

function ouvrir(html: string): HTMLElement {
  const voile = document.createElement("div");
  voile.className = "voile";
  voile.innerHTML = html;
  document.body.append(voile);
  return voile;
}

describe("garderLeClavier", () => {
  it("donne le clavier au dialogue puis le rend à la note", async () => {
    const note = page();
    const voile = ouvrir(`<div class="cadre"><button>Fermer</button></div>`);
    await attendre();
    const cadre = voile.querySelector<HTMLElement>(".cadre")!;
    // Le cadre reçoit le clavier, pas son premier bouton : Entrée ne déclenche rien par surprise.
    expect(document.activeElement).toBe(cadre);
    voile.remove();
    await attendre();
    expect(document.activeElement).toBe(note);
  });

  it("laisse le champ que le dialogue a choisi", async () => {
    page();
    const voile = ouvrir(`<form><input id="a" /><input id="b" /></form>`);
    voile.querySelector<HTMLElement>("#b")!.focus();
    await attendre();
    expect(document.activeElement?.id).toBe("b");
  });

  it("arrête la frappe partie vers la note derrière un dialogue", async () => {
    const note = page();
    const voile = ouvrir(`<div class="cadre"></div>`);
    await attendre();
    note.focus();
    let recue = false;
    note.addEventListener("keydown", () => (recue = true));
    const frappe = new KeyboardEvent("keydown", { key: "a", bubbles: true, cancelable: true });
    note.dispatchEvent(frappe);
    expect(recue).toBe(false);
    expect(frappe.defaultPrevented).toBe(true);
    expect(voile.contains(document.activeElement)).toBe(true);
    // Échap continue son chemin : les dialogues l'écoutent sur la fenêtre.
    let echap = false;
    window.addEventListener("keydown", (e) => (echap ||= e.key === "Escape"), { once: true });
    note.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true }));
    expect(echap).toBe(true);
  });

  it("une lettre tapée sur le cadre du dialogue n'écrit rien", async () => {
    page();
    const voile = ouvrir(`<div class="cadre"><input /></div>`);
    await attendre();
    const cadre = voile.querySelector<HTMLElement>(".cadre")!;
    const lettre = new KeyboardEvent("keydown", { key: "z", bubbles: true, cancelable: true });
    cadre.dispatchEvent(lettre);
    expect(lettre.defaultPrevented).toBe(true);
    const dansChamp = new KeyboardEvent("keydown", { key: "z", bubbles: true, cancelable: true });
    voile.querySelector("input")!.dispatchEvent(dansChamp);
    expect(dansChamp.defaultPrevented).toBe(false);
  });

  it("sans dialogue, ne touche à rien", async () => {
    const note = page();
    let recue = false;
    note.addEventListener("keydown", () => (recue = true));
    note.dispatchEvent(new KeyboardEvent("keydown", { key: "a", bubbles: true }));
    expect(recue).toBe(true);
    document.querySelector<HTMLElement>("#autre")!.focus();
    await attendre();
    expect(document.activeElement?.id).toBe("autre");
  });
});
