/**
 * Largeurs de colonnes choisies à la main. Le Markdown ne sait pas les noter : elles sont gardées
 * sur ce Mac, par note et par tableau (reconnu à ses en-têtes).
 */

export const LARGEUR_MIN = 40;
export const LARGEUR_MAX = 900;
const CLE = "largeurs-tableaux";
/** Au-delà, les notes dont les largeurs ont été réglées il y a le plus longtemps sont oubliées. */
const NOTES_MAX = 300;

/** Largeur de chaque colonne en points ; `null` laisse la colonne à sa largeur naturelle. */
export type Largeurs = (number | null)[];

type Registre = Record<string, Record<string, Largeurs>>;

export const borner = (largeur: number) => Math.round(Math.min(LARGEUR_MAX, Math.max(LARGEUR_MIN, largeur)));

/** Ce qui reconnaît un tableau dans sa note : ses en-têtes, dans l'ordre. */
export const signature = (entetes: string[]) => entetes.map((e) => e.trim()).join("\u0001");

function valides(brut: unknown, colonnes?: number): Largeurs | null {
  if (!Array.isArray(brut) || (colonnes !== undefined && brut.length !== colonnes)) return null;
  const largeurs = brut.map((l) => (typeof l === "number" && Number.isFinite(l) ? borner(l) : null));
  return largeurs.some((l) => l !== null) ? largeurs : null;
}

function charger(stock: Storage): Registre {
  try {
    const brut = JSON.parse(stock.getItem(CLE) ?? "{}");
    return brut && typeof brut === "object" && !Array.isArray(brut) ? (brut as Registre) : {};
  } catch {
    return {};
  }
}

/** Largeurs gardées pour ce tableau de cette note, s'il a toujours autant de colonnes. */
export function lireLargeurs(stock: Storage, note: string, entetes: string[]): Largeurs | null {
  const tableaux = charger(stock)[note];
  if (!tableaux || typeof tableaux !== "object") return null;
  return valides(tableaux[signature(entetes)], entetes.length);
}

/** Garde les largeurs d'un tableau ; sans aucune largeur choisie, le tableau est oublié. */
export function ecrireLargeurs(stock: Storage, note: string, entetes: string[], largeurs: Largeurs) {
  const registre = charger(stock);
  const tableaux = { ...(registre[note] && typeof registre[note] === "object" ? registre[note] : {}) };
  const gardees = valides(largeurs, entetes.length);
  if (gardees) tableaux[signature(entetes)] = gardees;
  else delete tableaux[signature(entetes)];
  // La note réglée en dernier passe en fin de liste : les plus anciennes sont en tête.
  delete registre[note];
  if (Object.keys(tableaux).length > 0) registre[note] = tableaux;
  const notes = Object.keys(registre);
  for (const ancienne of notes.slice(0, Math.max(0, notes.length - NOTES_MAX))) delete registre[ancienne];
  try {
    stock.setItem(CLE, JSON.stringify(registre));
  } catch {
    // Stockage plein ou indisponible : les largeurs valent pour cette séance seulement.
  }
}
