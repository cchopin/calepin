// @vitest-environment jsdom
import { markdown, markdownLanguage } from "@codemirror/lang-markdown";
import { ensureSyntaxTree } from "@codemirror/language";
import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { construire } from "./apercu";
import { dimensionnerSvg, messageErreur } from "./mermaid";
import { blocMermaid, MODELES } from "./mermaid-modeles";

const options = {
  urlImage: () => null,
  ouvrirLien: () => {},
  menu: () => {},
  exporter: async () => {},
  signaler: () => {},
};

function decorations(doc: string, curseur: number) {
  const etat = EditorState.create({
    doc,
    selection: { anchor: curseur },
    extensions: [markdown({ base: markdownLanguage })],
  });
  return construire(etat, ensureSyntaxTree(etat, doc.length, 5000)!, options).map(({ from, to, value }) => {
    const spec = value.spec as { widget?: { constructor: { name: string }; sourceVisible?: boolean }; class?: string };
    return { from, to, widget: spec.widget?.constructor.name, source: spec.widget?.sourceVisible, classe: spec.class };
  });
}

const DOC = "Avant\n\n```mermaid\nflowchart TD\n  A --> B\n```\n\nAprès\n";
const DEBUT = DOC.indexOf("```mermaid");
const FIN = DOC.indexOf("```\n\nAprès") + 3;

describe("blocs mermaid", () => {
  it("remplace le source par le diagramme quand le curseur est ailleurs", () => {
    const d = decorations(DOC, 0);
    expect(d).toEqual([{ from: DEBUT, to: FIN, widget: "DiagrammeWidget", source: false, classe: undefined }]);
  });

  it("garde le source et place le diagramme en dessous quand le curseur est dans le bloc", () => {
    const d = decorations(DOC, DEBUT + 15);
    const diagramme = d.filter((x) => x.widget === "DiagrammeWidget");
    expect(diagramme).toEqual([{ from: FIN, to: FIN, widget: "DiagrammeWidget", source: true, classe: undefined }]);
    expect(d.filter((x) => x.classe?.includes("cm-bloc-code"))).toHaveLength(4);
  });

  it("ne touche pas aux autres langages", () => {
    const d = decorations("```sql\nSELECT 1\n```\n\n", 20);
    expect(d.some((x) => x.widget === "DiagrammeWidget")).toBe(false);
  });

  it("gère un bloc non fermé en fin de document", () => {
    const d = decorations("```mermaid\nflowchart TD", 5);
    expect(d.filter((x) => x.widget === "DiagrammeWidget")).toHaveLength(1);
  });
});

describe("modèles de diagrammes", () => {
  it("fournit les cinq modèles dans un bloc mermaid", () => {
    expect(Object.keys(MODELES).sort()).toEqual(["er", "etat", "flowchart", "gantt", "sequence"]);
    for (const nom of Object.keys(MODELES) as (keyof typeof MODELES)[]) {
      const bloc = blocMermaid(nom);
      expect(bloc.startsWith("```mermaid\n")).toBe(true);
      expect(bloc.endsWith("\n```")).toBe(true);
    }
  });

  it("date le Gantt du jour", () => {
    expect(blocMermaid("gantt", new Date(2026, 11, 9))).toContain(":a1, 2026-12-09, 5d");
  });
});

describe("export", () => {
  it("donne des dimensions explicites au SVG", () => {
    const r = dimensionnerSvg('<svg viewBox="0 0 320.4 180" width="100%" style="max-width: 320px; color: red;"><g/></svg>')!;
    expect(r.largeur).toBe(321);
    expect(r.hauteur).toBe(180);
    expect(r.svg).toContain('width="321"');
    expect(r.svg).toContain('height="180"');
    expect(r.svg).toContain('xmlns="http://www.w3.org/2000/svg"');
    expect(r.svg).not.toContain("max-width");
    expect(r.svg).toContain("color: red");
  });

  it("refuse un SVG sans cadre exploitable", () => {
    expect(dimensionnerSvg("<svg><g/></svg>")).toBeNull();
    expect(dimensionnerSvg('<svg viewBox="0 0 0 10"/>')).toBeNull();
    expect(dimensionnerSvg("<p>pas un svg</p>")).toBeNull();
  });
});

describe("messages d'erreur", () => {
  it("résume une erreur de syntaxe avec sa ligne", () => {
    const erreur = new Error(
      "Parse error on line 3:\n...A --> B  B -- > C\n----------------^\nExpecting 'SEMI', 'NEWLINE', got 'NODE_STRING'",
    );
    expect(messageErreur(erreur)).toBe("Erreur de syntaxe à la ligne 3\n...A --> B  B -- > C\n----------------^");
  });

  it("garde les autres messages tels quels", () => {
    expect(messageErreur(new Error("No diagram type detected matching given configuration for text: abc"))).toBe(
      "No diagram type detected matching given configuration for text: abc",
    );
    expect(messageErreur("")).toBe("Diagramme invalide");
  });
});
