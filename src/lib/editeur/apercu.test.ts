import { markdown, markdownLanguage } from "@codemirror/lang-markdown";
import { yamlFrontmatter } from "@codemirror/lang-yaml";
import { ensureSyntaxTree } from "@codemirror/language";
import { EditorState } from "@codemirror/state";
import type { SyntaxNode } from "@lezer/common";
import { describe, expect, it } from "vitest";
import { basculerCase, construire, texteDuBloc } from "./apercu";
import { langageDuBloc } from "./langages";

const options = {
  urlImage: (_: EditorState, src: string) => (src.startsWith("http") ? null : `asset://${src}`),
  ouvrirLien: () => {},
  menu: () => {},
  exporter: async () => {},
  signaler: () => {},
};

function preparer(doc: string, curseur: number) {
  const etat = EditorState.create({
    doc,
    selection: { anchor: curseur },
    extensions: [yamlFrontmatter({ content: markdown({ base: markdownLanguage, codeLanguages: langageDuBloc }) })],
  });
  const arbre = ensureSyntaxTree(etat, doc.length, 5000)!;
  return { etat, arbre };
}

/** Décorations sous forme lisible : texte caché, classes posées, widgets insérés. */
function analyser(doc: string, curseur = doc.length) {
  const { etat, arbre } = preparer(doc, curseur);
  const caches: string[] = [];
  const classes: string[] = [];
  const widgets: string[] = [];
  for (const { from, to, value } of construire(etat, arbre, options)) {
    const spec = value.spec as { class?: string; widget?: object };
    if (spec.widget) widgets.push(`${spec.widget.constructor.name}@${from}`);
    if (spec.class) classes.push(`${spec.class}:${doc.slice(from, to)}`);
    else if (!spec.widget && to > from) caches.push(doc.slice(from, to));
  }
  return { caches, classes, widgets };
}

// Les exemples se terminent par une ligne vide où repose le curseur, hors de l'élément testé.

describe("live preview", () => {
  it("cache les marqueurs de titre hors de la ligne active", () => {
    const r = analyser("## Titre ##\n\n");
    expect(r.caches).toEqual(["## ", "##"]);
    expect(r.classes).toContain("cm-titre cm-titre-2:");
  });

  it("montre la syntaxe sur la ligne active", () => {
    const r = analyser("## Un **gras** et `code`\n\n", 5);
    expect(r.caches).toEqual([]);
    expect(r.classes).toContain("cm-gras:**gras**");
  });

  it("rend gras, italique, barré et code en ligne", () => {
    const r = analyser("**g** *i* ~~b~~ `c`\n\n");
    expect(r.caches).toEqual(["**", "**", "*", "*", "~~", "~~", "`", "`"]);
    expect(r.classes).toEqual(
      expect.arrayContaining(["cm-gras:**g**", "cm-italique:*i*", "cm-barre:~~b~~", "cm-code-en-ligne:c"]),
    );
  });

  it("ne garde que le texte des liens", () => {
    const r = analyser("voir [la doc](https://exemple.fr/a) et https://nu.fr\n\n");
    expect(r.caches).toEqual(["[", "](https://exemple.fr/a)"]);
    expect(r.classes).toEqual(["cm-lien:la doc", "cm-lien:https://nu.fr"]);
  });

  it("remplace puces et cases à cocher", () => {
    const r = analyser("- un\n- [ ] deux\n- [x] trois\n1. quatre\n\n");
    expect(r.widgets).toEqual(["Puce@0", "Case@5", "Case@16"]);
    expect(r.classes).toEqual(["cm-tache-faite: trois"]);
  });

  it("laisse la case en clair sur la ligne active", () => {
    expect(analyser("- [ ] deux", 8).widgets).toEqual([]);
  });

  it("bascule une case", () => {
    expect(basculerCase("[ ]")).toBe("[x]");
    expect(basculerCase("[x]")).toBe("[ ]");
    expect(basculerCase("[X]")).toBe("[ ]");
  });

  it("habille les citations et les filets", () => {
    const r = analyser("> citation\n> suite\n\n---\n\n");
    expect(r.caches).toEqual(["> ", "> "]);
    expect(r.classes.filter((c) => c === "cm-citation:")).toHaveLength(2);
    expect(r.classes).toContain("cm-filet-texte:---");
  });

  it("habille les blocs de code et cache les clôtures", () => {
    const r = analyser("```sql\nSELECT 1;\n```\n\n");
    expect(r.caches).toEqual(["```sql", "```"]);
    expect(r.widgets).toEqual(["OutilsCode@6"]);
    expect(r.classes).toEqual([
      "cm-bloc-code cm-bloc-code-debut:",
      "cm-bloc-code:",
      "cm-bloc-code cm-bloc-code-fin:",
    ]);
  });

  it("montre les clôtures quand le curseur est dans le bloc", () => {
    const r = analyser("```sql\nSELECT 1;\n```\n\n", 10);
    expect(r.caches).toEqual([]);
    expect(r.widgets).toEqual(["OutilsCode@6"]);
  });

  it("n'interprète pas le Markdown à l'intérieur du code", () => {
    const r = analyser("```\n**pas gras** [x](y)\n```\n\n`*non*`\n\n");
    expect(r.classes.some((c) => c.startsWith("cm-gras") || c.startsWith("cm-lien"))).toBe(false);
    expect(r.classes.some((c) => c.startsWith("cm-italique"))).toBe(false);
  });

  it("extrait le contenu d'un bloc pour la copie", () => {
    const doc = "```powershell\nGet-Process |\n  Sort-Object CPU\n```\n";
    const { etat, arbre } = preparer(doc, 0);
    let bloc: SyntaxNode | null = null;
    arbre.iterate({
      enter(n) {
        if (n.name === "FencedCode") bloc = n.node;
      },
    });
    expect(texteDuBloc(etat, bloc!)).toBe("Get-Process |\n  Sort-Object CPU");
  });

  it("affiche les images locales et laisse les distantes en clair", () => {
    const r = analyser("![schéma](assets/a.png)\n\n![x](https://exemple.fr/b.png)\n\n");
    expect(r.widgets).toEqual(["Image@23"]);
    expect(r.caches).toEqual(["![schéma](assets/a.png)"]);
  });

  it("isole le front matter", () => {
    const r = analyser("---\ntags: [a]\n---\n# Titre\n\n");
    expect(r.classes.filter((c) => c === "cm-entete:")).toHaveLength(3);
    expect(r.classes).toContain("cm-titre cm-titre-1:");
    expect(r.classes.some((c) => c.startsWith("cm-filet"))).toBe(false);
  });
});

describe("langages des blocs de code", () => {
  it("reconnaît les langages attendus", () => {
    for (const nom of ["sql", "tsql", "powershell", "ps1", "bash", "sh", "python", "json", "yaml", "yml"]) {
      expect(langageDuBloc(nom), nom).not.toBeNull();
    }
    expect(langageDuBloc("PowerShell {1,3}")).toBe(langageDuBloc("powershell"));
    expect(langageDuBloc("mermaid")).toBeNull();
    expect(langageDuBloc("constructor")).toBeNull();
    expect(langageDuBloc("")).toBeNull();
  });
});
