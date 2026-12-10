import { s } from "./plateforme";
import type { EtatSynchro, Trouvaille } from "./api";

/** Ce que Carnet sait de la synchronisation d'un espace. */
export interface Suivi {
  etat: EtatSynchro | null;
  enCours: boolean;
  erreur: string | null;
  secrets: Trouvaille[];
}

export type Voyant =
  | "a-jour"
  | "modifications"
  | "en-cours"
  | "erreur"
  | "conflit"
  | "secrets"
  | "verrouille"
  | "local"
  | "inconnu";

export interface Indicateur {
  voyant: Voyant;
  libelle: string;
  detail: string;
}

export const suiviVide = (): Suivi => ({ etat: null, enCours: false, erreur: null, secrets: [] });

const compter = (n: number, singulier: string, pluriel: string) => `${n} ${n > 1 ? pluriel : singulier}`;

/** État à afficher dans la barre de titre, du plus urgent au plus banal. */
export function indicateur(suivi: Suivi | undefined): Indicateur {
  if (!suivi) return { voyant: "inconnu", libelle: "Synchronisation", detail: "État pas encore connu." };
  const { etat, enCours, erreur, secrets } = suivi;
  if (enCours) return { voyant: "en-cours", libelle: "Synchronisation en cours", detail: "" };
  if (etat?.chiffrement === "verrouille") {
    return {
      voyant: "verrouille",
      libelle: "Espace verrouillé",
      detail: s("Cet espace est chiffré et sa clé manque sur ce Mac. Cliquez pour l'importer."),
    };
  }
  if (etat?.conflit) {
    return {
      voyant: "conflit",
      libelle: "Conflit à résoudre",
      detail: "Une note a changé ici et dans le dépôt distant. Cliquez pour choisir la version à garder.",
    };
  }
  if (secrets.length > 0) {
    return {
      voyant: "secrets",
      libelle: "Envoi bloqué : secret détecté",
      detail: `${compter(secrets.length, "secret détecté", "secrets détectés")}. Cliquez pour voir les notes concernées.`,
    };
  }
  if (erreur) return { voyant: "erreur", libelle: "Erreur de synchronisation", detail: erreur };
  if (!etat) return { voyant: "inconnu", libelle: "Synchronisation", detail: "État pas encore connu." };
  if (!etat.depot) {
    return { voyant: "inconnu", libelle: "Non synchronisé", detail: "Cliquez pour synchroniser cet espace." };
  }
  if (etat.modifications > 0 || etat.a_envoyer > 0) {
    const parties = [];
    if (etat.modifications > 0) parties.push(compter(etat.modifications, "fichier modifié", "fichiers modifiés"));
    if (etat.a_envoyer > 0) parties.push(compter(etat.a_envoyer, "commit à envoyer", "commits à envoyer"));
    return { voyant: "modifications", libelle: "Modifications locales", detail: `${parties.join(", ")}.` };
  }
  if (!etat.distant) {
    return {
      voyant: "local",
      libelle: s("Enregistré sur ce Mac"),
      detail: s("Aucun dépôt distant : les versions sont conservées sur ce Mac uniquement."),
    };
  }
  const detail = etat.chiffrement === "actif" ? `${etat.distant}\nContenu chiffré sur le dépôt distant.` : etat.distant;
  return { voyant: "a-jour", libelle: "À jour", detail };
}

/** Vrai s'il reste quelque chose à enregistrer ou à envoyer, hors conflit en attente. */
export function aEnvoyer(etat: EtatSynchro): boolean {
  return !etat.conflit && etat.chiffrement !== "verrouille" && (!etat.depot || etat.modifications > 0 || etat.a_envoyer > 0);
}
