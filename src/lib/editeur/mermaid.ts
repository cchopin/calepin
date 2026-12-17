// Diagrammes Mermaid : rendu en direct, message d'erreur lisible, export SVG et PNG.
// La bibliothèque, volumineuse, n'est chargée qu'au premier diagramme rencontré.

import { syntaxTree } from "@codemirror/language";
import { EditorView, WidgetType } from "@codemirror/view";
import type { SyntaxNode } from "@lezer/common";
import { tr } from "../langue";

/** Enregistre un fichier exporté ; l'emplacement est choisi par l'utilisateur. */
export type Exporter = (nom: string, octets: Uint8Array) => Promise<void>;

type Resultat = { svg: string } | { erreur: string };

const sombre = () => typeof matchMedia === "function" && matchMedia("(prefers-color-scheme: dark)").matches;

let themeApplique: string | null = null;
let file: Promise<unknown> = Promise.resolve();
let compteur = 0;
const cache = new Map<string, Resultat>();
const TAILLE_CACHE = 60;

/** Largeur à partir de laquelle un libellé de diagramme passe à la ligne. */
export const LARGEUR_LIBELLE = 420;

async function moteur(enSombre: boolean) {
  const mermaid = (await import("mermaid")).default;
  const theme = enSombre ? "dark" : "default";
  if (theme !== themeApplique) {
    mermaid.initialize({
      startOnLoad: false,
      // « strict » : pas de HTML ni de scripts dans les diagrammes, pas de liens cliquables.
      securityLevel: "strict",
      theme,
      // Libellés en texte SVG : indispensable pour l'export PNG et pour ouvrir le SVG ailleurs.
      htmlLabels: false,
      // Un libellé n'est renvoyé à la ligne que s'il est vraiment long : un nom de table ou de vue
      // sans espace ne doit pas être coupé au milieu.
      flowchart: { wrappingWidth: LARGEUR_LIBELLE },
      suppressErrorRendering: true,
      fontFamily: '-apple-system, BlinkMacSystemFont, "Helvetica Neue", sans-serif',
    });
    themeApplique = theme;
  }
  return mermaid;
}

/** Première ligne utile d'une erreur Mermaid, sans le jargon de l'analyseur. */
export function messageErreur(erreur: unknown): string {
  const brut = erreur instanceof Error ? erreur.message : String(erreur);
  const lignes = brut.split("\n").map((l) => l.trimEnd());
  const ligne = /line (\d+)/i.exec(lignes[0] ?? "");
  if (/^(Parse|Lexical) error/i.test(lignes[0] ?? "")) {
    const extrait = lignes.slice(1, 3).join("\n");
    return `${ligne ? tr("Erreur de syntaxe à la ligne {0}", ligne[1]) : tr("Erreur de syntaxe")}\n${extrait}`.trimEnd();
  }
  return lignes.filter((l) => l.trim() !== "").slice(0, 4).join("\n") || tr("Diagramme invalide");
}

/**
 * Rend un diagramme. Les rendus se suivent un par un et sont mis en cache par thème.
 * `clair` impose le thème clair, pour un document exporté ou imprimé.
 */
export function rendre(code: string, clair = false): Promise<Resultat> {
  const enSombre = !clair && sombre();
  const cle = `${enSombre ? "sombre" : "clair"}\n${code}`;
  const connu = cache.get(cle);
  if (connu) return Promise.resolve(connu);
  const tache = file.then(async (): Promise<Resultat> => {
    let resultat: Resultat;
    if (code.trim() === "") {
      resultat = { erreur: tr("Diagramme vide") };
    } else {
      const id = `carnet-mermaid-${++compteur}`;
      try {
        const mermaid = await moteur(enSombre);
        resultat = { svg: (await mermaid.render(id, code)).svg };
      } catch (e) {
        resultat = { erreur: messageErreur(e) };
      } finally {
        // Mermaid peut laisser un conteneur de travail dans la page après un échec.
        document.getElementById(id)?.remove();
        document.getElementById(`d${id}`)?.remove();
      }
    }
    if (cache.size >= TAILLE_CACHE) cache.delete(cache.keys().next().value!);
    cache.set(cle, resultat);
    return resultat;
  });
  file = tache.catch(() => {});
  return tache;
}

/**
 * Donne au SVG des dimensions explicites, tirées de son `viewBox`, pour qu'il s'ouvre
 * à la bonne taille hors de Carnet et puisse être converti en image.
 */
export function dimensionnerSvg(svg: string): { svg: string; largeur: number; hauteur: number } | null {
  const document = new DOMParser().parseFromString(svg, "image/svg+xml");
  const racine = document.documentElement;
  if (racine.nodeName.toLowerCase() !== "svg") return null;
  const cadre = (racine.getAttribute("viewBox") ?? "").trim().split(/[\s,]+/).map(Number);
  if (cadre.length !== 4 || cadre.some(Number.isNaN) || cadre[2] <= 0 || cadre[3] <= 0) return null;
  const largeur = Math.ceil(cadre[2]);
  const hauteur = Math.ceil(cadre[3]);
  racine.setAttribute("width", String(largeur));
  racine.setAttribute("height", String(hauteur));
  racine.setAttribute("xmlns", "http://www.w3.org/2000/svg");
  const style = (racine.getAttribute("style") ?? "").replace(/max-width:[^;]*;?/g, "").trim();
  if (style) racine.setAttribute("style", style);
  else racine.removeAttribute("style");
  return { svg: new XMLSerializer().serializeToString(racine), largeur, hauteur };
}

const ECHELLE_PNG = 2;

async function versPng(svg: string, largeur: number, hauteur: number): Promise<Uint8Array> {
  const image = new Image();
  await new Promise<void>((resolve, reject) => {
    image.onload = () => resolve();
    image.onerror = () => reject(new Error(tr("conversion du diagramme en image impossible")));
    image.src = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(svg);
  });
  const toile = document.createElement("canvas");
  toile.width = largeur * ECHELLE_PNG;
  toile.height = hauteur * ECHELLE_PNG;
  const contexte = toile.getContext("2d")!;
  contexte.fillStyle = sombre() ? "#1c1d21" : "#ffffff";
  contexte.fillRect(0, 0, toile.width, toile.height);
  contexte.drawImage(image, 0, 0, toile.width, toile.height);
  const png = await new Promise<Blob | null>((resolve) => toile.toBlob(resolve, "image/png"));
  if (!png) throw new Error(tr("conversion du diagramme en image impossible"));
  return new Uint8Array(await png.arrayBuffer());
}

// --- Widget ---

interface Hote extends HTMLElement {
  code: string;
  sourceVisible: boolean;
  /** Dernier SVG rendu avec succès, pour l'export. */
  svg: string | null;
  minuterie?: ReturnType<typeof setTimeout>;
}

const DELAI_RENDU = 250;

function blocDe(vue: EditorView, hote: Hote): SyntaxNode | null {
  const position = vue.posAtDOM(hote);
  for (const cote of [1, -1] as const) {
    let noeud: SyntaxNode | null = syntaxTree(vue.state).resolveInner(position, cote);
    while (noeud && noeud.name !== "FencedCode") noeud = noeud.parent;
    if (noeud) return noeud;
  }
  return null;
}

async function afficher(hote: Hote, vue: EditorView) {
  const code = hote.code;
  const resultat = await rendre(code);
  if (hote.code !== code || !hote.isConnected) return;
  const dessin = hote.querySelector<HTMLElement>(".cm-mermaid-dessin")!;
  const erreur = hote.querySelector<HTMLElement>(".cm-mermaid-erreur")!;
  if ("svg" in resultat) {
    hote.svg = resultat.svg;
    dessin.innerHTML = resultat.svg;
    dessin.hidden = false;
    dessin.classList.remove("cm-mermaid-perime");
    erreur.hidden = true;
  } else {
    // Le dernier diagramme valide reste affiché, estompé, sous le message.
    dessin.classList.add("cm-mermaid-perime");
    dessin.hidden = hote.svg === null;
    erreur.textContent = resultat.erreur;
    erreur.hidden = false;
  }
  hote.querySelectorAll<HTMLButtonElement>(".cm-mermaid-export").forEach((b) => (b.disabled = hote.svg === null));
  vue.requestMeasure();
}

function basculerSource(hote: Hote, vue: EditorView) {
  const bloc = blocDe(vue, hote);
  if (!bloc) return;
  const doc = vue.state.doc;
  if (hote.sourceVisible) {
    // Sortir du bloc suffit à masquer le source. En fin de document, on ajoute une ligne où aller.
    if (bloc.to >= doc.length) {
      vue.dispatch({ changes: { from: doc.length, insert: "\n" }, selection: { anchor: doc.length + 1 } });
    } else {
      vue.dispatch({ selection: { anchor: bloc.to + 1 } });
    }
  } else {
    const premiere = doc.lineAt(bloc.from);
    const debut = premiere.number < doc.lines ? doc.line(premiere.number + 1).from : premiere.to;
    vue.dispatch({ selection: { anchor: Math.min(debut, bloc.to) }, scrollIntoView: true });
  }
  vue.focus();
}

async function exporter(hote: Hote, format: "svg" | "png", enregistrer: Exporter) {
  if (!hote.svg) return;
  const dimensionne = dimensionnerSvg(hote.svg);
  if (!dimensionne) throw new Error(tr("diagramme sans dimensions exploitables"));
  const octets =
    format === "svg"
      ? new TextEncoder().encode(dimensionne.svg)
      : await versPng(dimensionne.svg, dimensionne.largeur, dimensionne.hauteur);
  await enregistrer(`diagramme.${format}`, octets);
}

function libelleBascule(hote: Hote) {
  hote.querySelector(".cm-mermaid-bascule")!.textContent = hote.sourceVisible ? tr("Masquer le source") : tr("Afficher le source");
}

export class DiagrammeWidget extends WidgetType {
  constructor(
    readonly code: string,
    readonly sourceVisible: boolean,
    readonly enregistrer: Exporter,
    readonly signaler: (erreur: unknown) => void,
  ) {
    super();
  }

  override eq(autre: DiagrammeWidget) {
    return autre.code === this.code && autre.sourceVisible === this.sourceVisible;
  }

  toDOM(vue: EditorView) {
    const hote = document.createElement("div") as unknown as Hote;
    hote.className = "cm-mermaid";
    hote.setAttribute("contenteditable", "false");
    hote.code = this.code;
    hote.sourceVisible = this.sourceVisible;
    hote.svg = null;

    const outils = document.createElement("div");
    outils.className = "cm-mermaid-outils";
    const bouton = (texte: string, classe: string, action: () => void) => {
      const b = document.createElement("button");
      b.type = "button";
      b.className = classe;
      b.textContent = texte;
      b.addEventListener("mousedown", (e) => e.preventDefault());
      b.addEventListener("click", action);
      outils.append(b);
      return b;
    };
    bouton("", "cm-mermaid-bascule", () => basculerSource(hote, vue));
    const exporterEn = (format: "svg" | "png") => () =>
      void exporter(hote, format, this.enregistrer).catch(this.signaler);
    bouton("SVG", "cm-mermaid-export", exporterEn("svg")).title = tr("Exporter le diagramme en SVG");
    bouton("PNG", "cm-mermaid-export", exporterEn("png")).title = tr("Exporter le diagramme en PNG");

    const dessin = document.createElement("div");
    dessin.className = "cm-mermaid-dessin";
    dessin.addEventListener("dblclick", () => {
      if (!hote.sourceVisible) basculerSource(hote, vue);
    });
    const erreur = document.createElement("pre");
    erreur.className = "cm-mermaid-erreur";
    erreur.hidden = true;

    // Le cadre porte la bordure ; l'espacement extérieur est un remplissage de l'hôte, jamais une
    // marge, que l'éditeur ne saurait pas mesurer.
    const cadre = document.createElement("div");
    cadre.className = "cm-mermaid-cadre";
    cadre.append(outils, dessin, erreur);
    hote.append(cadre);
    libelleBascule(hote);
    void afficher(hote, vue);
    return hote;
  }

  override updateDOM(dom: HTMLElement, vue: EditorView) {
    if (!dom.classList.contains("cm-mermaid")) return false;
    const hote = dom as Hote;
    hote.sourceVisible = this.sourceVisible;
    libelleBascule(hote);
    if (hote.code !== this.code) {
      hote.code = this.code;
      // Pendant la frappe, on attend une courte pause avant de redessiner.
      clearTimeout(hote.minuterie);
      hote.minuterie = setTimeout(() => void afficher(hote, vue), DELAI_RENDU);
    }
    return true;
  }

  override destroy(dom: HTMLElement) {
    clearTimeout((dom as Hote).minuterie);
  }

  override get estimatedHeight() {
    return 240;
  }

  override ignoreEvent() {
    return true;
  }
}

/** Redessine les diagrammes affichés quand macOS change de thème. */
export function suivreTheme(vue: EditorView): () => void {
  if (typeof matchMedia !== "function") return () => {};
  const media = matchMedia("(prefers-color-scheme: dark)");
  const redessiner = () => {
    for (const hote of vue.dom.querySelectorAll<HTMLElement>(".cm-mermaid")) void afficher(hote as Hote, vue);
  };
  media.addEventListener("change", redessiner);
  return () => media.removeEventListener("change", redessiner);
}

export const stylesMermaid = EditorView.baseTheme({
  ".cm-mermaid": { padding: "6px 0", cursor: "default" },
  ".cm-mermaid-cadre": {
    position: "relative",
    padding: "14px",
    border: "1px solid var(--bord)",
    borderRadius: "8px",
  },
  ".cm-mermaid-dessin[hidden]": { display: "none" },
  // Sans diagramme au-dessus, le message laisse la place aux boutons.
  ".cm-mermaid-dessin[hidden] + .cm-mermaid-erreur": { marginTop: "22px" },
  ".cm-mermaid-dessin": { display: "flex", justifyContent: "center", overflowX: "auto", minHeight: "40px" },
  ".cm-mermaid-dessin svg": { maxWidth: "100%", height: "auto" },
  ".cm-mermaid-perime": { opacity: "0.35" },
  ".cm-mermaid-erreur": {
    margin: "10px 0 0",
    padding: "8px 12px",
    borderRadius: "6px",
    border: "1px solid var(--erreur-bord)",
    backgroundColor: "var(--erreur-fond)",
    color: "var(--erreur-texte)",
    fontFamily: "var(--police-code)",
    fontSize: "12px",
    lineHeight: "1.5",
    whiteSpace: "pre-wrap",
    userSelect: "text",
    "-webkit-user-select": "text",
  },
  ".cm-mermaid-outils": {
    position: "absolute",
    top: "6px",
    right: "6px",
    display: "flex",
    gap: "4px",
    opacity: "0",
    transition: "opacity 0.1s",
    zIndex: "1",
  },
  ".cm-mermaid-cadre:hover .cm-mermaid-outils, .cm-mermaid-outils:focus-within": { opacity: "1" },
  ".cm-mermaid-outils button": {
    padding: "2px 8px",
    fontSize: "11px",
    fontFamily: "-apple-system, BlinkMacSystemFont, sans-serif",
    cursor: "pointer",
    backgroundColor: "var(--fond-flottant)",
  },
});
