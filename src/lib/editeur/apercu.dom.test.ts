// @vitest-environment jsdom
import { forceParsing } from "@codemirror/language";
import { markdown, markdownLanguage } from "@codemirror/lang-markdown";
import { yamlFrontmatter } from "@codemirror/lang-yaml";
import { EditorState } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { afterEach, describe, expect, it, vi } from "vitest";
import { apercu } from "./apercu";
import { langageDuBloc } from "./langages";
import { theme } from "./theme";

const DOC = [
  "---",
  "tags: [essai]",
  "---",
  "# Titre **gras**",
  "",
  "- [ ] à faire",
  "- puce avec [lien](https://exemple.fr)",
  "",
  "```sql",
  "SELECT name FROM sys.databases;",
  "```",
  "",
  "![capture](assets/a.png)",
  "",
  "",
].join("\n");

let vue: EditorView | undefined;
const ouvrirLien = vi.fn();

function monter(curseur = DOC.length) {
  const parent = document.body.appendChild(document.createElement("div"));
  vue = new EditorView({
    parent,
    state: EditorState.create({
      doc: DOC,
      selection: { anchor: curseur },
      extensions: [
        yamlFrontmatter({ content: markdown({ base: markdownLanguage, codeLanguages: langageDuBloc }) }),
        theme,
        apercu({ urlImage: (_, src) => `asset://localhost/${src}`, ouvrirLien: (_, url) => ouvrirLien(url), menu: () => {}, exporter: async () => {}, signaler: () => {} }),
      ],
    }),
  });
  // L'analyse du Markdown a un temps compté : sur une machine lente, le premier essai lisait un
  // document pas encore analysé. Elle est menée au bout avant de regarder le rendu.
  forceParsing(vue, DOC.length, 5000);
  return vue;
}

afterEach(() => {
  vue?.destroy();
  document.body.innerHTML = "";
  ouvrirLien.mockClear();
});

describe("live preview dans le DOM", () => {
  it("rend le document sans erreur", () => {
    const v = monter();
    const titre = v.dom.querySelector(".cm-titre-1")!;
    expect(titre.textContent).toBe("Titre gras");
    expect(v.dom.querySelectorAll(".cm-entete")).toHaveLength(3);
    expect(v.dom.querySelector(".cm-puce")).not.toBeNull();
    expect(v.dom.querySelector(".cm-lien")!.textContent).toBe("lien");
    expect(v.dom.querySelectorAll(".cm-bloc-code")).toHaveLength(3);
    expect(v.dom.querySelector(".cm-code-langue")!.textContent).toBe("sql");
    expect(v.dom.querySelector<HTMLImageElement>(".cm-image img")!.src).toBe("asset://localhost/assets/a.png");
  });

  it("révèle la syntaxe quand le curseur arrive sur la ligne", () => {
    const v = monter();
    const position = DOC.indexOf("# Titre") + 3;
    v.dispatch({ selection: { anchor: position } });
    expect(v.dom.querySelector(".cm-titre-1")!.textContent).toBe("# Titre **gras**");
    v.dispatch({ selection: { anchor: DOC.length } });
    expect(v.dom.querySelector(".cm-titre-1")!.textContent).toBe("Titre gras");
  });

  it("coche une tâche au clic et garde un Markdown standard", () => {
    const v = monter();
    v.dom.querySelector<HTMLInputElement>(".cm-case")!.click();
    expect(v.state.doc.toString()).toContain("- [x] à faire");
    expect(v.dom.querySelector<HTMLInputElement>(".cm-case")!.checked).toBe(true);
    v.dom.querySelector<HTMLInputElement>(".cm-case")!.click();
    expect(v.state.doc.toString()).toBe(DOC);
  });

  it("copie le contenu du bloc de code", async () => {
    const ecrire = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, "clipboard", { value: { writeText: ecrire }, configurable: true });
    const v = monter();
    const bouton = v.dom.querySelector<HTMLButtonElement>(".cm-code-outils button")!;
    bouton.click();
    expect(ecrire).toHaveBeenCalledWith("SELECT name FROM sys.databases;");
    expect(bouton.textContent).toBe("Copié");
  });

  it("ouvre un lien rendu au clic", () => {
    const v = monter();
    const lien = v.dom.querySelector(".cm-lien")!;
    lien.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, cancelable: true, button: 0 }));
    expect(ouvrirLien).toHaveBeenCalledWith("https://exemple.fr");
  });

  it("place le curseur sans ouvrir le lien sur la ligne en cours d'édition", () => {
    const v = monter(DOC.indexOf("puce avec"));
    const lien = v.dom.querySelector(".cm-lien")!;
    lien.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, cancelable: true, button: 0 }));
    expect(ouvrirLien).not.toHaveBeenCalled();
    lien.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, cancelable: true, button: 0, metaKey: true }));
    expect(ouvrirLien).toHaveBeenCalledWith("https://exemple.fr");
  });
});
