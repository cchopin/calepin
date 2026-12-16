import { getCurrentWindow } from "@tauri-apps/api/window";
import { tick } from "svelte";
import * as api from "./api";
import { nomDeBase, titre } from "./chemins";
import { crochets, enregistrerTout, etat, informer, ouvrirNote, pont, rapprocherEspaces } from "./etat.svelte";
import { titreDocument } from "./export";
import { preparerPartage } from "./partage-note";
import { actualiserPartages } from "./partage-auto";
import { aEnvoyer, suiviVide, type Suivi } from "./synchro";

export const synchro = $state({
  /** Suivi de chaque espace, par identifiant. */
  suivis: {} as Record<string, Suivi>,
  /** Espace dont le dialogue de conflits est ouvert. */
  conflits: null as string | null,
  /** Espace dont le dialogue des secrets est ouvert. */
  secrets: null as string | null,
  dialogueDistant: false,
  /** Espace dont le dialogue de chiffrement est ouvert. */
  chiffrement: null as string | null,
  /** Vrai pendant l'enregistrement et l'envoi qui précèdent la fermeture. */
  fermeture: false,
});

const DELAI_FERMETURE = 20_000;
const DELAI_RAFRAICHISSEMENT = 1500;
/** Pause après laquelle l'état de l'espace entre dans son historique local, sans envoi. */
const DELAI_VERSION = 60_000;

const minuteries = new Map<string, ReturnType<typeof setTimeout>>();
const rafraichissements = new Map<string, ReturnType<typeof setTimeout>>();
const versions = new Map<string, ReturnType<typeof setTimeout>>();

const texteErreur = (e: unknown) => (typeof e === "string" ? e : e instanceof Error ? e.message : String(e));

function suivi(espace: string): Suivi {
  synchro.suivis[espace] ??= suiviVide();
  return synchro.suivis[espace];
}

/** Répercute le résultat d'une synchronisation ; `ouvrir` montre le dialogue utile s'il y a lieu. */
export function appliquerBilan(espace: string, bilan: api.Bilan, ouvrir: boolean) {
  const s = suivi(espace);
  s.etat = bilan.etat;
  s.erreur = null;
  s.secrets = bilan.secrets;
  if (!ouvrir) return;
  if (bilan.issue === "conflit") synchro.conflits = espace;
  else if (bilan.issue === "secrets") synchro.secrets = espace;
  else if (bilan.issue === "verrouille") synchro.chiffrement = espace;
}

export function signalerErreur(espace: string, e: unknown) {
  suivi(espace).erreur = texteErreur(e);
}

const problemesDePartage = new Set<string>();

/** Les liens des notes partagées suivent la note : ils sont republiés avant chaque synchronisation. */
const mettreAJourLesLiens = (espace: string) =>
  actualiserPartages(
    espace,
    {
      lister: api.notesPartagees,
      lire: api.lireNote,
      preparer: async (espaceNote, brut, chemin) => {
        const note = await preparerPartage(espaceNote, chemin, brut);
        return { titre: titreDocument(brut, titre(nomDeBase(chemin))), contenu: note.texte, images: note.images };
      },
      actualiser: api.actualiserPartage,
      signaler: informer,
    },
    problemesDePartage,
  );

/** Commit, récupération et envoi d'un espace. `manuel` : demandé par l'utilisateur. */
export async function synchroniser(espace: string, manuel = false): Promise<void> {
  const s = suivi(espace);
  if (s.enCours) return;
  clearTimeout(minuteries.get(espace));
  minuteries.delete(espace);
  s.enCours = true;
  try {
    await enregistrerTout();
    // Avant le commit : la liste des partages, datée, part dans la même synchronisation.
    await mettreAJourLesLiens(espace);
    appliquerBilan(espace, await api.synchroniser(espace), manuel);
    // La synchronisation peut avoir apporté des espaces créés ou renommés sur un autre Mac.
    void rapprocherEspaces();
  } catch (e) {
    s.erreur = texteErreur(e);
    // Nouvel essai après le délai habituel, par exemple au retour du réseau.
    planifier(espace);
  } finally {
    s.enCours = false;
  }
}

function planifier(espace: string) {
  clearTimeout(minuteries.get(espace));
  const delai = Math.max(1, etat.inactiviteMinutes) * 60_000;
  minuteries.set(espace, setTimeout(() => void synchroniser(espace), delai));
}

/**
 * Enregistre une version locale après une pause : l'historique d'une note garde ainsi des
 * étapes rapprochées, même entre deux synchronisations. Rien n'est envoyé.
 */
function versionBientot(espace: string) {
  clearTimeout(versions.get(espace));
  versions.set(
    espace,
    setTimeout(async () => {
      versions.delete(espace);
      const s = suivi(espace);
      if (s.enCours) return;
      try {
        await enregistrerTout();
        await api.enregistrerVersion(espace);
        const lu = await api.etatSynchro(espace);
        if (!s.enCours) s.etat = lu;
      } catch {
        // La prochaine synchronisation enregistrera ces modifications.
      }
    }, DELAI_VERSION),
  );
}

/** Relit l'état du dépôt peu après une modification, pour tenir l'indicateur à jour. */
function rafraichirBientot(espace: string) {
  clearTimeout(rafraichissements.get(espace));
  rafraichissements.set(
    espace,
    setTimeout(async () => {
      const s = suivi(espace);
      if (s.enCours) return;
      try {
        const lu = await api.etatSynchro(espace);
        if (!s.enCours) s.etat = lu;
      } catch {
        // L'état sera relu à la prochaine synchronisation.
      }
    }, DELAI_RAFRAICHISSEMENT),
  );
}

/** Espace qui vient d'être rempli : son état s'affiche, et il part après le délai habituel. */
export function suivreNouvelEspace(espace: string) {
  rafraichirBientot(espace);
  planifier(espace);
}

/** Clic sur l'indicateur : ouvre ce qui demande une décision, sinon synchronise. */
export function agir(espace: string) {
  const s = suivi(espace);
  if (s.etat?.chiffrement === "verrouille") synchro.chiffrement = espace;
  else if (s.etat?.conflit) synchro.conflits = espace;
  else if (s.secrets.length > 0) synchro.secrets = espace;
  else void synchroniser(espace, true);
}

export async function ouvrirSecret(espace: string, chemin: string, ligne: number) {
  synchro.secrets = null;
  await ouvrirNote(espace, chemin);
  await tick();
  pont.allerALigne(ligne);
}

// --- Fermeture ---

let depart = false;

/** Enregistre et envoie ce qui est en attente, puis quitte. Une seconde demande quitte sans attendre. */
export async function quitter() {
  if (depart) {
    await api.quitter();
    return;
  }
  depart = true;
  synchro.fermeture = true;
  try {
    await enregistrerTout();
    const envoi = Promise.all(
      etat.espaces.map(async (espace) => {
        try {
          if (aEnvoyer(await api.etatSynchro(espace.id))) await api.synchroniser(espace.id);
        } catch {
          // Hors ligne ou dépôt indisponible : l'envoi se fera au prochain lancement.
        }
      }),
    );
    await Promise.race([envoi, new Promise((fin) => setTimeout(fin, DELAI_FERMETURE))]);
  } finally {
    await api.quitter();
  }
}

/**
 * Fermeture de la fenêtre quand Carnet reste dans la barre de menus : la fenêtre se cache,
 * puis ce qui est en attente est enregistré et envoyé.
 */
async function masquer() {
  await api.masquerFenetre();
  await enregistrerTout();
  for (const espace of [...etat.espaces]) {
    try {
      if (aEnvoyer(await api.etatSynchro(espace.id))) await synchroniser(espace.id, false);
    } catch {
      // Hors ligne ou dépôt indisponible : l'envoi se fera à la prochaine synchronisation.
    }
  }
}

// --- Démarrage ---

/** À appeler une fois l'application prête : branche les déclencheurs et synchronise chaque espace. */
export async function demarrer() {
  crochets.modification = (espace) => {
    planifier(espace);
    rafraichirBientot(espace);
    versionBientot(espace);
  };
  crochets.menu = (identifiant) => {
    const actif = etat.espaceActif;
    if (identifiant === "quitter") void quitter();
    else if (identifiant === "synchroniser" && actif) void synchroniser(actif, true);
    else if (identifiant === "depot-distant" && actif) synchro.dialogueDistant = true;
    else if (identifiant === "chiffrement" && actif) synchro.chiffrement = actif;
  };
  await getCurrentWindow().onCloseRequested((evenement) => {
    evenement.preventDefault();
    if (etat.lancementSession) void masquer();
    else void quitter();
  });

  for (const espace of [...etat.espaces]) {
    // Les dialogues ne s'ouvrent d'eux-mêmes que pour l'espace affiché.
    await synchroniser(espace.id, espace.id === etat.espaceActif);
  }
}
