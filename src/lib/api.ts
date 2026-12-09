import { invoke } from "@tauri-apps/api/core";

export interface Espace {
  id: string;
  nom: string;
  chemin: string;
  distant: string | null;
}

export interface Config {
  espaces: Espace[];
  espace_actif: string | null;
}

export interface Noeud {
  nom: string;
  chemin: string;
  dossier: boolean;
  enfants: Noeud[];
}

export interface Modification {
  espace: string;
  chemins: string[];
}

export const lireConfig = () => invoke<Config>("lire_config");
export const ajouterEspace = (nom: string, chemin: string) => invoke<Config>("ajouter_espace", { nom, chemin });
export const creerEspacesParDefaut = () => invoke<Config>("creer_espaces_par_defaut");
export const retirerEspace = (id: string) => invoke<Config>("retirer_espace", { id });
export const definirEspaceActif = (id: string) => invoke<void>("definir_espace_actif", { id });
export const listerArborescence = (espace: string) => invoke<Noeud[]>("lister_arborescence", { espace });
export const lireNote = (espace: string, chemin: string) => invoke<string>("lire_note", { espace, chemin });
export const ecrireNote = (espace: string, chemin: string, contenu: string) =>
  invoke<void>("ecrire_note", { espace, chemin, contenu });
export const creerNote = (espace: string, dossier: string, titre: string) =>
  invoke<string>("creer_note", { espace, dossier, titre });
export const creerDossier = (espace: string, dossier: string, nom: string) =>
  invoke<string>("creer_dossier", { espace, dossier, nom });
export const renommer = (espace: string, chemin: string, nom: string) =>
  invoke<string>("renommer", { espace, chemin, nom });
export const deplacer = (espace: string, chemin: string, destination: string) =>
  invoke<string>("deplacer", { espace, chemin, destination });
export const supprimer = (espace: string, chemin: string) => invoke<void>("supprimer", { espace, chemin });

/**
 * Propose d'enregistrer un fichier exporté. L'emplacement est choisi dans la boîte de dialogue
 * du système, côté Rust : l'interface ne fournit jamais de chemin. Renvoie `null` si annulé.
 */
export const exporterFichier = (nom: string, octets: Uint8Array) =>
  invoke<string | null>("exporter_fichier", octets, { headers: { "x-nom": encodeURIComponent(nom) } });

/** Enregistre une image dans `assets/` à côté de la note. Renvoie le chemin relatif à la note. */
export const enregistrerImage = (espace: string, dossier: string, nom: string, octets: Uint8Array) =>
  invoke<string>("enregistrer_image", octets, {
    headers: {
      "x-espace": encodeURIComponent(espace),
      "x-dossier": encodeURIComponent(dossier),
      "x-nom": encodeURIComponent(nom),
    },
  });
