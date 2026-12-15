// Mise en forme d'une cellule de tableau : code, gras, italique, barré. Le texte est découpé en
// morceaux sans rien perdre : mis bout à bout, ils redonnent exactement le source.

export type GenreMorceau = "texte" | "marque" | "code" | "gras" | "italique" | "barre";

export interface Morceau {
  genre: GenreMorceau;
  texte: string;
}

/**
 * Dans l'ordre de priorité : le code (rien n'y est interprété), le gras, le barré, l'italique.
 * Un tiret bas ne vaut italique qu'en bord de mot, pour laisser `nom_de_colonne` tranquille.
 */
const MOTIF =
  /(`+)(?!`)(.+?)(?<!`)\1(?!`)|(\*\*|__)(?=\S)(.+?)(?<=\S)\3|(~~)(?=\S)(.+?)(?<=\S)~~|(?<![\w*])(\*)(?=[^\s*])(.+?)(?<=[^\s*])\*(?![\w*])|(?<![\w_])(_)(?=[^\s_])(.+?)(?<=[^\s_])_(?![\w_])/gu;

/** Au-delà, une cellule reste en texte simple : chercher ses marques prendrait trop de temps. */
const LONGUEUR_MAX = 5000;

/** Découpe `texte` en morceaux de texte simple, de marques (les signes Markdown) et de contenu mis en forme. */
export function morceaux(texte: string): Morceau[] {
  if (texte.length > LONGUEUR_MAX) return [{ genre: "texte", texte }];
  const resultat: Morceau[] = [];
  let position = 0;
  for (const trouve of texte.matchAll(MOTIF)) {
    const debut = trouve.index;
    if (debut > position) resultat.push({ genre: "texte", texte: texte.slice(position, debut) });
    const [marque, contenu, genre]: [string, string, GenreMorceau] =
      trouve[1] !== undefined
        ? [trouve[1], trouve[2], "code"]
        : trouve[3] !== undefined
          ? [trouve[3], trouve[4], "gras"]
          : trouve[5] !== undefined
            ? [trouve[5], trouve[6], "barre"]
            : [trouve[7] ?? trouve[9], trouve[8] ?? trouve[10], "italique"];
    resultat.push({ genre: "marque", texte: marque }, { genre, texte: contenu }, { genre: "marque", texte: marque });
    position = debut + trouve[0].length;
  }
  if (position < texte.length) resultat.push({ genre: "texte", texte: texte.slice(position) });
  return resultat;
}

/** Vrai si le texte contient un signe qui pourrait ouvrir une mise en forme : évite un découpage inutile. */
export const peutEtreMisEnForme = (texte: string) => /[`*_~]/.test(texte);
