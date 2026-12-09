import { describe, expect, it } from "vitest";
import { corpsHtml, enBase64, pageHtml, sansEntete, titreDocument, typeImage, type Ressources } from "./export";

const ressources: Ressources = {
  image: async (src) => (src.startsWith("http") ? null : `data:image/png;base64,AAAA#${src}`),
  diagramme: async (code) => (code.includes("cassé") ? { erreur: "syntaxe" } : { svg: `<svg data-code="ok"></svg>` }),
};

describe("sansEntete et titreDocument", () => {
  it("retire l'en-tête YAML et trouve le titre", () => {
    const note = "---\ntags: [a]\n---\n# Plan *annuel*\n\ntexte\n";
    expect(sansEntete(note)).toBe("# Plan *annuel*\n\ntexte\n");
    expect(titreDocument(note, "plan")).toBe("Plan annuel");
    expect(titreDocument("sans titre\n", "Ma note")).toBe("Ma note");
    expect(titreDocument("```sh\n# commentaire\n```\n", "Script")).toBe("Script");
    expect(sansEntete("--- pas un en-tête\n")).toBe("--- pas un en-tête\n");
  });
});

describe("corpsHtml", () => {
  it("rend le Markdown courant, tableaux et cases comprises", async () => {
    const html = await corpsHtml("# Titre\n\n- [x] fait\n- [ ] à faire\n\n| a | b |\n|---|---|\n| 1 | 2 |\n", ressources);
    expect(html).toContain("<h1>Titre</h1>");
    expect(html).toMatch(/<input[^>]*checked[^>]*>/);
    expect(html).toContain("<table>");
    expect(html).toContain("<td>2</td>");
  });

  it("inclut les images locales et laisse les images distantes", async () => {
    const html = await corpsHtml("![a](assets/a.png) ![b](https://exemple.fr/b.png)", ressources);
    expect(html).toContain('src="data:image/png;base64,AAAA#assets/a.png"');
    expect(html).toContain('src="https://exemple.fr/b.png"');
  });

  it("rend les diagrammes Mermaid en SVG et garde le source d'un diagramme cassé", async () => {
    const html = await corpsHtml("```mermaid\ngraph TD; A-->B\n```\n\n```mermaid\ncassé <b>\n```\n\n```sql\nSELECT 1 < 2;\n```\n", ressources);
    expect(html).toContain('<figure class="diagramme"><svg data-code="ok"></svg></figure>');
    expect(html).toContain("Diagramme illisible : syntaxe");
    expect(html).toContain("cassé &lt;b&gt;");
    expect(html).toContain("SELECT 1 &lt; 2;");
  });

  it("n'interprète jamais le HTML écrit dans la note", async () => {
    const html = await corpsHtml("avant <script>alert(1)</script> après\n\n<img src=x onerror=alert(2)>\n", ressources);
    expect(html).not.toContain("<script>");
    expect(html).not.toContain("<img src=x");
    expect(html).toContain("&lt;script&gt;");
  });

  it("montre les liens internes par leur libellé, sauf dans le code", async () => {
    const html = await corpsHtml("Voir [[Projets/Plan|le plan]] et [[Coffre#partie]].\n\n`[[brut]]`\n", ressources);
    expect(html).toContain('<span class="lien-interne">le plan</span>');
    expect(html).toContain('<span class="lien-interne">Coffre</span>');
    expect(html).toContain("<code>[[brut]]</code>");
  });
});

describe("pageHtml", () => {
  it("produit une page autonome, sans ressource externe", () => {
    const page = pageHtml('Titre <1> & "co"', "<p>corps</p>");
    expect(page.startsWith("<!doctype html>")).toBe(true);
    expect(page).toContain("<title>Titre &lt;1&gt; &amp; &quot;co&quot;</title>");
    expect(page).toContain("<p>corps</p>");
    expect(page).not.toMatch(/<link|<script|src="http|@import|url\(/);
  });
});

describe("images", () => {
  it("reconnaît les types et encode en base64", () => {
    expect(typeImage("a/b/Capture.PNG")).toBe("image/png");
    expect(typeImage("photo.jpeg")).toBe("image/jpeg");
    expect(typeImage("note.md")).toBeNull();
    expect(enBase64(new Uint8Array([72, 105, 33]))).toBe("SGkh");
    expect(enBase64(new Uint8Array(70000)).length).toBe(Math.ceil(70000 / 3) * 4);
  });
});
