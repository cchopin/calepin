import type { Action, ActionsEspace } from "./api";

/** Action ouverte, avec l'espace de sa note. */
export interface ActionSituee extends Action {
  espace: string;
}

export type Echeance = "toutes" | "afaire" | "retard" | "aujourdhui" | "semaine" | "sans";

export interface Filtres {
  espace: string | null;
  personne: string | null;
  echeance: Echeance;
}

export const filtresVides = (): Filtres => ({ espace: null, personne: null, echeance: "toutes" });

/** Date locale au format AAAA-MM-JJ, celui des échéances. */
export function jour(date: Date): string {
  const deux = (n: number) => String(n).padStart(2, "0");
  return `${date.getFullYear()}-${deux(date.getMonth() + 1)}-${deux(date.getDate())}`;
}

function decaler(jourIso: string, jours: number): string {
  const [a, m, j] = jourIso.split("-").map(Number);
  return jour(new Date(a, m - 1, j + jours));
}

/** Échéance au format du pays : JJ/MM/AAAA. */
export function dateLisible(jourIso: string): string {
  const [a, m, j] = jourIso.split("-");
  return `${j}/${m}/${a}`;
}

export function aplatir(parEspace: ActionsEspace[]): ActionSituee[] {
  return parEspace.flatMap(({ espace, actions }) => actions.map((action) => ({ ...action, espace })));
}

export const enRetard = (action: Action, aujourdhui: string) =>
  action.echeance !== null && action.echeance < aujourdhui;

/** Personnes citées, sans doublon de casse, par ordre alphabétique. */
export function personnes(actions: Action[]): string[] {
  const vues = new Map<string, string>();
  for (const action of actions) {
    for (const nom of action.personnes) {
      if (!vues.has(nom.toLowerCase())) vues.set(nom.toLowerCase(), nom);
    }
  }
  return [...vues.values()].sort((a, b) => a.localeCompare(b, "fr"));
}

function dansLaPeriode(action: Action, periode: Echeance, aujourdhui: string): boolean {
  const e = action.echeance;
  switch (periode) {
    case "toutes":
      return true;
    case "sans":
      return e === null;
    case "afaire":
      return e !== null && e <= aujourdhui;
    case "retard":
      return e !== null && e < aujourdhui;
    case "aujourdhui":
      return e === aujourdhui;
    case "semaine":
      return e !== null && e >= aujourdhui && e <= decaler(aujourdhui, 7);
  }
}

/** Actions retenues par les filtres, de l'échéance la plus proche à la plus lointaine, puis sans échéance. */
export function filtrer(actions: ActionSituee[], filtres: Filtres, aujourdhui: string): ActionSituee[] {
  const personne = filtres.personne?.toLowerCase() ?? null;
  return actions
    .filter(
      (a) =>
        (filtres.espace === null || a.espace === filtres.espace) &&
        (personne === null || a.personnes.some((p) => p.toLowerCase() === personne)) &&
        dansLaPeriode(a, filtres.echeance, aujourdhui),
    )
    .sort(
      (a, b) =>
        (a.echeance ?? "9999").localeCompare(b.echeance ?? "9999") ||
        a.espace.localeCompare(b.espace) ||
        a.chemin.localeCompare(b.chemin, "fr") ||
        a.ligne - b.ligne,
    );
}

/** Nombre d'actions à faire aujourd'hui ou en retard. */
export const compterDues = (actions: ActionSituee[], aujourdhui: string, espace: string | null = null) =>
  actions.filter((a) => a.echeance !== null && a.echeance <= aujourdhui && (espace === null || a.espace === espace)).length;
