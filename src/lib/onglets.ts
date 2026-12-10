/** Quels onglets fermer depuis le menu d'un onglet. */
export type Portee = "celui-ci" | "autres" | "a-droite" | "tous";

/** Identifiants des onglets à fermer, dans l'ordre de la barre. `ids` : tous les onglets, de gauche à droite. */
export function ongletsAFermer(ids: number[], id: number, portee: Portee): number[] {
  const place = ids.indexOf(id);
  if (place < 0) return portee === "tous" ? [...ids] : [];
  switch (portee) {
    case "celui-ci":
      return [id];
    case "autres":
      return ids.filter((autre) => autre !== id);
    case "a-droite":
      return ids.slice(place + 1);
    case "tous":
      return [...ids];
  }
}

/** Largeur d'origine de la barre latérale, et ses limites. */
export const LARGEUR_BARRE = 256;
const LARGEUR_MIN = 180;
const LARGEUR_MAX = 600;

/** Largeur permise la plus proche : entre les limites, et jamais plus de la moitié de la fenêtre. */
export function borneLargeur(largeur: number, fenetre = Infinity): number {
  if (!Number.isFinite(largeur)) return LARGEUR_BARRE;
  const max = Math.max(LARGEUR_MIN, Math.min(LARGEUR_MAX, Math.floor(fenetre / 2)));
  return Math.round(Math.min(max, Math.max(LARGEUR_MIN, largeur)));
}
