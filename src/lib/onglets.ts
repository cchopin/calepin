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
