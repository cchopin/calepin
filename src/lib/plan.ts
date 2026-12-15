// Plan d'une note : ses titres, pour s'y rendre d'un geste.

import { sansFermeture } from "./titres";

export interface Titre {
  /** Niveau du titre, de 1 à 6. */
  niveau: number;
  texte: string;
  /** Ligne du titre, numérotée à partir de 1. */
  ligne: number;
}

/** Titres `#` d'une note, hors en-tête YAML et blocs de code. */
export function titresDe(texte: string): Titre[] {
  const lignes = texte.split(/\r?\n/);
  const titres: Titre[] = [];
  let i = 0;
  if (lignes[0]?.trim() === "---") {
    const fin = lignes.findIndex((l, n) => n > 0 && /^(---|\.\.\.)\s*$/.test(l));
    if (fin > 0) i = fin + 1;
  }
  let cloture: string | null = null;
  for (; i < lignes.length; i++) {
    const ligne = lignes[i];
    const barriere = /^ {0,3}(`{3,}|~{3,})/.exec(ligne)?.[1];
    if (cloture !== null) {
      if (barriere && barriere[0] === cloture[0] && barriere.length >= cloture.length && ligne.trim() === barriere) cloture = null;
      continue;
    }
    if (barriere) {
      cloture = barriere;
      continue;
    }
    const trouve = /^ {0,3}(#{1,6})[ \t]+(.*)$/.exec(ligne);
    const titre = trouve ? sansFermeture(trouve[2]) : "";
    if (trouve && titre !== "") titres.push({ niveau: trouve[1].length, texte: titre, ligne: i + 1 });
  }
  return titres;
}
