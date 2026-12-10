/** Ce que ferait un dépôt sur une ligne de l'arborescence. */
export type Depot = "avant" | "apres" | "dans";

/**
 * Zone visée sur une ligne, selon la hauteur du pointeur (`part`, de 0 en haut à 1 en bas).
 * Une note se partage en deux moitiés. Un dossier garde son milieu pour recevoir l'élément ;
 * ouvert, son bas aussi, puisque ses notes sont affichées juste dessous.
 */
export function zoneDepot(part: number, dossier: boolean, deplie: boolean): Depot {
  if (!dossier) return part < 0.5 ? "avant" : "apres";
  if (part < 0.25) return "avant";
  if (part > 0.75 && !deplie) return "apres";
  return "dans";
}
