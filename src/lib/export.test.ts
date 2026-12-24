import { describe, expect, it } from "vitest";
import { markdownAutonome, markdownPartage } from "./export";
import { adresseSure, corpsHtml, enBase64, pageHtml, preparerRepliables, repliableHtml, sansEntete, titreDocument, typeImage, type Ressources } from "./export";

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

  it("ne garde que les liens vers le web, le mail ou une adresse relative", async () => {
    const html = await corpsHtml(
      "[a](javascript:alert(1)) [b](JaVaScRiPt:alert(2)) [c](data:text/html,x) [d](https://exemple.fr) [e](mailto:a@exemple.fr) [f](assets/req.sql) [g](#partie) <javascript:alert(3)>",
      ressources,
    );
    expect(html).not.toMatch(/href="(?:javascript|data)/i);
    expect(html).toContain('href="https://exemple.fr"');
    expect(html).toContain('href="mailto:a@exemple.fr"');
    expect(html).toContain('href="assets/req.sql"');
    expect(html).toContain('href="#partie"');
    expect(adresseSure("java\tscript:alert(1)")).toBe("#");
    expect(adresseSure(" vbscript:x")).toBe("#");
    expect(adresseSure("file:///etc/passwd")).toBe("#");
    expect(adresseSure("notes/a:b.md")).toBe("notes/a:b.md");
  });

  it("montre les liens internes par leur libellé, sauf dans le code", async () => {
    const html = await corpsHtml("Voir [[Projets/Plan|le plan]] et [[Coffre#partie]].\n\n`[[brut]]`\n", ressources);
    expect(html).toContain('<span class="lien-interne">le plan</span>');
    expect(html).toContain('<span class="lien-interne">Coffre</span>');
    expect(html).toContain("<code>[[brut]]</code>");
  });
});

describe("blocs repliables", () => {
  it("garde les blocs repliables, sans leurs attributs, et rend leur contenu", async () => {
    const html = await corpsHtml(
      '<details onclick="alert(1)" open>\n<summary>Réponse <b onclick="x">1</b></summary>\n\n**B.** Texte\n\n</details>\n',
      ressources,
    );
    expect(html).toContain("<details open>\n<summary>Réponse 1</summary>");
    expect(html).toContain("<strong>B.</strong>");
    expect(html).toContain("</details>");
    expect(html).not.toContain("onclick");
  });

  it("échappe tout autre HTML, même mêlé à un bloc repliable", async () => {
    const html = await corpsHtml("<details>\n<script>alert(1)</script>\n\ntexte\n\n</details>\n", ressources);
    expect(html).not.toContain("<script>");
    expect(html).toContain("&lt;script&gt;");
    expect(repliableHtml("<details>\n<img src=x onerror=alert(1)>")).toBeNull();
    expect(repliableHtml("<summary>seul</summary>")).toBe("<summary>seul</summary>\n");
  });
});

describe("blocs repliables mal formés", () => {
  it("rend le contenu d'un bloc écrit sans lignes vides", async () => {
    const html = await corpsHtml("<details>\n<summary>T</summary>\n**gras**\n</details>\nsuite\n", ressources);
    expect(html).toContain("<details>\n<summary>T</summary>");
    expect(html).toContain("<strong>gras</strong>");
    expect(html).toContain("</details>\n<p>suite</p>");
  });

  it("n'ouvre pas un bloc jamais fermé et ne garde pas une fermeture seule", async () => {
    const html = await corpsHtml("</details>\n\n<details>\n<summary>T</summary>\n\ncontenu\n\n# Suite\n", ressources);
    expect(html).not.toContain("<details>");
    expect(html).not.toContain("</details>");
    expect(html).toContain("&lt;details&gt;");
    expect(html).toContain("<h1>Suite</h1>");
  });

  it("écrit comme du texte toutes les balises d'une ouverture jamais fermée", async () => {
    const html = await corpsHtml("<details><summary><b>T</b></summary>\n\n# Suite\n", ressources);
    expect(html).not.toMatch(/<(details|summary|b)>/);
    expect(html).toContain("&lt;details&gt;&lt;summary&gt;&lt;b&gt;T&lt;/b&gt;&lt;/summary&gt;");
    expect(html).toContain("<h1>Suite</h1>");
  });

  it("ne touche ni au code ni à une note sans bloc", () => {
    const code = "```\n<details>\n```\n";
    expect(preparerRepliables(code)).toBe(code);
    expect(preparerRepliables("simple\ntexte")).toBe("simple\ntexte");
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

describe("markdownAutonome", () => {
  it("remplace les liens internes par leur texte", async () => {
    const note = "Voir [[Plan]], [[Projets/Plan de reprise#étapes]], [[Plan|le plan]] et [[perso:Lectures]].\n";
    expect(await markdownAutonome(note, ressources)).toBe("Voir Plan, Plan de reprise, le plan et Lectures.\n");
  });

  it("inclut les images locales et laisse les autres", async () => {
    const note = '![a](assets/a.png) ![b](https://exemple.fr/b.png) ![c](<assets/c d.png> "titre")\n';
    expect(await markdownAutonome(note, ressources)).toBe(
      '![a](data:image/png;base64,AAAA#assets/a.png) ![b](https://exemple.fr/b.png) ![c](data:image/png;base64,AAAA#assets/c d.png "titre")\n',
    );
    const illisible = { image: async () => Promise.reject(new Error("absent")) };
    expect(await markdownAutonome("![a](assets/a.png)", illisible)).toBe("![a](assets/a.png)");
  });

  it("ne touche ni au code ni à l'en-tête", async () => {
    const note = "---\ntags: [a]\n---\n`[[Plan]]` et [[Plan]]\n\n```sql\nSELECT '[[x]]'; -- ![a](a.png)\n```\n~~~~\n[[y]]\n~~~\n[[z]]\n~~~~\n[[fin]]\n";
    expect(await markdownAutonome(note, ressources)).toBe(
      "---\ntags: [a]\n---\n`[[Plan]]` et Plan\n\n```sql\nSELECT '[[x]]'; -- ![a](a.png)\n```\n~~~~\n[[y]]\n~~~\n[[z]]\n~~~~\nfin\n",
    );
  });
});

describe("markdownPartage", () => {
  it("remplace les liens internes et retire les images de l'espace", async () => {
    const note = "Voir [[Plan|le plan]].\n\n![Schéma *réseau*](assets/s.png) ![](<assets/mon image.png> \"t\") ![](assets/a%20b.png)\n";
    expect(await markdownPartage(note)).toEqual({
      texte:
        "Voir le plan.\n\n*(image non partagée : Schéma réseau)* *(image non partagée : mon image.png)* *(image non partagée : a b.png)*\n",
      images: [],
      imagesOmises: 3,
    });
  });

  it("garde les images du web et le code", async () => {
    const note = "![logo](https://exemple.fr/l.png) ![x](//cdn.exemple.fr/x.png)\n\n```\n![a](a.png) [[b]]\n```\n`![c](c.png)`\n";
    expect(await markdownPartage(note)).toEqual({ texte: note, images: [], imagesOmises: 0 });
  });

  it("ne laisse passer ni adresse data ni chemin local", async () => {
    const note = "![a](data:image/png;base64,AAAA) ![b](file:///Users/x/b.png) ![c](/absolu/c.png) ![d](%E0%A4%A.png)\n";
    const { texte, imagesOmises } = await markdownPartage(note);
    expect(imagesOmises).toBe(4);
    expect(texte).not.toMatch(/data:|file:|absolu/);
  });

  it("joint les images de l'espace et les cite par leur numéro", async () => {
    const note =
      "![Schéma $&](assets/s.png \"titre\") ![](<assets/mon image.png>) ![encore](assets/s.png) ![x](absente.png) ![w](https://exemple.fr/w.png)\n\n`![c](assets/s.png)`\n";
    const demandes: string[] = [];
    const jointe = async (src: string) => {
      demandes.push(src);
      if (src === "absente.png") return null;
      return `Projets/${src}`;
    };
    expect(await markdownPartage(note, jointe)).toEqual({
      texte:
        "![Schéma $&](carnet-image://0/ \"titre\") ![](carnet-image://1/) ![encore](carnet-image://0/) *(image non partagée : x)* ![w](https://exemple.fr/w.png)\n\n`![c](assets/s.png)`\n",
      images: ["Projets/assets/s.png", "Projets/assets/mon image.png"],
      imagesOmises: 1,
    });
    // Ni les images du web ni le code ne sont proposés à la jonction.
    expect(demandes).toEqual(["assets/s.png", "assets/mon image.png", "assets/s.png", "absente.png"]);
  });

  it("mentionne l'image si la vérification échoue, et n'accepte pas une marque écrite à la main", async () => {
    const refus = async () => {
      throw new Error("espace illisible");
    };
    expect((await markdownPartage("![a](a.png)\n", refus)).texte).toBe("*(image non partagée : a)*\n");
    const { texte, images } = await markdownPartage("![a](carnet-image://0/)\n");
    expect(images).toEqual([]);
    expect(texte).not.toContain("carnet-image");
  });

  it("traite deux fois la même image et les textes avec un dollar", async () => {
    expect((await markdownPartage("![$&](a.png) ![$&](a.png)\n")).texte).toBe(
      "*(image non partagée : $&)* *(image non partagée : $&)*\n",
    );
  });
});

describe("markdownAutonome, cas limites", () => {
  it("garde un dollar dans les données d'une image", async () => {
    const source = { image: async () => "data:x;$&$1" };
    expect(await markdownAutonome("![a](a.png)", source)).toBe("![a](data:x;$&$1)");
  });
});

describe("page exportée", () => {
  it("interdit tout script, même si du HTML passait dans le corps", () => {
    const page = pageHtml("Titre", "<p>x</p>");
    expect(page).toContain("default-src 'none'");
    expect(page).not.toContain("script-src");
  });
});
