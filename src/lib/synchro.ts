import { s } from "./plateforme";
import type { EtatSynchro, Trouvaille } from "./api";
import { tr } from "./langue";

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
  if (!suivi) return { voyant: "inconnu", libelle: tr("Synchronisation"), detail: tr("État pas encore connu.") };
  const { etat, enCours, erreur, secrets } = suivi;
  if (enCours) return { voyant: "en-cours", libelle: tr("Synchronisation en cours"), detail: "" };
  if (etat?.chiffrement === "verrouille") {
    return {
      voyant: "verrouille",
      libelle: tr("Espace verrouillé"),
      detail: tr("Cet espace est chiffré et sa clé manque sur ce Mac. Cliquez pour l'importer."),
    };
  }
  if (etat?.conflit) {
    return {
      voyant: "conflit",
      libelle: tr("Conflit à résoudre"),
      detail: tr("Une note a changé ici et dans le dépôt distant. Cliquez pour choisir la version à garder."),
    };
  }
  if (secrets.length > 0) {
    return {
      voyant: "secrets",
      libelle: tr("Envoi bloqué : secret détecté"),
      detail: tr("{0}. Cliquez pour voir les notes concernées.", compter(secrets.length, tr("secret détecté"), tr("secrets détectés"))),
    };
  }
  if (erreur) return { voyant: "erreur", libelle: tr("Erreur de synchronisation"), detail: erreur };
  if (!etat) return { voyant: "inconnu", libelle: tr("Synchronisation"), detail: tr("État pas encore connu.") };
  if (!etat.depot) {
    return { voyant: "inconnu", libelle: tr("Non synchronisé"), detail: tr("Cliquez pour synchroniser cet espace.") };
  }
  if (etat.modifications > 0 || etat.a_envoyer > 0) {
    const parties = [];
    if (etat.modifications > 0) parties.push(compter(etat.modifications, tr("fichier modifié"), tr("fichiers modifiés")));
    if (etat.a_envoyer > 0) parties.push(compter(etat.a_envoyer, tr("commit à envoyer"), tr("commits à envoyer")));
    return { voyant: "modifications", libelle: tr("Modifications locales"), detail: `${parties.join(", ")}.` };
  }
  if (!etat.distant) {
    return {
      voyant: "local",
      libelle: tr("Enregistré sur ce Mac"),
      detail: tr("Aucun dépôt distant : les versions sont conservées sur ce Mac uniquement."),
    };
  }
  const detail = etat.chiffrement === "actif" ? tr("{0}\nContenu chiffré sur le dépôt distant.", etat.distant) : etat.distant;
  return { voyant: "a-jour", libelle: tr("À jour"), detail };
}

/** Vrai s'il reste quelque chose à enregistrer ou à envoyer, hors conflit en attente. */
export function aEnvoyer(etat: EtatSynchro): boolean {
  return !etat.conflit && etat.chiffrement !== "verrouille" && (!etat.depot || etat.modifications > 0 || etat.a_envoyer > 0);
}
