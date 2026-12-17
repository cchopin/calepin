import { invoke as appeler, type InvokeArgs, type InvokeOptions } from "@tauri-apps/api/core";
import { traduireErreur, type Langue, type ReglageLangue } from "./langue";

/** Appel d'une commande Rust. Les messages d'erreur, écrits en français, sont mis dans la langue de l'interface. */
const invoke = <T>(commande: string, arguments_?: InvokeArgs, options?: InvokeOptions): Promise<T> =>
  appeler<T>(commande, arguments_, options).catch((e: unknown) => {
    throw typeof e === "string" ? traduireErreur(e) : e;
  });

export interface Espace {
  id: string;
  nom: string;
  chemin: string;
  distant: string | null;
  /** Nom de l'icône choisie ; absente, l'initiale s'affiche. */
  icone?: string | null;
}

export interface Config {
  espaces: Espace[];
  espace_actif: string | null;
  inactivite_minutes: number;
  raccourci_reunion: string;
  espace_reunions: string | null;
  lancement_session: boolean;
  rappel_actions: boolean;
  verifier_versions: boolean;
  /** « fr », « en » ou « systeme ». */
  langue?: ReglageLangue;
}

/** Réunion du Calendrier proposée pour une note. Les heures sont locales, `AAAA-MM-JJTHH:MM`. */
export interface Evenement {
  titre: string;
  debut: string;
  fin: string;
  lieu: string | null;
  participants: string[];
  lien_teams: string | null;
  en_cours: boolean;
}

export interface Action {
  chemin: string;
  /** Numéro de ligne dans la note, à partir de 1. */
  ligne: number;
  texte: string;
  personnes: string[];
  /** Échéance au format AAAA-MM-JJ. */
  echeance: string | null;
}

export interface ActionsEspace {
  espace: string;
  actions: Action[];
}

export interface EtatSynchro {
  depot: boolean;
  distant: string | null;
  modifications: number;
  a_envoyer: number;
  conflit: boolean;
  chiffrement: EtatChiffrement;
}

/** `verrouille` : espace chiffré dont la clé manque sur ce Mac. */
export type EtatChiffrement = "clair" | "actif" | "verrouille";

export interface InfoChiffrement {
  etat: EtatChiffrement;
  /** Clé publique de l'espace, s'il est chiffré. */
  destinataire: string | null;
  /** Des notes de cet espace sont déjà sur le dépôt distant. */
  deja_envoye: boolean;
}

/** Secret détecté dans un fichier ; la valeur elle-même n'est jamais transmise. */
export interface Trouvaille {
  chemin: string;
  ligne: number;
  regle: string;
  extrait: string;
  empreinte: string;
}

export interface Bilan {
  issue: "a-jour" | "local" | "conflit" | "secrets" | "verrouille";
  secrets: Trouvaille[];
  etat: EtatSynchro;
}

export interface Conflit {
  chemin: string;
  /** `null` : fichier supprimé de ce côté (ou non textuel si `binaire`). */
  distante: string | null;
  locale: string | null;
  binaire: boolean;
}

export type Choix = "locale" | "distante" | "deux";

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
/** Dossier proposé pour un nouvel espace, et s'il s'agit du dépôt partagé des espaces existants. */
export const dossierDesEspaces = () => invoke<{ dossier: string; partage: boolean; distant: string | null }>("dossier_des_espaces");
export const rapprocherEspaces = () => invoke<Config | null>("rapprocher_espaces");
export const ajouterEspace = (nom: string, chemin: string, distant: string | null, token: string | null) =>
  invoke<Config>("ajouter_espace", { nom, chemin, distant, token });

/** Ce que l'import d'un coffre Obsidian a fait, et les chemins à vérifier. */
export interface BilanObsidian {
  notes: number;
  pieces: number;
  modeles: number;
  journal: number;
  liens: number;
  inclusions: number;
  ignores: number;
  introuvables: string[];
  illisibles: string[];
  non_repris: string[];
  demesurees: string[];
  trop_gros: string[];
}
export const importerObsidian = (coffre: string, nom: string, chemin: string) =>
  invoke<{ config: Config; bilan: BilanObsidian }>("importer_obsidian", { coffre, nom, chemin });

export const etatSynchro = (espace: string) => invoke<EtatSynchro>("etat_synchro", { espace });
export const etatChiffrement = (espace: string) => invoke<InfoChiffrement>("etat_chiffrement", { espace });
export const activerChiffrement = (espace: string) => invoke<InfoChiffrement>("activer_chiffrement", { espace });
export const cleChiffrement = (espace: string) => invoke<string>("cle_chiffrement", { espace });
export const exporterCle = (espace: string, chemin: string) => invoke<void>("exporter_cle", { espace, chemin });
export const deverrouillerEspace = (espace: string, cle: string | null, fichier: string | null) =>
  invoke<InfoChiffrement>("deverrouiller_espace", { espace, cle, fichier });
export interface Partage {
  id: string;
  url: string;
  fichier: string;
  /** Dernière publication, `AAAA-MM-JJ HH:MM`. */
  date: string;
}
export interface PartageInscrit extends Partage {
  chemin: string;
  /** Faux si la note a été supprimée : son lien existe toujours. */
  existe: boolean;
}
export interface EtatPartage {
  token: boolean;
  partage: Partage | null;
  partages: PartageInscrit[];
}
export interface Publication {
  partage: Partage;
  nouveau: boolean;
  remplace: boolean;
}
export const etatPartage = (espace: string, chemin: string | null) =>
  invoke<EtatPartage>("etat_partage", { espace, chemin });
export const notesPartagees = (espace: string) => invoke<string[]>("notes_partagees", { espace });
export const definirTokenPartage = (token: string) => invoke<string>("definir_token_partage", { token });
export const retirerTokenPartage = () => invoke<void>("retirer_token_partage");
export const partagerNote = (espace: string, chemin: string, titre: string, contenu: string, images: string[]) =>
  invoke<Publication>("partager_note", { espace, chemin, titre, contenu, images });
export const imagePartageable = (espace: string, chemin: string) =>
  invoke<boolean>("image_partageable", { espace, chemin });
export const actualiserPartage = (espace: string, chemin: string, titre: string, contenu: string, images: string[]) =>
  invoke<"non_partagee" | "inchangee" | "sans_token" | "publiee" | "disparue">("actualiser_partage", {
    espace,
    chemin,
    titre,
    contenu,
    images,
  });
export const arreterPartage = (espace: string, chemin: string) => invoke<void>("arreter_partage", { espace, chemin });
export const synchroniser = (espace: string) => invoke<Bilan>("synchroniser", { espace });
export const listerConflits = (espace: string) => invoke<Conflit[]>("lister_conflits", { espace });
export const resoudreConflit = (espace: string, chemin: string, choix: Choix) =>
  invoke<void>("resoudre_conflit", { espace, chemin, choix });
export const continuerSynchro = (espace: string) => invoke<Bilan>("continuer_synchro", { espace });
export const abandonnerSynchro = (espace: string) => invoke<EtatSynchro>("abandonner_synchro", { espace });
export const ignorerSecret = (espace: string, empreinte: string) =>
  invoke<void>("ignorer_secret", { espace, empreinte });
export const definirDistant = (espace: string, url: string | null, token: string | null) =>
  invoke<Config>("definir_distant", { espace, url, token });
export const quitter = () => invoke<void>("quitter");

/** `acces` est faux si Carnet n'est pas autorisé à lire le Calendrier. */
export const evenementsProches = () => invoke<{ acces: boolean; evenements: Evenement[] }>("evenements_proches");
export const creerNoteReunion = (espace: string, evenement: Evenement | null) =>
  invoke<string>("creer_note_reunion", { espace, evenement });
export const listerActions = () => invoke<ActionsEspace[]>("lister_actions");

export interface Extrait {
  /** Numéro de ligne dans la note, à partir de 1. */
  ligne: number;
  texte: string;
  /** Passages trouvés dans `texte` : positions de début et de fin. */
  marques: [number, number][];
}

export interface Trouve {
  espace: string;
  chemin: string;
  extraits: Extrait[];
  /** Nombre de lignes de la note qui contiennent un mot cherché. */
  lignes: number;
}

export interface NoteListee {
  espace: string;
  chemin: string;
}

export const rechercher = (requete: string, espace: string | null) =>
  invoke<Trouve[]>("rechercher", { requete, espace });
export const listerNotes = () => invoke<NoteListee[]>("lister_notes");
/** Note du journal pour `date` (AAAA-MM-JJ), ou du jour sans date ; créée au besoin. */
export const ouvrirJournal = (espace: string, date: string | null = null) => invoke<string>("ouvrir_journal", { espace, date });
export const capturer = (espace: string, texte: string) => invoke<void>("capturer", { espace, texte });
export const ouvrirCapture = () => invoke<void>("ouvrir_capture");
export const fermerCapture = () => invoke<void>("fermer_capture");
export const creerEspacesParDefaut = () => invoke<Config>("creer_espaces_par_defaut");
/** Écrit l'espace d'exemple s'il manque, l'ajoute à la liste et l'affiche. */
export const creerEspaceExemple = () => invoke<Config>("creer_espace_exemple");
export const retirerEspace = (id: string) => invoke<Config>("retirer_espace", { id });
export const renommerEspace = (id: string, nom: string) => invoke<Config>("renommer_espace", { id, nom });
/** Donne une icône à l'espace, ou la retire (`null`) pour revenir à l'initiale. */
export const definirIconeEspace = (id: string, icone: string | null) =>
  invoke<Config>("definir_icone_espace", { id, icone });
export const definirEspaceActif = (id: string) => invoke<void>("definir_espace_actif", { id });
export const listerArborescence = (espace: string) => invoke<Noeud[]>("lister_arborescence", { espace });
export const lireNote = (espace: string, chemin: string) => invoke<string>("lire_note", { espace, chemin });
export const ecrireNote = (espace: string, chemin: string, contenu: string) =>
  invoke<void>("ecrire_note", { espace, chemin, contenu });
/** Sans `modele`, la note reçoit le modèle par défaut de son dossier, s'il y en a un. */
export const creerNote = (espace: string, dossier: string, titre: string, modele: string | null = null) =>
  invoke<string>("creer_note", { espace, dossier, titre, modele });

export interface Retrolien {
  /** Espace de la note qui cite : un autre que celui de la note citée pour `[[espace:note]]`. */
  espace: string;
  chemin: string;
  ligne: number;
  texte: string;
}

export interface TagCompte {
  tag: string;
  notes: number;
}

export interface Modele {
  nom: string;
  fourni: boolean;
  personnalise: boolean;
  /** Fichier du modèle dans son espace, s'il en a un. */
  chemin: string | null;
  /** Espace qui range ce fichier, s'il n'est pas celui demandé. */
  espace: string | null;
}

/** Ligne d'une autre note qui cite le titre de la note sans lien. */
export interface Mention {
  chemin: string;
  ligne: number;
  texte: string;
  debut: number;
  fin: number;
}

export interface ModelesEspace {
  modeles: Modele[];
  /** Modèle par défaut de chaque dossier qui en a un (clé vide : tout l'espace). */
  par_dossier: Record<string, string>;
}

export const retroliens = (espace: string, chemin: string) => invoke<Retrolien[]>("retroliens", { espace, chemin });
export const mentions = (espace: string, chemin: string) => invoke<Mention[]>("mentions", { espace, chemin });
/** Dans la note `source`, la citation devient un lien vers la note `cible`. */
export const lierMention = (espace: string, source: string, mention: Mention, cible: string) =>
  invoke<void>("lier_mention", { espace, source, ligne: mention.ligne, debut: mention.debut, fin: mention.fin, cible });
export const listerTags = (espace: string | null) => invoke<TagCompte[]>("lister_tags", { espace });
export const notesDuTag = (tag: string, espace: string | null) => invoke<NoteListee[]>("notes_du_tag", { tag, espace });
export const listerModeles = (espace: string) => invoke<ModelesEspace>("lister_modeles", { espace });
export const associerModele = (espace: string, dossier: string, modele: string | null) =>
  invoke<void>("associer_modele", { espace, dossier, modele });
export const renommerModele = (espace: string, nom: string, nouveau: string) =>
  invoke<{ espace: string | null; chemin: string }>("renommer_modele", { espace, nom, nouveau });
export const preparerModele = (espace: string, nom: string) => invoke<{ espace: string | null; chemin: string }>("preparer_modele", { espace, nom });
export const creerDossier = (espace: string, dossier: string, nom: string) =>
  invoke<string>("creer_dossier", { espace, dossier, nom });
export const renommer = (espace: string, chemin: string, nom: string) =>
  invoke<string>("renommer", { espace, chemin, nom });
export const deplacer = (espace: string, chemin: string, destination: string) =>
  invoke<string>("deplacer", { espace, chemin, destination });
export const ranger = (espace: string, chemin: string, cible: string, apres: boolean) =>
  invoke<string>("ranger", { espace, chemin, cible, apres });
export const ordreAlphabetique = (espace: string, dossier: string) =>
  invoke<void>("ordre_alphabetique", { espace, dossier });
export const supprimer = (espace: string, chemin: string) => invoke<void>("supprimer", { espace, chemin });

/**
 * Propose d'enregistrer un fichier exporté. L'emplacement est choisi dans la boîte de dialogue
 * du système, côté Rust : l'interface ne fournit jamais de chemin. Renvoie `null` si annulé.
 */
export const exporterFichier = (nom: string, octets: Uint8Array) =>
  invoke<string | null>("exporter_fichier", octets, { headers: { "x-nom": encodeURIComponent(nom) } });

/** Exporte en PDF ce qui est préparé pour l'impression. Renvoie le chemin, ou `null` si annulé. */
export const exporterPdf = (nom: string) => invoke<string | null>("exporter_pdf", { nom });

/** Octets d'une image de l'espace. */
export const lireImage = (espace: string, chemin: string) => invoke<ArrayBuffer>("lire_image", { espace, chemin });

/** Notes favorites de l'espace, dans l'ordre d'ajout. */
export const listerFavoris = (espace: string) => invoke<string[]>("lister_favoris", { espace });
/** Ajoute la note aux favoris ou l'en retire. Renvoie la nouvelle liste. */
export const basculerFavori = (espace: string, chemin: string) =>
  invoke<string[]>("basculer_favori", { espace, chemin });

export interface Reglages {
  inactiviteMinutes: number;
  raccourciReunion: string;
  espaceReunions: string | null;
  lancementSession: boolean;
  rappelActions: boolean;
  verifierVersions: boolean;
}


/** Change la langue des menus et la retient. Renvoie celle que l'interface doit prendre. */
export const definirLangue = (reglage: ReglageLangue) => invoke<Langue>("definir_langue", { reglage });

export const definirReglages = (reglages: Reglages) => invoke<Config>("definir_reglages", { reglages });

/** Cache la fenêtre sans quitter Carnet. */
export const masquerFenetre = () => invoke<void>("masquer_fenetre");
/** Ouvre le menu du clic droit dans le texte d'une note. */
export const menuEditeur = () => invoke<void>("menu_editeur");

/** Secrets reconnus dans un texte en cours de frappe ; les secrets ignorés sont écartés. */
export const analyserSecrets = (espace: string, chemin: string, texte: string) =>
  invoke<Trouvaille[]>("analyser_secrets", { espace, chemin, texte });

/** Une version enregistrée d'une note. */
export interface Version {
  commit: string;
  /** Date ISO 8601. */
  date: string;
  auteur: string;
  message: string;
  /** Chemin de la note dans cette version. */
  chemin: string;
}

export const historiqueNote = (espace: string, chemin: string) =>
  invoke<Version[]>("historique_note", { espace, chemin });
export const versionNote = (espace: string, commit: string, chemin: string) =>
  invoke<string>("version_note", { espace, commit, chemin });
/** Enregistre l'état actuel de l'espace dans son historique local. */
export const enregistrerVersion = (espace: string) => invoke<void>("enregistrer_version", { espace });

/** Enregistre une image dans `assets/` à côté de la note. Renvoie le chemin relatif à la note. */
/** Enregistre une pièce jointe dans `assets/`, à côté de la note. Renvoie son chemin relatif. */
export const enregistrerPiece = (espace: string, dossier: string, nom: string, octets: Uint8Array) =>
  invoke<string>("enregistrer_piece", octets, {
    headers: {
      "x-espace": encodeURIComponent(espace),
      "x-dossier": encodeURIComponent(dossier),
      "x-nom": encodeURIComponent(nom),
    },
  });

/** Ouvre une pièce jointe dans son application habituelle. */
export const ouvrirPiece = (espace: string, chemin: string) => invoke<void>("ouvrir_piece", { espace, chemin });

export const enregistrerImage = (espace: string, dossier: string, nom: string, octets: Uint8Array) =>
  invoke<string>("enregistrer_image", octets, {
    headers: {
      "x-espace": encodeURIComponent(espace),
      "x-dossier": encodeURIComponent(dossier),
      "x-nom": encodeURIComponent(nom),
    },
  });

// --- Nouvelles versions ---

export interface MiseAJour {
  version: string;
  actuelle: string;
  page: string;
  /** Absente quand Carnet ne sait pas installer cette version lui-même. */
  archive: { url: string; empreinte: string } | null;
}

/** Version plus récente publiée sur GitHub, ou `null`. */
export const chercherMiseAJour = () => invoke<MiseAJour | null>("chercher_mise_a_jour");
/** Télécharge, vérifie et met en place la version ; elle prend effet au prochain lancement. */
export const installerMiseAJour = () => invoke<void>("installer_mise_a_jour");
/** À appeler juste avant de quitter : Carnet se rouvre une fois arrêté. */
export const rouvrirApresArret = () => invoke<void>("rouvrir_apres_arret");
