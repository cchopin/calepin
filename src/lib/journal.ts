// Calendrier du journal : jours qui ont déjà une note et grille d'un mois.

import { jour } from "./actions";

const NOTE = /^Journal\/\d{4}\/(\d{4}-\d{2}-\d{2})\.md$/;

/** Jours (AAAA-MM-JJ) qui ont une note dans le journal, d'après les chemins des notes de l'espace. */
export function joursDuJournal(chemins: string[]): Set<string> {
  const jours = new Set<string>();
  for (const chemin of chemins) {
    const trouve = NOTE.exec(chemin);
    if (trouve) jours.add(trouve[1]);
  }
  return jours;
}

export function dateDe(jourIso: string): Date {
  const [a, m, j] = jourIso.split("-").map(Number);
  return new Date(a, m - 1, j);
}

/** Jour décalé de `jours` jours et de `mois` mois. Un 31 décalé vers un mois plus court devient son dernier jour. */
export function decaler(jourIso: string, jours: number, mois = 0): string {
  const date = dateDe(jourIso);
  if (mois !== 0) {
    const quantieme = date.getDate();
    date.setDate(1);
    date.setMonth(date.getMonth() + mois);
    date.setDate(Math.min(quantieme, new Date(date.getFullYear(), date.getMonth() + 1, 0).getDate()));
  }
  date.setDate(date.getDate() + jours);
  return jour(date);
}

/**
 * Semaines du mois de `jourIso`, du lundi au dimanche. La première et la dernière sont complétées
 * par les jours des mois voisins.
 */
export function grilleDuMois(jourIso: string): string[][] {
  const premier = dateDe(jourIso.slice(0, 8) + "01");
  const mois = premier.getMonth();
  // getDay : dimanche vaut 0 ; la semaine commence le lundi.
  const curseur = new Date(premier.getFullYear(), mois, 1 - ((premier.getDay() + 6) % 7));
  const semaines: string[][] = [];
  do {
    const semaine: string[] = [];
    for (let i = 0; i < 7; i++) {
      semaine.push(jour(curseur));
      curseur.setDate(curseur.getDate() + 1);
    }
    semaines.push(semaine);
  } while (curseur.getMonth() === mois);
  return semaines;
}

export const memeMois = (a: string, b: string) => a.slice(0, 7) === b.slice(0, 7);
