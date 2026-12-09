// Filtrage de la palette de commandes : sans accents ni casse, mot par mot.

export interface Entree {
  libelle: string;
  /** Précision affichée à côté (dossier, espace, raccourci) ; on peut aussi chercher dedans. */
  detail?: string;
}

export function plier(texte: string): string {
  return texte
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase();
}

function estSousSuite(mot: string, texte: string): boolean {
  let i = 0;
  for (const c of texte) if (c === mot[i]) i++;
  return i === mot.length;
}

/** Note d'un mot face à une entrée : 0 s'il ne s'y trouve pas. */
function noteMot(mot: string, libelle: string, detail: string): number {
  const position = libelle.indexOf(mot);
  if (position === 0) return 100;
  if (position > 0) return /[\s\-_/.:'(]/.test(libelle[position - 1]) ? 80 : 60;
  if (detail.includes(mot)) return 30;
  // Lettres dans l'ordre mais dispersées : « ctsec » trouve « Comité sécurité ».
  if (mot.length >= 2 && estSousSuite(mot, libelle)) return 10;
  return 0;
}

/** Note d'une entrée pour la requête : `null` si un mot manque. Requête vide : tout passe, à égalité. */
export function noter(requete: string, entree: Entree): number | null {
  const mots = plier(requete).split(/\s+/).filter(Boolean);
  const libelle = plier(entree.libelle);
  const detail = plier(entree.detail ?? "");
  let total = 0;
  for (const mot of mots) {
    const note = noteMot(mot, libelle, detail);
    if (note === 0) return null;
    total += note;
  }
  // À note égale, le libellé le plus court est le plus proche de ce qui est tapé.
  return mots.length === 0 ? 0 : total - Math.min(libelle.length, 50) / 100;
}

/** Entrées qui répondent à la requête, les meilleures d'abord ; l'ordre de départ départage. */
export function classer<T extends Entree>(entrees: T[], requete: string, limite: number): T[] {
  const notees: { entree: T; note: number; rang: number }[] = [];
  entrees.forEach((entree, rang) => {
    const note = noter(requete, entree);
    if (note !== null) notees.push({ entree, note, rang });
  });
  notees.sort((a, b) => b.note - a.note || a.rang - b.rang);
  return notees.slice(0, limite).map((n) => n.entree);
}

/** Découpe un extrait de recherche en passages ordinaires et passages trouvés. */
export function decouper(texte: string, marques: [number, number][]): { texte: string; marque: boolean }[] {
  const morceaux: { texte: string; marque: boolean }[] = [];
  let curseur = 0;
  for (const [debut, fin] of marques) {
    if (debut < curseur || fin <= debut) continue;
    if (debut > curseur) morceaux.push({ texte: texte.slice(curseur, debut), marque: false });
    morceaux.push({ texte: texte.slice(debut, fin), marque: true });
    curseur = fin;
  }
  if (curseur < texte.length) morceaux.push({ texte: texte.slice(curseur), marque: false });
  return morceaux;
}
