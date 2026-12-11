// Mise en forme d'une ligne de note montrée hors de l'éditeur (actions ouvertes, rétroliens) :
// gras, italique, barré, code et liens, sans les signes Markdown.

import { Marked, type Token } from "marked";
import { liensDeLigne } from "./editeur/liens-internes";

export type LienEnLigne =
  /** Cible d'un lien Markdown, telle qu'écrite : adresse web, note ou pièce jointe. */
  | { genre: "adresse"; cible: string }
  /** Cible d'un lien `[[note]]`. */
  | { genre: "interne"; cible: string };

export interface Morceau {
  texte: string;
  gras: boolean;
  italique: boolean;
  barre: boolean;
  code: boolean;
  lien: LienEnLigne | null;
}

type Style = Omit<Morceau, "texte">;

const NU: Style = { gras: false, italique: false, barre: false, code: false, lien: null };
const lecteur = new Marked({ gfm: true });

function memeStyle(a: Style, b: Style): boolean {
  return (
    a.gras === b.gras &&
    a.italique === b.italique &&
    a.barre === b.barre &&
    a.code === b.code &&
    a.lien?.genre === b.lien?.genre &&
    a.lien?.cible === b.lien?.cible
  );
}

function ajouter(morceaux: Morceau[], texte: string, style: Style) {
  if (texte === "") return;
  const dernier = morceaux[morceaux.length - 1];
  if (dernier && memeStyle(dernier, style)) dernier.texte += texte;
  else morceaux.push({ ...style, texte });
}

/** Texte ordinaire : les liens `[[note]]` y sont repérés, sauf à l'intérieur d'un autre lien. */
function ajouterTexte(morceaux: Morceau[], texte: string, style: Style) {
  if (style.lien) {
    ajouter(morceaux, texte, style);
    return;
  }
  let position = 0;
  for (const lien of liensDeLigne(texte)) {
    ajouter(morceaux, texte.slice(position, lien.debut), style);
    ajouter(morceaux, texte.slice(lien.debutTexte, lien.finTexte), { ...style, lien: { genre: "interne", cible: lien.cible } });
    position = lien.fin;
  }
  ajouter(morceaux, texte.slice(position), style);
}

function parcourir(morceaux: Morceau[], jetons: Token[], style: Style) {
  for (const jeton of jetons) {
    switch (jeton.type) {
      case "strong":
        parcourir(morceaux, jeton.tokens ?? [], { ...style, gras: true });
        break;
      case "em":
        parcourir(morceaux, jeton.tokens ?? [], { ...style, italique: true });
        break;
      case "del":
        parcourir(morceaux, jeton.tokens ?? [], { ...style, barre: true });
        break;
      case "codespan":
        ajouter(morceaux, jeton.text, { ...style, code: true });
        break;
      case "link":
        parcourir(morceaux, jeton.tokens ?? [], { ...style, lien: style.lien ?? { genre: "adresse", cible: jeton.href } });
        break;
      case "image":
        // Une image ne se montre pas dans une ligne : son texte de remplacement en tient lieu.
        ajouter(morceaux, jeton.text || jeton.href, style);
        break;
      case "br":
        ajouter(morceaux, " ", style);
        break;
      case "text":
        if ("tokens" in jeton && jeton.tokens?.length) parcourir(morceaux, jeton.tokens, style);
        else ajouterTexte(morceaux, jeton.text, style);
        break;
      case "escape":
        ajouter(morceaux, jeton.text, style);
        break;
      default:
        // Balise HTML ou autre : montrée telle qu'écrite.
        ajouter(morceaux, jeton.raw, style);
    }
  }
}

/** Découpe une ligne de Markdown en morceaux de texte, chacun avec sa mise en forme. */
export function morceauxEnLigne(texte: string): Morceau[] {
  const morceaux: Morceau[] = [];
  try {
    parcourir(morceaux, lecteur.Lexer.lexInline(texte), NU);
  } catch {
    return [{ ...NU, texte }];
  }
  return morceaux;
}

/** Texte seul, sans mise en forme : pour une infobulle ou un lecteur d'écran. */
export const texteNu = (texte: string) =>
  morceauxEnLigne(texte)
    .map((m) => m.texte)
    .join("");
