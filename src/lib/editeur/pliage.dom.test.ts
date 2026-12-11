// @vitest-environment jsdom
import { markdown, markdownLanguage } from "@codemirror/lang-markdown";
import { yamlFrontmatter } from "@codemirror/lang-yaml";
import { foldedRanges } from "@codemirror/language";
import { EditorState } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { afterEach, describe, expect, it } from "vitest";
import { apercu } from "./apercu";
import { basculerSectionCourante, pliage, sections, toutDeplier, toutReplier } from "./pliage";

const DOC = [
  "---",
  "tags: [essai]",
  "---",
  "# Titre 1",
  "",
  "intro",
  "",
  "## Partie A",
  "",
  "texte A",
  "",
  "### Détail",
  "",
  "texte détail",
  "",
  "## Partie B",
  "",
  "> ## Titre cité",
  "> suite",
  "",
  "```md",
  "# pas un titre",
  "```",
  "",
  "## Partie vide",
  "",
  "## Fin",
  "dernière ligne",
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
        yamlFrontmatter({ content: markdown({ base: markdownLanguage }) }),
        apercu({ urlImage: () => null, ouvrirLien: () => {}, menu: () => {}, exporter: async () => {}, signaler: () => {} }),
        pliage({ replier: "Replier", deplier: "Déplier" }),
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

const replis = (v: EditorView) => {
  const liste: string[] = [];
  foldedRanges(v.state).between(0, v.state.doc.length, (from, to) => void liste.push(v.state.sliceDoc(from, to)));
  return liste;
};
const position = (doc: string, texte: string) => doc.indexOf(texte);

describe("repli des sections", () => {
  it("trouve les sections du texte courant, sans les titres cités ni le code", () => {
    const v = monter();
    const titres = sections(v.state).map((s) => v.state.doc.lineAt(s.debut).text);
    expect(titres).toEqual(["# Titre 1", "## Partie A", "### Détail", "## Partie B", "## Fin"]);
  });

  it("arrête une section au prochain titre de même niveau, sans les lignes vides de la fin", () => {
    const v = monter();
    const [un, a, detail, , fin] = sections(v.state);
    expect(v.state.sliceDoc(a.de, a.a)).toBe("\n\ntexte A\n\n### Détail\n\ntexte détail");
    expect(v.state.sliceDoc(detail.de, detail.a)).toBe("\n\ntexte détail");
    expect(v.state.sliceDoc(fin.de, fin.a)).toBe("\ndernière ligne");
    expect(un.a).toBe(fin.a);
  });

  it("replie puis déplie la section du curseur", () => {
    const v = monter(DOC, position(DOC, "texte A"));
    expect(basculerSectionCourante(v)).toBe(true);
    expect(replis(v)).toEqual(["\n\ntexte A\n\n### Détail\n\ntexte détail"]);
    // Le curseur est remonté sur le titre : la section reste repliée.
    expect(v.state.doc.lineAt(v.state.selection.main.head).text).toBe("## Partie A");
    expect(basculerSectionCourante(v)).toBe(true);
    expect(replis(v)).toEqual([]);
  });

  it("ne fait rien hors de toute section", () => {
    const v = monter("du texte\n\nsans titre\n", 3);
    expect(basculerSectionCourante(v)).toBe(false);
  });

  it("montre un chevron par section et marque celles qui sont repliées", () => {
    const v = monter(DOC, position(DOC, "## Partie B"));
    expect(v.dom.querySelectorAll(".cm-pli")).toHaveLength(5);
    basculerSectionCourante(v);
    const replies = [...v.dom.querySelectorAll(".cm-pli-replie")];
    expect(replies).toHaveLength(1);
    expect(replies[0].closest(".cm-line")?.textContent).toContain("Partie B");
    expect(v.dom.querySelector(".cm-pli-suite")?.textContent).toBe("...");
  });

  it("replie au clic sur le chevron et déplie au clic sur la marque", () => {
    const v = monter();
    const chevron = [...v.dom.querySelectorAll<HTMLElement>(".cm-pli")].find((c) => c.closest(".cm-line")?.textContent?.includes("Fin"))!;
    chevron.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, cancelable: true, button: 0 }));
    expect(replis(v)).toEqual(["\ndernière ligne"]);
    v.dom.querySelector<HTMLElement>(".cm-pli-suite")!.click();
    expect(replis(v)).toEqual([]);
  });

  it("replie tout, puis déplie tout", () => {
    const v = monter(DOC, position(DOC, "texte détail"));
    toutReplier(v);
    expect(replis(v)).toHaveLength(5);
    expect(v.state.doc.lineAt(v.state.selection.main.head).text).toBe("# Titre 1");
    toutDeplier(v);
    expect(replis(v)).toEqual([]);
  });

  it("déplie la section où le curseur est envoyé", () => {
    const v = monter();
    toutReplier(v);
    v.dispatch({ selection: { anchor: position(DOC, "texte détail") } });
    expect(replis(v).some((r) => r.includes("texte détail"))).toBe(false);
  });
});
