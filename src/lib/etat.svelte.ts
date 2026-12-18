import { listen } from "@tauri-apps/api/event";
import { ask } from "@tauri-apps/plugin-dialog";
import { tick, untrack } from "svelte";
import * as api from "./api";
import { arreterPartages } from "./partage-auto";
import { dossierParent, estDansDossier, partagesOrphelins, remplacerPrefixe, titre } from "./chemins";
import { Annuaire, separerEspace } from "./editeur/liens-internes";
import { blocMermaid, type NomModele } from "./editeur/mermaid-modeles";
import { blocRepliable } from "./editeur/repliable";
import type { EntreeMenu } from "./editeur/tableau";
import { aplatir, compterDues, jour } from "./actions";
import { borneLargeur, LARGEUR_BARRE, ongletsAFermer, type Portee } from "./onglets";
import { ajouterRecent, lireLieux, Parcours, type Lieu } from "./navigation";
import { langueActuelle, tr, type ReglageLangue } from "./langue";

export interface Onglet {
  id: number;
  espace: string;
  chemin: string;
  /** Dernier contenu lu ou écrit sur le disque. */
  contenu: string;
  modifie: boolean;
  /**
   * Onglet de passage : la note a été ouverte pour être regardée. Il est remplacé par la
   * prochaine note ouverte, sauf si on y clique, si on y écrit ou si on le garde.
   */
  provisoire?: boolean;
}

interface Menu {
  x: number;
  y: number;
  entrees: EntreeMenu[];
}

/** Ce que liste la palette : tout, ou un choix de modèle. */
export type ModePalette =
  | { genre: "tout" }
  | { genre: "depuis-modele" }
  | { genre: "modeles" }
  | { genre: "plan" }
  | { genre: "modele-dossier"; dossier: string };

const DELAI_SAUVEGARDE = 800;
const CLE_RETROLIENS = "panneau-retroliens";
const CLE_MODELES = "section-modeles";
const CLE_FAVORIS = "section-favoris";
const CLE_LARGEUR = "largeur-barre";
const CLE_RECENTS = "notes-recentes";
const CLE_ONGLETS = "onglets-ouverts";
const CLE_BARRE = "volet-lateral";

export const etat = $state({
  pret: false,
  espaces: [] as api.Espace[],
  espaceActif: null as string | null,
  /** Minutes sans modification avant la synchronisation automatique. */
  inactiviteMinutes: 5,
  /** Raccourci global de la note de réunion, noté comme Tauri l'attend. Vide : aucun. */
  raccourciReunion: "",
  /** Carnet se lance à l'ouverture de session et reste dans la barre de menus. */
  lancementSession: false,
  arbre: [] as api.Noeud[],
  /** Envoyer le matin une notification des actions du jour et en retard. */
  rappelActions: true,
  verifierVersions: true,
  /** Réglage de langue : une langue, ou celle du système. */
  langue: "systeme" as ReglageLangue,
  /** Version plus récente trouvée sur GitHub. */
  miseAJour: null as api.MiseAJour | null,
  dialogueMiseAJour: false,
  /** Nombre d'actions à faire aujourd'hui ou en retard, tous espaces confondus. */
  actionsDues: 0,
  /** Notes favorites de l'espace affiché. */
  favoris: [] as string[],
  /** Dossiers dépliés, par clé `espace:chemin`. */
  deplies: {} as Record<string, boolean>,
  /** Dossier qui reçoit les nouvelles notes créées au clavier. */
  dossierCourant: "",
  onglets: [] as Onglet[],
  actif: null as number | null,
  /** Chemin en cours de renommage dans l'arborescence. */
  edition: null as string | null,
  menu: null as Menu | null,
  dialogueEspace: false,
  dialogueObsidian: false,
  dialogueTableau: false,
  dialogueRenommerEspace: false,
  /** Modèle fourni montré en aperçu (il n'a pas de fichier à ouvrir). */
  /** Nom du modèle en cours de renommage dans la barre latérale. */
  modeleEdite: null as string | null,
  dialoguePartage: false,
  /** Notes partagées par un lien, pour l'espace de la note ouverte. */
  partagees: { espace: null as string | null, chemins: [] as string[] },
  /** Zone principale : les notes, ou la vue des actions ouvertes. */
  vue: "notes" as "notes" | "actions" | "tags",
  /** Tag affiché dans la vue par tag. */
  tag: null as string | null,
  /** Tous les tags connus, pour l'autocomplétion. */
  tags: [] as string[],
  /** Augmente quand la liste des notes ou leur contenu indexé change. */
  revision: 0,
  /** Lignes des autres notes qui citent la note active. */
  retroliens: [] as api.Retrolien[],
  panneauRetroliens: localStorage.getItem(CLE_RETROLIENS) === "oui",
  /** Lignes des autres notes qui citent le titre de la note active sans lien. */
  mentions: [] as api.Mention[],
  /** Modèles de l'espace affiché, pour la barre latérale et les menus. */
  modeles: [] as api.Modele[],
  sectionModeles: localStorage.getItem(CLE_MODELES) !== "non",
  sectionFavoris: localStorage.getItem(CLE_FAVORIS) !== "non",
  modePalette: { genre: "tout" } as ModePalette,
  /** Réunions parmi lesquelles choisir pour la note de réunion. */
  dialogueReunion: null as api.Evenement[] | null,
  /** Calendrier du journal : choisir la date de la note à ouvrir ou à créer. */
  dialogueJournal: false,
  dialogueCompteRendu: false,
  dialogueHistorique: false,
  dialogueReglages: false,
  dialogueRaccourcis: false,
  barreLaterale: localStorage.getItem(CLE_BARRE) !== "non",
  largeurBarre: borneLargeur(Number(localStorage.getItem(CLE_LARGEUR) ?? LARGEUR_BARRE)),
  /** Vrai pendant que le titre de la note ouverte se renomme dans le fil d'Ariane. */
  renommage: false,
  /** Dernières notes ouvertes, la plus récente d'abord. */
  recents: lireLieux(localStorage.getItem(CLE_RECENTS)) as Lieu[],
  /** Message de confirmation passager, par exemple après un export. */
  information: null as string | null,
  palette: false,
  recherche: false,
  /** Espace des notes de réunion, s'il est fixé dans la configuration. */
  espaceReunions: null as string | null,
  erreur: null as string | null,
  sauvegardeEnErreur: false,
  /** Statistiques de la note active, tenues à jour par l'éditeur. */
  stats: { mots: 0, caracteres: 0 },
});

/** Accès au texte des onglets, fourni par le composant éditeur. */
export const pont = {
  texte: (_id: number): string | null => null,
  /** Réaligne le source des tableaux de l'onglet avant l'enregistrement. */
  normaliser: (_id: number): void => {},
  /** Insère un bloc Markdown à l'emplacement du curseur de l'onglet actif. */
  insererBloc: (_bloc: string): void => {},
  remplacer: (_id: number, _texte: string): void => {},
  oublier: (_id: number): void => {},
  /** Place le curseur au début d'une ligne (numérotée à partir de 1) de l'onglet actif. */
  allerALigne: (_ligne: number): void => {},
  /** Ouvre la recherche dans la note affichée. */
  chercher: (): void => {},
  /** Applique une mise en forme à la sélection de la note affichée. */
  formater: (_genre: string): void => {},
  /** Replie ou déplie la section du curseur (« section »), toutes (« tout ») ou aucune (« rien »). */
  plier: (_genre: string): void => {},
};

/** Points d'accroche de la synchronisation, branchés par `synchro.svelte.ts`. */
export const crochets = {
  /** Un fichier de l'espace a changé, dans Carnet ou ailleurs. */
  modification: (_espace: string): void => {},
  /** Entrée de menu que ce module ne traite pas lui-même. */
  menu: (_identifiant: string): void => {},
};

const annuaires = new Map<string, Annuaire>();
const annuaireVide = new Annuaire([]);

/** Notes connues d'un espace, pour résoudre les liens internes. */
export function annuaire(espace: string): Annuaire {
  return annuaires.get(espace) ?? annuaireVide;
}

/** Relit la liste des notes et des tags tenue par l'index. */
async function rafraichirNotes() {
  try {
    const [notes, tags] = await Promise.all([api.listerNotes(), api.listerTags(null)]);
    const parEspace = new Map<string, string[]>();
    for (const note of notes) {
      const chemins = parEspace.get(note.espace);
      if (chemins) chemins.push(note.chemin);
      else parEspace.set(note.espace, [note.chemin]);
    }
    annuaires.clear();
    for (const [espace, chemins] of parEspace) annuaires.set(espace, new Annuaire(chemins));
    etat.tags = tags.map((t) => t.tag);
  } catch (e) {
    signaler(e);
  }
  etat.revision++;
  compterActionsBientot();
}

let minuterieActions: ReturnType<typeof setTimeout> | undefined;

/** Recompte les actions qui pressent dans l'espace affiché. */
async function compterActions() {
  try {
    etat.actionsDues = compterDues(aplatir(await api.listerActions()), jour(new Date()), etat.espaceActif);
  } catch {
    // Le compteur garde sa valeur : la vue des actions signalera le problème.
  }
}

/** Le même recompte, un peu après le dernier changement. */
function compterActionsBientot() {
  clearTimeout(minuterieActions);
  minuterieActions = setTimeout(() => void compterActions(), 4000);
}

/**
 * Espace et cible d'un lien écrit dans une note de `espace`. `[[espace:note]]` désigne une note
 * d'un autre espace ; elle se cherche alors depuis la racine de cet espace.
 */
export function viser(espace: string, depuis: string, cible: string): { espace: string; depuis: string; cible: string } {
  const ailleurs = separerEspace(cible, etat.espaces);
  return ailleurs ? { ...ailleurs, depuis: ailleurs.espace === espace ? depuis : "" } : { espace, depuis, cible };
}

/** Notes créées sous un nom provisoire : leur titre suivra le premier renommage. */
const fraiches = new Set<string>();

/** Élément en cours de glisser-déposer dans l'arborescence. */
export const glisser = { chemin: null as string | null };

let compteur = 0;
const minuteries = new Map<number, ReturnType<typeof setTimeout>>();
const ecritures = new Map<number, Promise<void>>();

let finInformation: ReturnType<typeof setTimeout> | undefined;

/** Affiche un court message de confirmation, qui s'efface de lui-même. */
export function informer(message: string) {
  etat.information = message;
  clearTimeout(finInformation);
  finInformation = setTimeout(() => (etat.information = null), 5000);
}

export function signaler(e: unknown) {
  etat.erreur = typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}

async function essayer<T>(action: () => Promise<T>): Promise<T | undefined> {
  try {
    return await action();
  } catch (e) {
    signaler(e);
    return undefined;
  }
}

export function cleDossier(chemin: string): string {
  return `${etat.espaceActif}:${chemin}`;
}

export function ongletActif(): Onglet | undefined {
  return etat.onglets.find((o) => o.id === etat.actif);
}

function appliquerConfig(config: api.Config) {
  etat.espaces = config.espaces;
  etat.inactiviteMinutes = config.inactivite_minutes;
  etat.raccourciReunion = config.raccourci_reunion;
  etat.lancementSession = config.lancement_session;
  etat.rappelActions = config.rappel_actions;
  etat.verifierVersions = config.verifier_versions;
  etat.langue = config.langue ?? "systeme";
  etat.espaceReunions = config.espace_reunions;
  const actif = config.espaces.find((e) => e.id === config.espace_actif) ?? config.espaces[0];
  etat.espaceActif = actif?.id ?? null;
  etat.dossierCourant = "";
}

/**
 * Reprend les espaces que déclarent les dépôts partagés : un espace ajouté ou renommé sur un
 * autre Mac apparaît ici. Les onglets d'un espace qui n'est plus dans la liste sont fermés.
 */
export async function rapprocherEspaces() {
  const config = await api.rapprocherEspaces().catch(() => null);
  if (!config) return;
  await enregistrerTout();
  const connus = new Set(config.espaces.map((e) => e.id));
  for (const o of etat.onglets.filter((o) => !connus.has(o.espace))) retirerOnglet(o.id);
  const actif = etat.espaceActif;
  appliquerConfig(config);
  // L'espace affiché ne change pas sous les yeux de l'utilisateur s'il existe toujours.
  if (actif && connus.has(actif)) etat.espaceActif = actif;
  await rafraichirArbre();
}

export async function rafraichirArbre() {
  const espace = etat.espaceActif;
  if (!espace) {
    etat.arbre = [];
    etat.favoris = [];
    etat.modeles = [];
    return;
  }
  const [arbre, favoris, modeles] = await Promise.all([
    essayer(() => api.listerArborescence(espace)),
    api.listerFavoris(espace).catch(() => [] as string[]),
    api.listerModeles(espace).then(
      (m) => m.modeles,
      () => [] as api.Modele[],
    ),
  ]);
  if (etat.espaceActif !== espace) return;
  if (arbre) etat.arbre = arbre;
  etat.favoris = favoris;
  etat.modeles = modeles;
}

// --- Notes partagées ---

/** Relit la liste des notes partagées de l'espace ; une réponse dépassée par une demande plus récente est ignorée. */
export async function actualiserPartagees(espace: string) {
  const demande = ++demandePartagees;
  const chemins = await api.notesPartagees(espace).catch(() => [] as string[]);
  if (demande === demandePartagees) etat.partagees = { espace, chemins };
}
let demandePartagees = 0;

export const estPartagee = (espace: string, chemin: string) =>
  etat.partagees.espace === espace && etat.partagees.chemins.includes(chemin);

// --- Favoris ---

/** Épingle la note en haut de la barre latérale, ou la retire. */
export async function basculerFavori(espace: string, chemin: string) {
  const favoris = await essayer(() => api.basculerFavori(espace, chemin));
  if (favoris === undefined) return;
  if (etat.espaceActif === espace) etat.favoris = favoris;
  crochets.modification(espace);
}

export function menuFavori(x: number, y: number, chemin: string) {
  const espace = etat.espaceActif;
  if (!espace) return;
  ouvrirMenu(x, y, [
    { libelle: tr("Ouvrir"), action: () => void ouvrirNote(espace, chemin) },
    { libelle: tr("Retirer des favoris"), action: () => void basculerFavori(espace, chemin) },
  ]);
}

// --- Espaces ---

export async function changerEspace(id: string) {
  if (id === etat.espaceActif) return;
  etat.espaceActif = id;
  etat.dossierCourant = "";
  etat.edition = null;
  etat.arbre = [];
  void essayer(() => api.definirEspaceActif(id));
  void compterActions();
  await rafraichirArbre();
}

export async function ajouterEspace(
  nom: string,
  chemin: string,
  distant: string | null = null,
  token: string | null = null,
): Promise<boolean> {
  const config = await essayer(() => api.ajouterEspace(nom, chemin, distant, token));
  if (!config) return false;
  appliquerConfig(config);
  await rafraichirArbre();
  return true;
}

/** Copie un coffre Obsidian dans un nouvel espace et l'affiche. `null` en cas d'échec, signalé. */
export async function importerObsidian(coffre: string, nom: string, chemin: string): Promise<api.BilanObsidian | null> {
  const importation = await essayer(() => api.importerObsidian(coffre, nom, chemin));
  if (!importation) return null;
  appliquerConfig(importation.config);
  etat.vue = "notes";
  await rafraichirArbre();
  return importation.bilan;
}

export async function creerEspacesParDefaut() {
  const config = await essayer(() => api.creerEspacesParDefaut());
  if (!config) return;
  appliquerConfig(config);
  await rafraichirArbre();
}

// --- Nouvelles versions ---

/**
 * Demande à GitHub s'il existe une version plus récente. Au lancement, la recherche est
 * silencieuse ; à la demande, elle dit aussi quand il n'y a rien ou que GitHub ne répond pas.
 */
export async function chercherMiseAJour(aLaDemande = false) {
  try {
    etat.miseAJour = await api.chercherMiseAJour();
  } catch (e) {
    if (aLaDemande) signaler(e);
    return;
  }
  if (!aLaDemande) return;
  if (etat.miseAJour) etat.dialogueMiseAJour = true;
  else informer(tr("Carnet est à jour."));
}

/** Affiche l'espace d'exemple, créé au besoin, sur sa note d'accueil. */
export async function ouvrirEspaceExemple() {
  const config = await essayer(() => api.creerEspaceExemple());
  if (!config) return;
  appliquerConfig(config);
  etat.vue = "notes";
  await rafraichirArbre();
  const accueil = etat.arbre.find((n) => n.chemin === "Accueil.md" || n.chemin === "Home.md");
  if (etat.espaceActif && accueil) {
    await ouvrirNote(etat.espaceActif, accueil.chemin, true);
  }
}

/** Change l'icône de l'espace actif (`null` : l'initiale). Renvoie le message d'erreur, ou `null`. */
export async function definirIconeEspaceActif(icone: string | null): Promise<string | null> {
  const id = etat.espaceActif;
  if (!id) return null;
  try {
    etat.espaces = (await api.definirIconeEspace(id, icone)).espaces;
    return null;
  } catch (e) {
    return String(e);
  }
}

/** Change le nom affiché de l'espace actif. Renvoie le message d'erreur, ou `null` si c'est fait. */
export async function renommerEspaceActif(nom: string): Promise<string | null> {
  const id = etat.espaceActif;
  if (!id) return null;
  // Les liens entre espaces sont corrigés sur le disque : les notes ouvertes y sont d'abord écrites.
  await enregistrerTout();
  try {
    const config = await api.renommerEspace(id, nom);
    etat.espaces = config.espaces;
    etat.espaceReunions = config.espace_reunions;
    return null;
  } catch (e) {
    return String(e);
  }
}

async function retirerEspaceActif() {
  const espace = etat.espaces.find((e) => e.id === etat.espaceActif);
  if (!espace) return;
  const accord = await ask(
    tr("Retirer l'espace « {0} » de Carnet ? Les fichiers restent dans {1}.", espace.nom, espace.chemin),
    { title: tr("Retirer l'espace"), kind: "warning", okLabel: tr("Retirer"), cancelLabel: tr("Annuler") },
  );
  if (!accord) return;
  await enregistrerTout();
  for (const o of etat.onglets.filter((o) => o.espace === espace.id)) retirerOnglet(o.id);
  const config = await essayer(() => api.retirerEspace(espace.id));
  if (!config) return;
  appliquerConfig(config);
  await rafraichirArbre();
}

// --- Onglets et sauvegarde ---

/**
 * Ouvre une note. Par défaut dans un onglet de passage, qui prend la place du précédent onglet
 * de passage ; `garder` ouvre un onglet ordinaire (note créée, double-clic).
 */
export async function ouvrirNote(espace: string, chemin: string, garder = false) {
  etat.vue = "notes";
  const existant = etat.onglets.find((o) => o.espace === espace && o.chemin === chemin);
  if (existant) {
    etat.actif = existant.id;
    if (garder) existant.provisoire = false;
    return;
  }
  const contenu = await essayer(() => api.lireNote(espace, chemin));
  if (contenu === undefined) return;
  // Un double-clic lance deux ouvertures : la seconde rejoint l'onglet de la première.
  const entreTemps = etat.onglets.find((o) => o.espace === espace && o.chemin === chemin);
  if (entreTemps) {
    etat.actif = entreTemps.id;
    if (garder) entreTemps.provisoire = false;
    return;
  }
  const id = ++compteur;
  const onglet: Onglet = { id, espace, chemin, contenu, modifie: false, provisoire: !garder };
  // L'onglet de passage précédent cède sa place, au même endroit de la barre.
  const passage = garder ? undefined : etat.onglets.find((o) => o.provisoire);
  if (!passage) {
    etat.onglets.push(onglet);
    etat.actif = id;
    return;
  }
  etat.onglets.splice(etat.onglets.indexOf(passage), 0, onglet);
  etat.actif = id;
  await fermerOnglet(passage.id);
}

/** L'onglet de passage devient un onglet ordinaire. */
export function garderOnglet(id: number | null = etat.actif) {
  const onglet = etat.onglets.find((o) => o.id === id);
  if (onglet?.provisoire) onglet.provisoire = false;
}

function retirerOnglet(id: number) {
  const i = etat.onglets.findIndex((o) => o.id === id);
  if (i < 0) return;
  clearTimeout(minuteries.get(id));
  minuteries.delete(id);
  etat.onglets.splice(i, 1);
  pont.oublier(id);
  if (etat.actif === id) etat.actif = (etat.onglets[i] ?? etat.onglets[i - 1])?.id ?? null;
}

export async function fermerOnglet(id: number) {
  await enregistrer(id);
  retirerOnglet(id);
  ecritures.delete(id);
}

/** Ferme plusieurs onglets d'un coup ; chacun est enregistré avant de se fermer. */
export async function fermerOnglets(id: number, portee: Portee) {
  const garde = portee === "autres" || portee === "a-droite" ? id : null;
  for (const aFermer of ongletsAFermer(etat.onglets.map((o) => o.id), id, portee)) await fermerOnglet(aFermer);
  // L'onglet d'où part la commande devient l'onglet affiché si celui qui l'était a été fermé.
  if (garde !== null && etat.onglets.some((o) => o.id === garde) && !etat.onglets.some((o) => o.id === etat.actif)) etat.actif = garde;
}

/** Menu d'un onglet. */
export function menuOnglet(x: number, y: number, id: number) {
  const onglet = etat.onglets.find((o) => o.id === id);
  if (!onglet) return;
  const place = etat.onglets.indexOf(onglet);
  const seul = etat.onglets.length === 1;
  ouvrirMenu(x, y, [
    ...(onglet.provisoire ? [{ libelle: tr("Garder cet onglet ouvert"), action: () => garderOnglet(id) }] : []),
    { libelle: tr("Fermer cet onglet"), action: () => void fermerOnglets(id, "celui-ci") },
    ...(seul ? [] : [{ libelle: tr("Fermer les autres onglets"), action: () => void fermerOnglets(id, "autres") }]),
    ...(place < etat.onglets.length - 1
      ? [{ libelle: tr("Fermer les onglets à droite"), action: () => void fermerOnglets(id, "a-droite") }]
      : []),
    ...(seul ? [] : [{ libelle: tr("Fermer tous les onglets"), action: () => void fermerOnglets(id, "tous") }]),
    {
      libelle: tr("Montrer dans la barre latérale"),
      action: () => void montrerDansArbre(onglet.espace, onglet.chemin),
      separateur: true,
    },
  ]);
}

/** Affiche l'espace de la note et déplie ses dossiers, pour la retrouver dans l'arborescence. */
async function montrerDansArbre(espace: string, chemin: string) {
  if (etat.espaceActif !== espace) await changerEspace(espace);
  deplier(dossierParent(chemin));
  etat.dossierCourant = dossierParent(chemin);
  await ouvrirNote(espace, chemin);
}

/** Appelé par l'éditeur à chaque modification : planifie la sauvegarde automatique. */
export function marquerModifie(id: number) {
  const onglet = etat.onglets.find((o) => o.id === id);
  if (!onglet) return;
  onglet.modifie = true;
  onglet.provisoire = false;
  crochets.modification(onglet.espace);
  clearTimeout(minuteries.get(id));
  minuteries.set(id, setTimeout(() => void enregistrer(id), DELAI_SAUVEGARDE));
}

/** Enregistre tout de suite. Les écritures d'un même onglet se suivent sans se chevaucher. */
export function enregistrer(id: number): Promise<void> {
  clearTimeout(minuteries.get(id));
  minuteries.delete(id);
  const suite = (ecritures.get(id) ?? Promise.resolve()).then(() => ecrire(id));
  ecritures.set(id, suite);
  return suite;
}

async function ecrire(id: number) {
  const onglet = etat.onglets.find((o) => o.id === id);
  if (!onglet) return;
  // Une note seulement consultée n'est pas réécrite : ses tableaux restent tels quels.
  if (onglet.modifie) pont.normaliser(id);
  const texte = pont.texte(id);
  if (texte === null || texte === onglet.contenu) {
    onglet.modifie = false;
    return;
  }
  try {
    await api.ecrireNote(onglet.espace, onglet.chemin, texte);
    onglet.contenu = texte;
    onglet.modifie = pont.texte(id) !== texte;
    etat.sauvegardeEnErreur = false;
  } catch (e) {
    etat.sauvegardeEnErreur = true;
    signaler(e);
  }
}

export async function enregistrerTout() {
  await Promise.all(etat.onglets.map((o) => enregistrer(o.id)));
}

// --- Langue ---

/**
 * Change la langue de l'interface. Ses textes sont calculés au chargement : la page est
 * rechargée, une fois les notes enregistrées, et retrouve ses onglets comme à un lancement.
 */
export async function changerLangue(reglage: ReglageLangue) {
  await enregistrerTout();
  // Une note qui ne s'enregistre pas serait perdue au rechargement : l'erreur est affichée, et le
  // réglage en cours est redonné pour que la coche du menu revienne à sa place.
  if (etat.onglets.some((o) => o.modifie)) reglage = etat.langue;
  const langue = await essayer(() => api.definirLangue(reglage));
  if (!langue) return;
  etat.langue = reglage;
  if (langue !== langueActuelle()) location.reload();
}

// --- Notes de réunion ---

/** Espace qui reçoit les notes de réunion : celui de la configuration, sinon « pro » ou « work », sinon l'espace affiché. */
function espaceDesReunions(): string | null {
  const choisi =
    etat.espaces.find((e) => e.id === etat.espaceReunions) ?? etat.espaces.find((e) => ["pro", "work"].includes(e.nom.toLowerCase()));
  return choisi?.id ?? etat.espaceActif;
}

let reunionDemandee = false;

/** Note de réunion depuis le Calendrier : directe s'il n'y a qu'une réunion, au choix s'il y en a plusieurs. */
async function noteReunion() {
  if (reunionDemandee || etat.dialogueReunion) return;
  reunionDemandee = true;
  try {
    let evenements: api.Evenement[] = [];
    try {
      const reponse = await api.evenementsProches();
      evenements = reponse.evenements;
      if (!reponse.acces) {
        etat.erreur =
          tr("Carnet n'a pas accès au Calendrier : la note est vierge. L'accès se règle dans Réglages Système, Confidentialité et sécurité, Calendriers.");
      }
    } catch (e) {
      signaler(e);
    }
    if (evenements.length > 1) etat.dialogueReunion = evenements;
    else await creerNoteReunion(evenements[0] ?? null);
  } finally {
    reunionDemandee = false;
  }
}

export async function creerNoteReunion(evenement: api.Evenement | null) {
  etat.dialogueReunion = null;
  const espace = espaceDesReunions();
  if (!espace) return;
  const chemin = await essayer(() => api.creerNoteReunion(espace, evenement));
  if (chemin === undefined) return;
  if (espace !== etat.espaceActif) await changerEspace(espace);
  deplier(dossierParent(chemin));
  await rafraichirArbre();
  await ouvrirNote(espace, chemin);
  await tick();
  // Le curseur attend sous « Notes », prêt pour la prise de notes.
  const lignes = (etat.actif !== null ? pont.texte(etat.actif) : null)?.split("\n") ?? [];
  const notes = lignes.findIndex((l) => /^##\s+Notes\s*$/.test(l));
  if (notes >= 0) pont.allerALigne(notes + 2);
}

// --- Navigation : palette, recherche, journal ---

/** Ouvre une note de n'importe quel espace, la montre dans l'arborescence et place le curseur. */
export async function ouvrirA(espace: string, chemin: string, ligne?: number) {
  if (espace !== etat.espaceActif) await changerEspace(espace);
  deplier(dossierParent(chemin));
  await ouvrirNote(espace, chemin);
  if (ligne === undefined) return;
  await tick();
  pont.allerALigne(ligne);
}

// --- Onglets rouverts au lancement ---

/** Rouvre les onglets de la dernière séance ; une note disparue depuis est passée sans bruit. */
async function rouvrirOnglets() {
  let garde: { onglets?: unknown; actif?: unknown };
  try {
    garde = JSON.parse(localStorage.getItem(CLE_ONGLETS) ?? "{}") ?? {};
  } catch {
    return;
  }
  const lieux = lireLieux(JSON.stringify(garde.onglets ?? [])).slice(0, 30);
  const actif = typeof garde.actif === "number" ? garde.actif : -1;
  let aActiver: number | null = null;
  for (const [rang, lieu] of lieux.entries()) {
    if (!etat.espaces.some((e) => e.id === lieu.espace)) continue;
    if (etat.onglets.some((o) => o.espace === lieu.espace && o.chemin === lieu.chemin)) continue;
    try {
      const contenu = await api.lireNote(lieu.espace, lieu.chemin);
      const id = ++compteur;
      etat.onglets.push({ id, espace: lieu.espace, chemin: lieu.chemin, contenu, modifie: false });
      if (rang === actif) aActiver = id;
    } catch {
      // Note supprimée, renommée ailleurs ou espace verrouillé : l'onglet n'est pas rouvert.
    }
  }
  if (etat.actif === null) etat.actif = aActiver ?? etat.onglets.at(-1)?.id ?? null;
}

$effect.root(() => {
  $effect(() => {
    const onglets = etat.onglets.map((o) => ({ espace: o.espace, chemin: o.chemin }));
    const actif = etat.onglets.findIndex((o) => o.id === etat.actif);
    // Avant la fin du lancement, la liste est encore vide : elle n'écrase pas celle gardée.
    if (etat.pret) localStorage.setItem(CLE_ONGLETS, JSON.stringify({ onglets, actif }));
  });
});

/** Passe à l'onglet voisin (`pas` = 1 ou -1), en boucle. */
export function ongletVoisin(pas: -1 | 1) {
  const n = etat.onglets.length;
  if (n === 0) return;
  const i = etat.onglets.findIndex((o) => o.id === etat.actif);
  etat.actif = etat.onglets[(Math.max(i, 0) + pas + n) % n].id;
  etat.vue = "notes";
}

/** Passe à l'onglet de rang donné (à partir de 1) ; 9 désigne le dernier. */
export function ongletNumero(numero: number) {
  const onglet = numero >= 9 ? etat.onglets.at(-1) : etat.onglets[numero - 1];
  if (!onglet) return;
  etat.actif = onglet.id;
  etat.vue = "notes";
}

/** Change la largeur de la barre latérale ; `retenir` la garde pour les prochains lancements. */
export function largeurBarre(largeur: number, retenir = false) {
  etat.largeurBarre = borneLargeur(largeur, window.innerWidth);
  if (retenir) localStorage.setItem(CLE_LARGEUR, String(etat.largeurBarre));
}

function basculerBarreLaterale() {
  etat.barreLaterale = !etat.barreLaterale;
  localStorage.setItem(CLE_BARRE, etat.barreLaterale ? "oui" : "non");
}

// --- Parcours des notes visitées ---

const parcours = new Parcours();

// Chaque note affichée entre dans le parcours et dans les notes récentes.
$effect.root(() => {
  $effect(() => {
    const onglet = ongletActif();
    if (!onglet) return;
    const lieu = { espace: onglet.espace, chemin: onglet.chemin };
    parcours.visiter(lieu);
    // La liste est lue sans en dépendre : l'effet ne doit pas se relancer parce qu'il vient de l'écrire.
    untrack(() => {
      // Déjà en tête : rien à écrire.
      const tete = etat.recents[0];
      if (tete && tete.espace === lieu.espace && tete.chemin === lieu.chemin) return;
      const recents = ajouterRecent($state.snapshot(etat.recents), lieu);
      etat.recents = recents;
      localStorage.setItem(CLE_RECENTS, JSON.stringify(recents));
    });
  });
});

/** Revient à la note précédente du parcours (`pas` = -1) ou repart en avant (+1). */
async function parcourir(pas: -1 | 1) {
  const lieu = parcours.aller(pas, (l) => annuaire(l.espace).chemins.includes(l.chemin));
  if (lieu) await ouvrirA(lieu.espace, lieu.chemin);
}

/**
 * Note du journal de l'espace affiché, créée au besoin ; le curseur va à la fin.
 * Sans `date` (AAAA-MM-JJ), c'est la note du jour.
 */
export async function journal(date: string | null = null) {
  const espace = etat.espaceActif;
  if (!espace) return;
  const chemin = await essayer(() => api.ouvrirJournal(espace, date));
  if (chemin === undefined) return;
  await rafraichirArbre();
  await ouvrirA(espace, chemin, Number.MAX_SAFE_INTEGER);
}

/** Suit un lien `[[cible]]` écrit dans la note `depuis`. Une note qui n'existe pas encore est créée à côté. */
export async function ouvrirLienInterne(espaceSource: string, source: string, cibleEcrite: string) {
  const { espace, depuis, cible } = viser(espaceSource, source, cibleEcrite);
  const trouvee = annuaire(espace).resoudre(cible, depuis);
  if (trouvee) {
    await ouvrirA(espace, trouvee);
    return;
  }
  const nom = cible.slice(cible.lastIndexOf("/") + 1).replace(/[:\\]/g, " ").trim();
  if (nom === "") return;
  const chemin = await essayer(() => api.creerNote(espace, dossierParent(depuis), nom));
  if (chemin === undefined) return;
  if (espace === etat.espaceActif) await rafraichirArbre();
  await ouvrirA(espace, chemin, Number.MAX_SAFE_INTEGER);
}

export function ouvrirTag(tag: string) {
  etat.tag = tag;
  etat.vue = "tags";
}

export function basculerRetroliens() {
  etat.panneauRetroliens = !etat.panneauRetroliens;
  localStorage.setItem(CLE_RETROLIENS, etat.panneauRetroliens ? "oui" : "non");
}

export function ouvrirPalette(mode: ModePalette = { genre: "tout" }) {
  etat.recherche = false;
  etat.modePalette = mode;
  etat.palette = true;
}

/** Ouvre le fichier d'un modèle pour le modifier ; il est créé dans l'espace s'il n'y est pas encore. */
export async function ouvrirModele(nom: string, garder = true) {
  const espace = etat.espaceActif;
  if (!espace) return;
  const fichier = await essayer(() => api.preparerModele(espace, nom));
  if (fichier === undefined) return;
  await rafraichirArbre();
  // Le modèle s'ouvre là où il est rangé, qui peut être un autre espace.
  await ouvrirNote(fichier.espace ?? espace, fichier.chemin, garder);
}

/**
 * Ouvre un modèle dans un onglet, sans créer de note. Un modèle fourni n'a pas de fichier :
 * il est d'abord copié dans l'espace, et s'ouvre alors comme les autres.
 */
export async function voirModele(modele: api.Modele) {
  const espace = etat.espaceActif;
  if (!espace) return;
  if (modele.chemin) await ouvrirNote(modele.espace ?? espace, modele.chemin);
  else await ouvrirModele(modele.nom, false);
}

/** Renomme un modèle ; son onglet ouvert suit. Renvoie faux si le nom est refusé. */
export async function renommerModele(modele: api.Modele, saisie: string) {
  etat.modeleEdite = null;
  const espace = etat.espaceActif;
  const nouveau = saisie.trim();
  if (!espace || !modele.chemin || nouveau === "" || nouveau === modele.nom) return;
  await enregistrerTout();
  const lieu = await essayer(() => api.renommerModele(espace, modele.nom, nouveau));
  if (lieu === undefined) return;
  suivreDeplacement(modele.espace ?? espace, modele.chemin, lieu.chemin);
  await rafraichirArbre();
}

export async function supprimerModele(modele: api.Modele) {
  if (!modele.chemin) return;
  const noeud = { nom: `${modele.nom}.md`, chemin: modele.chemin, dossier: false, enfants: [] };
  await supprimer(noeud, "modele", modele.espace ?? etat.espaceActif);
  await rafraichirArbre();
}

export function basculerSectionFavoris() {
  etat.sectionFavoris = !etat.sectionFavoris;
  localStorage.setItem(CLE_FAVORIS, etat.sectionFavoris ? "oui" : "non");
}

export function basculerSectionModeles() {
  etat.sectionModeles = !etat.sectionModeles;
  localStorage.setItem(CLE_MODELES, etat.sectionModeles ? "oui" : "non");
}

/** Menu d'un modèle de la barre latérale. */
export function menuModele(x: number, y: number, modele: api.Modele) {
  ouvrirMenu(x, y, [
    { libelle: tr("Nouvelle note depuis ce modèle"), action: () => void nouvelleNote(etat.dossierCourant, modele.nom) },
    { libelle: tr("Ouvrir le modèle"), action: () => void voirModele(modele) },
    ...(modele.chemin && !modele.fourni ? [{ libelle: tr("Renommer"), action: () => (etat.modeleEdite = modele.nom), separateur: true }] : []),
    ...(modele.chemin
      ? [
          {
            libelle: modele.fourni ? tr("Revenir au modèle fourni") : tr("Mettre à la corbeille"),
            action: () => void supprimerModele(modele),
            separateur: modele.fourni,
          },
        ]
      : []),
  ]);
}

/** Menu « nouvelle note » : un modèle au choix, pour une note créée dans ce dossier. */
export function menuNouvelleNote(x: number, y: number, dossier: string = etat.dossierCourant) {
  ouvrirMenu(x, y, [
    ...etat.modeles.map((m) => ({ libelle: m.nom.charAt(0).toUpperCase() + m.nom.slice(1), action: () => void nouvelleNote(dossier, m.nom) })),
    { libelle: "Nouveau modèle...", action: () => ouvrirPalette({ genre: "modeles" }), separateur: true },
  ]);
}

/** Transforme en lien la citation de la note active relevée dans une autre note. */
export async function lierMention(mention: api.Mention) {
  const onglet = ongletActif();
  if (!onglet) return;
  // La note qui cite est peut-être ouverte : ce qui y est saisi est d'abord écrit sur le disque.
  await enregistrerTout();
  await essayer(() => api.lierMention(onglet.espace, mention.chemin, mention, onglet.chemin));
  etat.mentions = etat.mentions.filter((m) => m.chemin !== mention.chemin || m.ligne !== mention.ligne);
}

export async function associerModele(dossier: string, modele: string | null) {
  const espace = etat.espaceActif;
  if (espace) await essayer(() => api.associerModele(espace, dossier, modele));
}

/** Crée une note au titre donné dans le dossier courant et l'ouvre. */
export async function creerNoteNommee(nom: string) {
  const espace = etat.espaceActif;
  if (!espace || nom.trim() === "") return;
  const dossier = etat.dossierCourant;
  const chemin = await essayer(() => api.creerNote(espace, dossier, nom.trim()));
  if (chemin === undefined) return;
  await rafraichirArbre();
  await ouvrirA(espace, chemin, Number.MAX_SAFE_INTEGER);
}

// --- Menus contextuels ---

export function ouvrirMenu(x: number, y: number, entrees: EntreeMenu[]) {
  etat.menu = entrees.length > 0 ? { x, y, entrees } : null;
}

/** Menu du sélecteur d'espace : changer d'espace, en ajouter un, retirer le courant. */
export function menuEspaces(x: number, y: number) {
  ouvrirMenu(x, y, [
    ...etat.espaces.map((espace) => ({
      libelle: espace.nom,
      coche: espace.id === etat.espaceActif,
      action: () => void changerEspace(espace.id),
    })),
    { libelle: tr("Ajouter un espace..."), action: () => (etat.dialogueEspace = true), separateur: true },
    { libelle: tr("Importer un coffre Obsidian..."), action: () => (etat.dialogueObsidian = true) },
    { libelle: tr("Dépôt distant..."), action: () => crochets.menu("depot-distant") },
    { libelle: tr("Chiffrement de l'espace..."), action: () => crochets.menu("chiffrement") },
    { libelle: tr("Nom et icône de l'espace..."), action: () => (etat.dialogueRenommerEspace = true) },
    { libelle: tr("Retirer cet espace de Carnet"), action: () => void retirerEspaceActif() },
  ]);
}

/** Menu de l'arborescence : `null` pour le fond de la barre latérale. */
export function menuArbre(x: number, y: number, noeud: api.Noeud | null) {
  if (!noeud) {
    ouvrirMenu(x, y, [
      { libelle: tr("Nouvelle note"), action: () => void nouvelleNote("") },
      { libelle: tr("Nouvelle note depuis un modèle..."), action: () => setTimeout(() => menuNouvelleNote(x, y, "")) },
      { libelle: tr("Nouveau dossier"), action: () => void nouveauDossier("") },
      { libelle: tr("Ranger par ordre alphabétique"), action: () => void ordreAlphabetique(""), separateur: true },
    ]);
    return;
  }
  const communes: EntreeMenu[] = [
    { libelle: tr("Renommer"), action: () => (etat.edition = noeud.chemin), separateur: true },
    { libelle: tr("Mettre à la corbeille"), action: () => void supprimer(noeud) },
  ];
  const propres: EntreeMenu[] = noeud.dossier
    ? [
        { libelle: tr("Nouvelle note ici"), action: () => void nouvelleNote(noeud.chemin) },
        { libelle: tr("Nouvelle note depuis un modèle..."), action: () => setTimeout(() => menuNouvelleNote(x, y, noeud.chemin)) },
        { libelle: tr("Nouveau dossier ici"), action: () => void nouveauDossier(noeud.chemin) },
        {
          libelle: tr("Modèle par défaut..."),
          action: () => ouvrirPalette({ genre: "modele-dossier", dossier: noeud.chemin }),
        },
        { libelle: tr("Ranger par ordre alphabétique"), action: () => void ordreAlphabetique(noeud.chemin) },
      ]
    : [
        { libelle: tr("Ouvrir"), action: () => etat.espaceActif && void ouvrirNote(etat.espaceActif, noeud.chemin) },
        {
          libelle: etat.favoris.includes(noeud.chemin) ? tr("Retirer des favoris") : tr("Ajouter aux favoris"),
          action: () => etat.espaceActif && void basculerFavori(etat.espaceActif, noeud.chemin),
        },
      ];
  ouvrirMenu(x, y, [...propres, ...communes]);
}

// --- Arborescence ---

export function basculerDossier(chemin: string) {
  const cle = cleDossier(chemin);
  etat.deplies[cle] = !etat.deplies[cle];
}

function deplier(dossier: string) {
  let courant = dossier;
  while (courant !== "") {
    etat.deplies[cleDossier(courant)] = true;
    courant = dossierParent(courant);
  }
}

export async function nouvelleNote(dossier: string = etat.dossierCourant, modele: string | null = null) {
  const espace = etat.espaceActif;
  if (!espace) return;
  const chemin = await essayer(() => api.creerNote(espace, dossier, tr("Sans titre"), modele));
  if (chemin === undefined) return;
  fraiches.add(`${espace}:${chemin}`);
  deplier(dossier);
  await rafraichirArbre();
  await ouvrirNote(espace, chemin, true);
  etat.edition = chemin;
}

export async function nouveauDossier(dossier: string = etat.dossierCourant) {
  const espace = etat.espaceActif;
  if (!espace) return;
  const chemin = await essayer(() => api.creerDossier(espace, dossier, tr("Nouveau dossier")));
  if (chemin === undefined) return;
  deplier(dossier);
  await rafraichirArbre();
  etat.edition = chemin;
}

/** Répercute un renommage ou un déplacement sur les onglets et les dossiers dépliés. */
function suivreDeplacement(espace: string, ancien: string, nouveau: string) {
  for (const onglet of etat.onglets) {
    if (onglet.espace !== espace) continue;
    const chemin = remplacerPrefixe(onglet.chemin, ancien, nouveau);
    if (chemin !== null) onglet.chemin = chemin;
  }
  for (const cle of Object.keys(etat.deplies)) {
    if (!cle.startsWith(espace + ":")) continue;
    const chemin = remplacerPrefixe(cle.slice(espace.length + 1), ancien, nouveau);
    if (chemin !== null) {
      etat.deplies[`${espace}:${chemin}`] = etat.deplies[cle];
      delete etat.deplies[cle];
    }
  }
  const courant = espace === etat.espaceActif ? remplacerPrefixe(etat.dossierCourant, ancien, nouveau) : null;
  if (courant !== null) etat.dossierCourant = courant;
}

export async function renommer(noeud: api.Noeud, saisie: string) {
  etat.edition = null;
  if (etat.espaceActif) await renommerChemin(etat.espaceActif, noeud.chemin, saisie);
}

/** Renomme une note ou un dossier de l'espace ; les liens et les onglets suivent. */
export async function renommerChemin(espace: string, chemin: string, saisie: string) {
  const noeud = { chemin, nom: chemin.slice(chemin.lastIndexOf("/") + 1) };
  const nom = saisie.trim();
  if (nom === "" || nom === titre(noeud.nom)) return;
  await enregistrerTout();
  const nouveau = await essayer(() => api.renommer(espace, noeud.chemin, nom));
  if (nouveau === undefined) return;
  suivreDeplacement(espace, noeud.chemin, nouveau);
  // Une note tout juste créée depuis un modèle porte son nom provisoire en titre : il suit.
  if (fraiches.delete(`${espace}:${noeud.chemin}`)) {
    const onglet = etat.onglets.find((o) => o.espace === espace && o.chemin === nouveau);
    const texte = onglet ? pont.texte(onglet.id) : null;
    const provisoire = `# ${titre(noeud.nom)}`;
    if (onglet && texte !== null && texte.split("\n").includes(provisoire)) {
      const lignes = texte.split("\n");
      lignes[lignes.indexOf(provisoire)] = `# ${titre(nouveau.slice(nouveau.lastIndexOf("/") + 1))}`;
      pont.remplacer(onglet.id, lignes.join("\n"));
      marquerModifie(onglet.id);
    }
  }
  await rafraichirArbre();
}

export async function deplacer(chemin: string, destination: string) {
  const espace = etat.espaceActif;
  if (!espace) return;
  if (dossierParent(chemin) === destination) return;
  if (destination === chemin || estDansDossier(destination, chemin)) return;
  await enregistrerTout();
  const nouveau = await essayer(() => api.deplacer(espace, chemin, destination));
  if (nouveau === undefined) return;
  suivreDeplacement(espace, chemin, nouveau);
  deplier(destination);
  await rafraichirArbre();
}

/** Place `chemin` juste avant ou juste après `cible`, dans le dossier de `cible`. */
export async function ranger(chemin: string, cible: string, apres: boolean) {
  const espace = etat.espaceActif;
  if (!espace || chemin === cible || estDansDossier(cible, chemin)) return;
  if (dossierParent(chemin) !== dossierParent(cible)) await enregistrerTout();
  const nouveau = await essayer(() => api.ranger(espace, chemin, cible, apres));
  if (nouveau === undefined) return;
  if (nouveau !== chemin) suivreDeplacement(espace, chemin, nouveau);
  await rafraichirArbre();
}

/** Rend au dossier (vide pour la racine) son ordre habituel. */
export async function ordreAlphabetique(dossier: string) {
  const espace = etat.espaceActif;
  if (!espace) return;
  if ((await essayer(() => api.ordreAlphabetique(espace, dossier))) === undefined) return;
  await rafraichirArbre();
}

export async function supprimer(noeud: api.Noeud, genre: "note" | "modele" = "note", espace = etat.espaceActif) {
  if (!espace) return;
  const accord = await ask(
    noeud.dossier
      ? tr("Mettre le dossier « {0} » et son contenu à la corbeille ?", noeud.nom)
      : genre === "modele"
        ? tr("Mettre le modèle « {0} » à la corbeille ?", titre(noeud.nom))
        : tr("Mettre la note « {0} » à la corbeille ?", titre(noeud.nom)),
    { title: tr("Mettre à la corbeille"), kind: "warning", okLabel: tr("Mettre à la corbeille"), cancelLabel: tr("Annuler") },
  );
  if (!accord) return;
  // Les onglets concernés sont fermés sans sauvegarde, une fois les écritures en cours terminées,
  // pour qu'aucune écriture tardive ne recrée le fichier.
  const concernes = etat.onglets.filter(
    (o) => o.espace === espace && remplacerPrefixe(o.chemin, noeud.chemin, "") !== null,
  );
  for (const o of concernes) {
    const enCours = ecritures.get(o.id);
    retirerOnglet(o.id);
    await enCours;
    ecritures.delete(o.id);
  }
  await essayer(() => api.supprimer(espace, noeud.chemin));
  if (genre === "modele") return;
  if (remplacerPrefixe(etat.dossierCourant, noeud.chemin, "") !== null) etat.dossierCourant = "";
  await rafraichirArbre();
  // Une note supprimée ne doit pas rester lisible par son lien : son partage s'arrête avec elle.
  const partages = await api.etatPartage(espace, null).then((e) => e.partages, () => []);
  const bilan = await arreterPartages(partagesOrphelins(partages, noeud.chemin), (chemin) =>
    api.arreterPartage(espace, chemin),
  );
  if (bilan) informer(bilan);
}

// --- Modifications faites hors de Carnet ---

async function surModifications(modifications: api.Modification[]) {
  void rafraichirNotes();
  for (const { espace, chemins } of modifications) {
    crochets.modification(espace);
    if (espace === etat.espaceActif) void rafraichirArbre();
    for (const onglet of etat.onglets) {
      if (onglet.espace !== espace || onglet.modifie || !chemins.includes(onglet.chemin)) continue;
      let texte: string;
      try {
        texte = await api.lireNote(espace, onglet.chemin);
      } catch {
        continue; // fichier supprimé ou renommé ailleurs : l'onglet garde son contenu
      }
      if (!onglet.modifie && texte !== onglet.contenu && pont.texte(onglet.id) === onglet.contenu) {
        onglet.contenu = texte;
        pont.remplacer(onglet.id, texte);
      }
    }
  }
}

/** Exécute une commande par son identifiant de menu. */
export function commande(identifiant: string) {
  surMenu(identifiant);
}

/** Ce que fait chaque commande des menus et de la palette. */
const COMMANDES: Record<string, () => void> = {
  "nouvelle-note": () => void nouvelleNote(),
  "nouveau-dossier": () => void nouveauDossier(),
  enregistrer: () => void enregistrerTout(),
  "inserer-tableau": () => {
    if (etat.actif !== null) etat.dialogueTableau = true;
  },
  "inserer-repliable": () => {
    if (etat.actif !== null) pont.insererBloc(blocRepliable(tr("Titre du bloc"), tr("Texte du bloc")));
  },
  "fermer-onglet": () => {
    if (etat.actif !== null) void fermerOnglet(etat.actif);
  },
  "note-reunion": () => void noteReunion(),
  "actions-ouvertes": () => {
    etat.vue = etat.vue === "actions" ? "notes" : "actions";
  },
  "note-modele": () => ouvrirPalette({ genre: "depuis-modele" }),
  tags: () => {
    etat.vue = etat.vue === "tags" ? "notes" : "tags";
  },
  retroliens: () => basculerRetroliens(),
  rechercher: () => {
    etat.recherche = true;
  },
  journal: () => void journal(),
  "journal-date": () => {
    if (etat.espaceActif) etat.dialogueJournal = true;
  },
  "compte-rendu": () => {
    if (etat.actif !== null) etat.dialogueCompteRendu = true;
  },
  reglages: () => {
    etat.dialogueReglages = true;
  },
  raccourcis: () => {
    etat.dialogueRaccourcis = true;
  },
  "mise-a-jour": () => void chercherMiseAJour(true),
  "espace-exemple": () => void ouvrirEspaceExemple(),
  "volet-lateral": () => basculerBarreLaterale(),
  plan: () => {
    if (etat.actif === null) return;
    etat.vue = "notes";
    ouvrirPalette({ genre: "plan" });
  },
  "chercher-note": () => {
    if (etat.actif !== null && etat.vue === "notes") setTimeout(() => pont.chercher());
  },
  "renommer-note": () => {
    if (etat.actif === null) return;
    etat.vue = "notes";
    etat.renommage = true;
  },
  favori: () => {
    const onglet = ongletActif();
    if (onglet) void basculerFavori(onglet.espace, onglet.chemin);
  },
  "note-precedente": () => void parcourir(-1),
  "note-suivante": () => void parcourir(1),
  historique: () => {
    if (etat.actif !== null) etat.dialogueHistorique = true;
  },
  partager: () => {
    etat.dialoguePartage = true;
  },
};

/** Commandes qui portent leur réglage dans leur nom : « format-gras », « exporter-pdf »... */
const FAMILLES: [string, (suite: string) => void][] = [
  [
    "diagramme-",
    (nom) => {
      if (etat.actif !== null) pont.insererBloc(blocMermaid(nom as NomModele));
    },
  ],
  ["format-", (genre) => pont.formater(genre)],
  [
    "pli-",
    (genre) => {
      if (etat.actif !== null && etat.vue === "notes") pont.plier(genre);
    },
  ],
  ["langue-", (reglage) => void changerLangue(reglage as ReglageLangue)],
  ["exporter-", (format) => void import("./exports").then((m) => m.exporterNote(format as "html" | "pdf" | "md"))],
];

function surMenu(identifiant: string) {
  // Une commande du menu remplace la palette restée ouverte, au lieu de s'empiler dessus.
  const paletteOuverte = etat.palette;
  etat.palette = false;
  if (identifiant === "palette") {
    if (!paletteOuverte) ouvrirPalette();
    return;
  }
  const famille = FAMILLES.find(([prefixe]) => identifiant.startsWith(prefixe));
  if (famille) return famille[1](identifiant.slice(famille[0].length));
  (COMMANDES[identifiant] ?? (() => crochets.menu(identifiant)))();
}

export async function initialiser() {
  const config = await essayer(() => api.lireConfig());
  if (config) appliquerConfig(config);
  await rapprocherEspaces();
  await Promise.all([rafraichirArbre(), rouvrirOnglets()]);
  etat.pret = true;

  await listen<api.Modification[]>("fichiers-modifies", (e) => void surModifications(e.payload));
  await listen<string>("menu", (e) => surMenu(e.payload));
  // L'index est construit en arrière-plan au lancement.
  await listen("index-pret", () => void rafraichirNotes());
  void rafraichirNotes();
  if (etat.verifierVersions) void chercherMiseAJour();
}
