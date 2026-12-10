// Chemins relatifs à la racine d'un espace, séparés par « / ». La racine est « ».

export function nomDeBase(chemin: string): string {
  return chemin.slice(chemin.lastIndexOf("/") + 1);
}

export function dossierParent(chemin: string): string {
  const i = chemin.lastIndexOf("/");
  return i < 0 ? "" : chemin.slice(0, i);
}

/** Nom affiché : sans l'extension `.md`. */
export function titre(nom: string): string {
  return /\.md$/i.test(nom) ? nom.slice(0, -3) : nom;
}

export function estDansDossier(chemin: string, dossier: string): boolean {
  return dossier === "" ? chemin !== "" : chemin.startsWith(dossier + "/");
}

/**
 * Nouveau chemin d'un élément après le renommage ou le déplacement de `ancien`
 * (lui-même ou l'un de ses dossiers parents) vers `nouveau`. `null` s'il n'est pas concerné.
 */
export function remplacerPrefixe(chemin: string, ancien: string, nouveau: string): string | null {
  if (chemin === ancien) return nouveau;
  if (chemin.startsWith(ancien + "/")) return nouveau + chemin.slice(ancien.length);
  return null;
}

/** Notes partagées qui se trouvaient à ce chemin ou dans ce dossier et n'existent plus. */
export function partagesOrphelins(partages: { chemin: string; existe: boolean }[], supprime: string): string[] {
  return partages
    .filter((p) => !p.existe && (p.chemin === supprime || p.chemin.startsWith(`${supprime}/`)))
    .map((p) => p.chemin);
}

/** Vrai si l'adresse est bien celle d'un gist : seule une telle adresse est ouverte dans le navigateur. */
export function estLienDePartage(url: string): boolean {
  return /^https:\/\/gist\.github\.com\/[A-Za-z0-9_.\/-]+$/.test(url);
}
