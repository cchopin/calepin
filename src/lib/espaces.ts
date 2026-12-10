// Habillage des espaces : une couleur stable et une initiale pour les repérer d'un coup d'œil.

const COULEURS = ["#3b82c4", "#2f9e6e", "#d9822b", "#8b5fc7", "#c9507a", "#2a9d9d", "#b8912a"];

/** Couleur attribuée à un espace, toujours la même pour un identifiant donné. */
export function couleurEspace(id: string): string {
  let somme = 0;
  for (const c of id) somme = (somme * 31 + c.codePointAt(0)!) >>> 0;
  return COULEURS[somme % COULEURS.length];
}

/** Icônes proposées pour un espace, à la place de l'initiale. */
export const ICONES_ESPACE = [
  ["maison", "Maison"],
  ["mallette", "Travail"],
  ["personne", "Personne"],
  ["coeur", "Cœur"],
  ["livre", "Livre"],
  ["carnet", "Carnet"],
  ["dossier", "Dossier"],
  ["etoile", "Étoile"],
  ["ampoule", "Idée"],
  ["fiole", "Laboratoire"],
  ["graphique", "Graphique"],
  ["globe", "Globe"],
  ["code", "Code"],
  ["terminal", "Terminal"],
  ["base", "Base de données"],
  ["serveur", "Serveur"],
  ["bouclier", "Sécurité"],
  ["cadenas", "Cadenas"],
] as const;

export type IconeEspace = (typeof ICONES_ESPACE)[number][0];

/** Icône de l'espace si elle est connue ici ; sinon `null`, et l'initiale s'affiche. */
export function iconeEspace(nom: string | null | undefined): IconeEspace | null {
  return ICONES_ESPACE.find(([icone]) => icone === nom)?.[0] ?? null;
}

export function initiale(nom: string): string {
  return ([...nom.trim()][0] ?? "?").toUpperCase();
}

/** Nombre de notes dans une arborescence. */
export function compterNotes(noeuds: { dossier: boolean; enfants: unknown[] }[]): number {
  let total = 0;
  for (const noeud of noeuds) {
    total += noeud.dossier ? compterNotes(noeud.enfants as typeof noeuds) : 1;
  }
  return total;
}

/** Statistiques affichées dans la barre d'état. Le front matter n'est pas compté. */
export function statistiques(texte: string): { mots: number; caracteres: number } {
  const corps = texte.replace(/^---\n[\s\S]*?\n---\n?/, "");
  const mots = corps.match(/[\p{L}\p{N}]+(?:['’-][\p{L}\p{N}]+)*/gu);
  return { mots: mots?.length ?? 0, caracteres: [...corps.replace(/\s/g, "")].length };
}
