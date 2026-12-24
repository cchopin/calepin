// Export d'une note en page HTML autonome : styles, images et diagrammes sont inclus dans le
// fichier, qui s'ouvre sans Carnet et sans réseau. Le même rendu sert à l'export PDF.

import { sansFermeture } from "./titres";
import { Marked, type Tokens } from "marked";
import { tr } from "./langue";
import { analyser, texteDuResume } from "./editeur/repliable";

export interface Ressources {
  /** Image locale sous forme d'adresse `data:`, ou `null` pour la laisser telle quelle. */
  image(src: string): Promise<string | null>;
  /** Diagramme Mermaid rendu en SVG, ou un message d'erreur. */
  diagramme(code: string): Promise<{ svg: string } | { erreur: string }>;
}

const echapper = (texte: string) =>
  texte.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

/** Retire l'en-tête YAML d'une note. */
export function sansEntete(markdown: string): string {
  const trouve = /^---[ \t]*\r?\n[\s\S]*?\r?\n(?:---|\.\.\.)[ \t]*(?:\r?\n|$)/.exec(markdown);
  return trouve ? markdown.slice(trouve[0].length) : markdown;
}

/** Titre du document : le premier titre de niveau 1, sinon le nom de la note. */
export function titreDocument(markdown: string, nom: string): string {
  const trouve = /^#[ \t]+(.+)$/m.exec(sansEntete(markdown).replace(/^(```|~~~)[\s\S]*?^\1[ \t]*$/gm, ""));
  return trouve ? sansFermeture(trouve[1], true).replace(/[*_`]/g, "").trim() : nom;
}

/**
 * Adresse d'un lien du document exporté : seuls le web, le mail et les adresses relatives passent.
 * Un lien `javascript:` ou `data:` écrit dans une note ne doit pas s'exécuter dans le navigateur
 * de la personne qui ouvre le fichier.
 */
export function adresseSure(adresse: string): string {
  // Les navigateurs ignorent les espaces et caractères de contrôle glissés dans le schéma.
  const nette = adresse.replace(/[\u0000-\u0020\u007f-\u009f]/g, "");
  const schema = /^([a-z][a-z0-9+.-]*):/i.exec(nette);
  return !schema || /^(https?|mailto)$/i.test(schema[1]) ? adresse : "#";
}

interface Diagramme extends Tokens.Code {
  rendu?: { svg: string } | { erreur: string };
}

/**
 * Balises d'un bloc repliable (`<details>`, `<summary>`, `</details>`, chacune sur sa ligne ou les
 * deux premières ensemble), réécrites sans attribut autre que `open` et le résumé en texte.
 * `null` si le bloc de HTML contient autre chose.
 */
export function repliableHtml(source: string): string | null {
  const sorties: string[] = [];
  for (const ligne of source.trim().split("\n")) {
    const texte = ligne.trim();
    const ouverture = /^<details(\s[^>]*)?>(.*)$/i.exec(texte);
    const reste = ouverture ? ouverture[2].trim() : texte;
    if (ouverture) sorties.push(/(^|\s)open(\s|=|$)/i.test(ouverture[1] ?? "") ? "<details open>" : "<details>");
    if (reste === "") {
      if (!ouverture) return null;
      continue;
    }
    const resume = /^<summary>(.*)<\/summary>$/i.exec(reste);
    if (resume) sorties.push(`<summary>${echapper(texteDuResume(resume[1]))}</summary>`);
    else if (!ouverture && /^<\/details>$/i.test(reste)) sorties.push("</details>");
    else return null;
  }
  return sorties.length > 0 ? `${sorties.join("\n")}\n` : null;
}

/**
 * Ligne de balises qui n'ouvre plus de bloc de HTML : seule la balise du début de ligne en ouvre
 * un, et les autres sont de toute façon écrites comme du texte par `corpsHtml`.
 */
const sansBlocHtml = (ligne: string) => ligne.replace(/^\s*/, (marge) => `${marge}\\`);

/**
 * Note prête pour l'export de ses blocs repliables, pour qu'il montre ce que montre l'éditeur :
 * des lignes vides séparent les balises d'un bloc de son contenu, qui reste ainsi du Markdown, et
 * une balise sans bloc (ouverture jamais fermée, fermeture seule) devient du texte.
 */
export function preparerRepliables(markdown: string): string {
  if (!/details/i.test(markdown)) return markdown;
  const lignes = markdown.split("\n");
  const { blocs, orphelines } = analyser(lignes);
  const seules = new Set(orphelines);
  const videAvant = new Set(blocs.map((bloc) => bloc.fin));
  const videApres = new Set(blocs.flatMap((bloc) => [bloc.entete, bloc.fin]));
  const sortie: string[] = [];
  lignes.forEach((ligne, i) => {
    if (videAvant.has(i) && sortie.length > 0 && sortie[sortie.length - 1].trim() !== "") sortie.push("");
    sortie.push(seules.has(i) ? sansBlocHtml(ligne) : ligne);
    if (videApres.has(i) && i + 1 < lignes.length && lignes[i + 1].trim() !== "") sortie.push("");
  });
  return sortie.join("\n");
}

/**
 * Corps HTML d'une note. Le HTML écrit dans la note est affiché comme du texte, jamais interprété,
 * sauf les balises des blocs repliables, réécrites par `repliableHtml`. Les liens ne mènent qu'au
 * web, au mail ou à une adresse relative.
 */
export async function corpsHtml(markdown: string, ressources: Ressources): Promise<string> {
  const moteur = new Marked({ gfm: true, async: true });
  moteur.use({
    async walkTokens(jeton) {
      if (jeton.type === "image") {
        const image = jeton as Tokens.Image;
        image.href = (await ressources.image(image.href).catch(() => null)) ?? image.href;
      } else if (jeton.type === "link") {
        const lien = jeton as Tokens.Link;
        lien.href = adresseSure(lien.href);
      } else if (jeton.type === "code" && (jeton as Tokens.Code).lang?.trim().toLowerCase() === "mermaid") {
        const bloc = jeton as Diagramme;
        bloc.rendu = await ressources.diagramme(bloc.text).catch((e) => ({ erreur: String(e) }));
      }
    },
    extensions: [
      {
        name: "lienInterne",
        level: "inline",
        start: (source: string) => source.indexOf("[["),
        tokenizer(source: string) {
          const trouve = /^\[\[([^\[\]|\n]+)(?:\|([^\[\]\n]*))?\]\]/.exec(source);
          if (!trouve) return undefined;
          const libelle = (trouve[2] ?? "").trim() || trouve[1].split("#")[0].trim();
          return { type: "lienInterne", raw: trouve[0], libelle };
        },
        renderer: (jeton) => `<span class="lien-interne">${echapper((jeton as unknown as { libelle: string }).libelle)}</span>`,
      },
    ],
    renderer: {
      html: (jeton: Tokens.HTML | Tokens.Tag) => (jeton.type === "html" && jeton.block ? repliableHtml(jeton.text) : null) ?? echapper(jeton.text),
      code(jeton: Tokens.Code) {
        const rendu = (jeton as Diagramme).rendu;
        if (!rendu) return false;
        if ("svg" in rendu) return `<figure class="diagramme">${rendu.svg}</figure>\n`;
        return `<pre class="diagramme-erreur"><code>${echapper(`Diagramme illisible : ${rendu.erreur}\n\n${jeton.text}`)}</code></pre>\n`;
      },
    },
  });
  return await moteur.parse(preparerRepliables(sansEntete(markdown)));
}

/** Styles du document exporté. Tout est sous `.carnet-export`, pour servir aussi à l'impression. */
export const STYLES = `
.carnet-export { color-scheme: light; -webkit-print-color-adjust: exact; print-color-adjust: exact; color: #1f2328; background: #fff; font: 15px/1.6 -apple-system, BlinkMacSystemFont, "Helvetica Neue", Helvetica, Arial, sans-serif; overflow-wrap: break-word; }
.carnet-export h1, .carnet-export h2, .carnet-export h3, .carnet-export h4 { line-height: 1.25; margin: 1.6em 0 0.5em; break-after: avoid; }
.carnet-export h1 { font-size: 1.9em; margin-top: 0; }
.carnet-export h2 { font-size: 1.4em; padding-bottom: 0.25em; border-bottom: 1px solid #d8dee4; }
.carnet-export h3 { font-size: 1.15em; }
.carnet-export p, .carnet-export ul, .carnet-export ol, .carnet-export blockquote, .carnet-export table, .carnet-export pre, .carnet-export figure { margin: 0 0 1em; }
.carnet-export a { color: #0b5cad; }
.carnet-export ul, .carnet-export ol { padding-left: 1.6em; }
.carnet-export li > ul, .carnet-export li > ol { margin-bottom: 0; }
.carnet-export li:has(> input[type="checkbox"]) { list-style: none; margin-left: -1.4em; }
.carnet-export li > input[type="checkbox"] { margin: 0 0.45em 0 0; }
.carnet-export blockquote { padding: 0 1em; color: #59636e; border-left: 3px solid #d0d7de; }
.carnet-export code { font: 0.88em ui-monospace, "SF Mono", Menlo, Consolas, monospace; background: #f1f3f5; padding: 0.15em 0.35em; border-radius: 4px; }
.carnet-export pre { padding: 12px 14px; background: #f6f8fa; border: 1px solid #e3e6ea; border-radius: 6px; white-space: pre-wrap; break-inside: avoid; }
.carnet-export pre code { background: none; padding: 0; font-size: 0.85em; }
.carnet-export table { border-collapse: collapse; break-inside: avoid; }
.carnet-export th, .carnet-export td { padding: 6px 12px; border: 1px solid #d0d7de; text-align: left; vertical-align: top; }
.carnet-export th { background: #f6f8fa; font-weight: 600; }
.carnet-export img, .carnet-export svg { max-width: 100%; height: auto; }
.carnet-export figure.diagramme { text-align: center; break-inside: avoid; }
.carnet-export hr { border: 0; border-top: 1px solid #d8dee4; margin: 2em 0; }
.carnet-export .lien-interne { color: #0b5cad; }
.carnet-export details { margin: 0 0 1em; padding: 0 14px; border: 1px solid #d8dee4; border-radius: 8px; break-inside: avoid; }
.carnet-export summary { margin: 0 -14px; padding: 6px 14px; font-weight: 600; cursor: pointer; }
.carnet-export details[open] > summary { margin-bottom: 0.8em; background: #f6f8fa; border-bottom: 1px solid #d8dee4; border-radius: 8px 8px 0 0; }
.carnet-export .diagramme-erreur { color: #9a2c1f; }
`;

/** Page HTML complète et autonome. */
export function pageHtml(titre: string, corps: string): string {
  return `<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data: https: http:; style-src 'unsafe-inline'; font-src data:; form-action 'none'; base-uri 'none'">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="generator" content="Carnet">
<title>${echapper(titre)}</title>
<style>
html { background: #fff; }
body { margin: 0 auto; padding: 40px 28px 64px; max-width: 820px; }
@media print { body { padding: 0; max-width: none; } }
${STYLES}</style>
</head>
<body class="carnet-export">
${corps}</body>
</html>
`;
}

/** Type MIME d'une image d'après son extension, ou `null` si ce n'en est pas une. */
export function typeImage(chemin: string): string | null {
  const extension = /\.([a-z0-9]+)$/i.exec(chemin)?.[1].toLowerCase() ?? "";
  const types: Record<string, string> = {
    png: "image/png",
    jpg: "image/jpeg",
    jpeg: "image/jpeg",
    gif: "image/gif",
    webp: "image/webp",
    svg: "image/svg+xml",
    avif: "image/avif",
    bmp: "image/bmp",
    heic: "image/heic",
  };
  return types[extension] ?? null;
}

export function enBase64(octets: Uint8Array): string {
  let binaire = "";
  for (let i = 0; i < octets.length; i += 0x8000) binaire += String.fromCharCode(...octets.subarray(i, i + 0x8000));
  return btoa(binaire);
}

const LIEN_INTERNE = /\[\[([^\[\]\n]+?)\]\]/g;
const IMAGE = /!\[([^\]\n]*)\]\((<[^>\n]+>|[^()\s]+)((?:\s+"[^"\n]*")?)\)/g;

/** Texte lisible d'un lien `[[cible#ancre|libellé]]` hors de Carnet. */
function texteDuLien(interieur: string): string {
  const barre = interieur.indexOf("|");
  if (barre >= 0 && interieur.slice(barre + 1).trim() !== "") return interieur.slice(barre + 1).trim();
  const cible = (barre >= 0 ? interieur.slice(0, barre) : interieur).split("#")[0].trim();
  const sansEspace = cible.includes(":") ? cible.slice(cible.indexOf(":") + 1) : cible;
  return sansEspace.split("/").pop()!.trim() || interieur.trim();
}

/**
 * Markdown lisible hors de Carnet, en un seul fichier : les liens `[[...]]` deviennent leur
 * texte, les images locales sont incluses dans le fichier. Le code n'est pas touché.
 */
export function markdownAutonome(markdown: string, ressources: Pick<Ressources, "image">): Promise<string> {
  return horsDeCarnet(markdown, async (image) => {
    const donnees = await ressources.image(image.src).catch(() => null);
    return donnees ? `![${image.texte}](${donnees}${image.titre})` : null;
  });
}

const DISTANTE = /^(https?:)?\/\//i;

export interface NotePartagee {
  texte: string;
  /** Images de l'espace à joindre : l'image numéro N est citée par l'adresse `carnet-image://N/`. */
  images: string[];
  /** Images qui ne peuvent pas suivre la note. */
  imagesOmises: number;
}

/**
 * Markdown à publier sur une page web : les liens `[[...]]` deviennent leur texte. Une image de
 * l'espace est jointe si `jointe` donne son chemin dans l'espace ; sinon une mention la remplace.
 */
export async function markdownPartage(
  markdown: string,
  jointe: (src: string) => Promise<string | null> = async () => null,
): Promise<NotePartagee> {
  let imagesOmises = 0;
  const images: string[] = [];
  const texte = await horsDeCarnet(markdown, async (image) => {
    if (DISTANTE.test(image.src)) return null;
    const chemin = await jointe(image.src).catch(() => null);
    if (chemin !== null) {
      let n = images.indexOf(chemin);
      if (n < 0) n = images.push(chemin) - 1;
      return `![${image.texte}](carnet-image://${n}/${image.titre})`;
    }
    imagesOmises++;
    const nom = image.texte.trim() || decodeURIComponentSur(image.src).split("/").pop() || "image";
    return `*(${tr("image non partagée : {0}", nom.replace(/[*_`\[\]]/g, ""))})*`;
  });
  return { texte, images, imagesOmises };
}

function decodeURIComponentSur(texte: string): string {
  try {
    return decodeURIComponent(texte);
  } catch {
    return texte;
  }
}

interface ImageTrouvee {
  texte: string;
  src: string;
  /** Titre entre guillemets, avec l'espace qui le précède, ou une chaîne vide. */
  titre: string;
}

/** Remplace les liens internes par leur texte et chaque image par ce que renvoie `surImage` (`null` : inchangée). */
async function horsDeCarnet(markdown: string, surImage: (image: ImageTrouvee) => Promise<string | null>): Promise<string> {
  const lignes = markdown.split("\n");
  let cloture: string | null = null;
  for (let i = 0; i < lignes.length; i++) {
    const barriere = /^\s{0,3}(`{3,}|~{3,})/.exec(lignes[i]);
    if (cloture) {
      if (barriere && barriere[1][0] === cloture[0] && barriere[1].length >= cloture.length) cloture = null;
      continue;
    }
    if (barriere) {
      cloture = barriere[1];
      continue;
    }
    // Les passages entre accents graves sont du code : ils restent tels quels.
    const morceaux = lignes[i].split(/(`+[^`]*`+)/);
    for (let j = 0; j < morceaux.length; j += 2) {
      let morceau = morceaux[j].replace(LIEN_INTERNE, (_, interieur: string) => texteDuLien(interieur));
      for (const trouve of [...morceau.matchAll(IMAGE)]) {
        const src = trouve[2].replace(/^<|>$/g, "");
        const remplacement = await surImage({ texte: trouve[1], src, titre: trouve[3] });
        // Fonction de remplacement : un `$` du texte n'est pas pris pour un motif.
        if (remplacement !== null) morceau = morceau.replace(trouve[0], () => remplacement);
      }
      morceaux[j] = morceau;
    }
    lignes[i] = morceaux.join("");
  }
  return lignes.join("\n");
}
