// @vitest-environment jsdom
import { markdown, markdownLanguage } from "@codemirror/lang-markdown";
import { deleteCharBackward, deleteCharForward } from "@codemirror/commands";
import { EditorState } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { afterEach, describe, expect, it } from "vitest";
import { apercu } from "./apercu";
import { basculerRepliables, repliable, repliables } from "./repliable";

const DOC = [
  "**Question 1.** Laquelle ?",
  "",
  "## Réponses",
  "",
  "<details>",
  "<summary>Réponse 1</summary>",
  "",
  "**Réponse : B.** Parce que.",
  "",
  "</details>",
  "",
  "<details open>",
  "<summary>Réponse 2</summary>",
  "",
  "Texte deux",
  "",
  "</details>",
  "",
].join("\n");

let vue: EditorView | undefined;

function monter(doc = DOC, curseur = 0) {
  const parent = document.body.appendChild(document.createElement("div"));
  vue = new EditorView({
    parent,
    state: EditorState.create({
      doc,
      selection: { anchor: curseur },
      extensions: [
        markdown({ base: markdownLanguage }),
        apercu({ urlImage: () => null, ouvrirLien: () => {}, menu: () => {}, exporter: async () => {}, signaler: () => {} }),
        repliable(),
      ],
    }),
  });
  return vue;
}

afterEach(() => {
  vue?.destroy();
  vue = undefined;
  document.body.innerHTML = "";
});

const boutons = (v: EditorView) => [...v.dom.querySelectorAll<HTMLElement>(".cm-repliable-bouton")];
const clic = (element: HTMLElement) => element.dispatchEvent(new MouseEvent("mousedown", { button: 0, bubbles: true, cancelable: true }));
const etats = (v: EditorView) => repliables(v.state).map((b) => b.ouvert);

describe("blocs repliables", () => {
  it("montre un titre par bloc, fermé sauf avec open, et cache le contenu d'un bloc fermé", () => {
    const v = monter();
    expect(boutons(v).map((b) => [b.textContent, b.getAttribute("aria-expanded")])).toEqual([
      ["Réponse 1", "false"],
      ["Réponse 2", "true"],
    ]);
    expect(v.dom.textContent).not.toContain("Parce que");
    expect(v.dom.textContent).toContain("Texte deux");
    expect(v.dom.textContent).not.toContain("<details");
    expect(v.dom.textContent).not.toContain("</details>");
  });

  it("ouvre et referme au clic sur le titre, sans toucher au texte", () => {
    const v = monter();
    clic(boutons(v)[0]);
    expect(etats(v)).toEqual([true, true]);
    expect(v.dom.textContent).toContain("Parce que");
    clic(boutons(v)[0]);
    expect(etats(v)).toEqual([false, true]);
    expect(v.dom.textContent).not.toContain("Parce que");
    expect(v.state.doc.toString()).toBe(DOC);
  });

  it("ouvre et referme au clic sur la barre, à côté du titre, sans montrer les balises", () => {
    const v = monter();
    const barre = () => boutons(v)[0].closest<HTMLElement>(".cm-line")!;
    clic(barre());
    expect(etats(v)).toEqual([true, true]);
    clic(barre());
    expect(etats(v)).toEqual([false, true]);
    expect(v.dom.textContent).not.toContain("<summary>");
  });

  it("ne montre pas la balise de fin au clic sur le bas de la carte", () => {
    const v = monter();
    const bas = [...v.dom.querySelectorAll<HTMLElement>(".cm-repliable-bas")].pop()!;
    clic(bas);
    expect(v.dom.textContent).not.toContain("</details>");
    expect(v.state.selection.main.head).toBe(DOC.indexOf("Texte deux") + "Texte deux".length + 1);
  });

  it("montre la source de l'en-tête quand le curseur y est", () => {
    const v = monter(DOC, DOC.indexOf("<summary>Réponse 1") + 3);
    expect(boutons(v).map((b) => b.textContent)).toEqual(["Réponse 2"]);
    expect(v.dom.textContent).toContain("<summary>Réponse 1</summary>");
    expect(v.dom.textContent).not.toContain("Parce que");
  });

  it("s'ouvre quand le curseur arrive dans le contenu caché", () => {
    const v = monter();
    v.dispatch({ selection: { anchor: DOC.indexOf("Parce que") } });
    expect(etats(v)).toEqual([true, true]);
  });

  it("sort le curseur du contenu quand le bloc se referme", () => {
    const v = monter(DOC, DOC.indexOf("Texte deux"));
    clic(boutons(v)[1]);
    expect(etats(v)).toEqual([false, false]);
    expect(v.state.selection.main.head).toBe(DOC.indexOf("</details>", DOC.indexOf("Texte deux")) + "</details>".length + 1);
    // Rouvert, le bloc ne montre pas sa balise de fin : le curseur n'est plus sur sa ligne.
    clic(boutons(v)[1]);
    expect(v.dom.textContent).toContain("Texte deux");
    expect(v.dom.textContent).not.toContain("</details>");
  });

  it("garde l'état d'un bloc quand le texte change au-dessus", () => {
    const v = monter();
    clic(boutons(v)[0]);
    v.dispatch({ changes: { from: 0, insert: "ligne ajoutée\n\n" } });
    expect(etats(v)).toEqual([true, true]);
  });

  it("ouvre ou ferme tous les blocs", () => {
    const v = monter();
    basculerRepliables(v, true);
    expect(etats(v)).toEqual([true, true]);
    basculerRepliables(v, false);
    expect(etats(v)).toEqual([false, false]);
  });

  it("ne dessine pas un bloc placé dans un bloc fermé", () => {
    const v = monter("<details>\n<summary>dehors</summary>\n\n<details>\n<summary>dedans</summary>\n\nx\n\n</details>\n\n</details>\n\nfin");
    v.dispatch({ selection: { anchor: v.state.doc.length } });
    expect(boutons(v).map((b) => b.textContent)).toEqual(["dehors"]);
    clic(boutons(v)[0]);
    expect(boutons(v).map((b) => b.textContent)).toEqual(["dehors", "dedans"]);
  });

  it("ouvre une carte fermée au lieu d'effacer son contenu caché", () => {
    const fin = DOC.indexOf("</details>") + "</details>".length;
    const v = monter(DOC, fin);
    deleteCharBackward(v);
    expect(v.state.doc.toString()).toBe(DOC);
    expect(repliables(v.state)[0].ouvert).toBe(true);
    expect(v.state.selection.main.head).toBe(DOC.indexOf("Parce que.") + "Parce que.".length + 1);
    // Une fois la carte ouverte, la touche efface ce qu'on voit.
    deleteCharBackward(v);
    expect(v.state.doc.length).toBe(DOC.length - 1);
  });

  it("ouvre aussi la carte quand on efface vers l'avant depuis la fin du titre", () => {
    const v = monter(DOC, DOC.indexOf("</summary>") + "</summary>".length);
    deleteCharForward(v);
    expect(v.state.doc.toString()).toBe(DOC);
    expect(repliables(v.state)[0].ouvert).toBe(true);
  });

  it("efface une carte fermée prise dans une sélection", () => {
    const v = monter(DOC);
    v.dispatch({ selection: { anchor: DOC.indexOf("<details>"), head: DOC.indexOf("<details open>") } });
    deleteCharBackward(v);
    expect(v.state.doc.toString()).not.toContain("Réponse 1");
  });
});
