// Langue de l'interface. Les textes sont écrits en français dans le code : le français sert de
// clé, et chaque autre langue a son dictionnaire. Un texte absent du dictionnaire reste en français.

import { EN } from "./langues/en";
import { ERREURS_EN } from "./langues/erreurs-en";
import { s } from "./plateforme";

export type Langue = "fr" | "en";

let langue: Langue = "fr";

export const langueActuelle = (): Langue => langue;

export function definirLangue(nouvelle: Langue) {
  langue = nouvelle;
  if (typeof document !== "undefined") document.documentElement.lang = nouvelle;
}

/** Langue à retenir pour un réglage (« fr », « en », ou absent : celle du système). */
export function langueVoulue(reglage: string | null | undefined, systeme: string): Langue {
  if (reglage === "fr" || reglage === "en") return reglage;
  return systeme.toLowerCase().startsWith("fr") ? "fr" : "en";
}

/** Remplace `{0}`, `{1}`... par les valeurs données. */
export function remplir(modele: string, valeurs: unknown[]): string {
  if (valeurs.length === 0) return modele;
  return modele.replace(/\{(\d+)\}/g, (tout, n) => (Number(n) < valeurs.length ? String(valeurs[Number(n)]) : tout));
}

/**
 * Texte d'interface dans la langue en cours, avec le vocabulaire du système (Cmd ou Ctrl,
 * Trousseau ou Gestionnaire d'identification). `texte` est le texte français.
 */
export function tr(texte: string, ...valeurs: unknown[]): string {
  const modele = langue === "en" ? (EN[texte] ?? texte) : texte;
  return s(remplir(modele, valeurs));
}

/** Format régional des nombres et des dates. */
export const locale = (): string => (langue === "en" ? "en-GB" : "fr-FR");

const TOUCHES_EN: [RegExp, string][] = [
  [/\bMaj\b/g, "Shift"],
  [/\bEntrée\b/g, "Enter"],
  [/\bGauche\b/g, "Left"],
  [/\bDroite\b/g, "Right"],
  [/\bMoins\b/g, "Minus"],
  [/ à /g, " to "],
];

/** Nom de touches lisible (« Cmd+Maj+F »), dans la langue et avec les touches du système. */
export function touches(texte: string): string {
  const local = langue === "en" ? TOUCHES_EN.reduce((t, [motif, mot]) => t.replace(motif, mot), texte) : texte;
  return s(local);
}

let motifs: [RegExp, string][] | null = null;

/** Expression qui reconnaît un message produit depuis un modèle à trous `{0}`, `{1}`... */
function motif(modele: string): RegExp {
  const morceaux = modele.split(/\{\d+\}/).map((m) => m.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
  return new RegExp(`^${morceaux.join("([\\s\\S]+?)")}$`);
}

/**
 * Message d'erreur venu de Rust, mis dans la langue de l'interface. Les messages sont écrits en
 * français dans le code ; un message inconnu est rendu tel quel.
 */
export function traduireErreur(message: string, profondeur = 0): string {
  if (langue !== "en" || profondeur > 3) return message;
  motifs ??= ERREURS_EN.map(([modele, traduction]) => [motif(modele), traduction]);
  for (const [expression, traduction] of motifs) {
    const trouve = expression.exec(message);
    if (trouve) return s(remplir(traduction, trouve.slice(1).map((partie) => traduireErreur(partie, profondeur + 1))));
  }
  return message;
}
