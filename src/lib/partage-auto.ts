import { tr } from "./langue";
/** Mise à jour automatique des liens de partage, à chaque synchronisation de l'espace. */

export type Actualisation = "non_partagee" | "inchangee" | "sans_token" | "publiee" | "disparue";

export interface Outils {
  /** Chemins des notes partagées de l'espace. */
  lister(espace: string): Promise<string[]>;
  lire(espace: string, chemin: string): Promise<string>;
  /** Ce que le lien doit montrer pour ce texte de note. */
  preparer(espace: string, brut: string, chemin: string): Promise<{ titre: string; contenu: string; images: string[] }>;
  actualiser(espace: string, chemin: string, titre: string, contenu: string, images: string[]): Promise<Actualisation>;
  signaler(message: string): void;
}

const texte = (e: unknown) => (typeof e === "string" ? e : e instanceof Error ? e.message : String(e));
const nom = (chemin: string) => (chemin.split("/").pop() ?? chemin).replace(/\.md$/i, "");

/**
 * Republie les notes partagées dont le texte a changé. N'échoue jamais : une synchronisation
 * ne doit pas dépendre d'un lien. `dejaDit` évite de répéter le même problème à chaque passage.
 * Renvoie le nombre de liens mis à jour.
 */
export async function actualiserPartages(espace: string, outils: Outils, dejaDit: Set<string>): Promise<number> {
  let chemins: string[];
  try {
    chemins = await outils.lister(espace);
  } catch {
    return 0;
  }
  let publiees = 0;
  for (const chemin of chemins) {
    let brut: string;
    try {
      brut = await outils.lire(espace, chemin);
    } catch {
      // Note supprimée : son lien reste listé dans le dialogue de partage.
      continue;
    }
    const cle = `${espace}\n${chemin}\n`;
    let probleme: string | null = null;
    try {
      const { titre, contenu, images } = await outils.preparer(espace, brut, chemin);
      const issue = await outils.actualiser(espace, chemin, titre, contenu, images);
      if (issue === "publiee") publiees += 1;
      if (issue === "disparue") {
        probleme = tr("Le lien de « {0} » n'existe plus sur GitHub : recréez-le ou arrêtez le partage depuis le bouton « Partagée ».", nom(chemin));
      }
    } catch (e) {
      probleme = tr("Le lien de « {0} » n'a pas été mis à jour : {1}", nom(chemin), texte(e));
    }
    for (const dit of [...dejaDit]) if (dit.startsWith(cle) && dit !== cle + probleme) dejaDit.delete(dit);
    if (probleme && !dejaDit.has(cle + probleme)) {
      dejaDit.add(cle + probleme);
      outils.signaler(probleme);
    }
  }
  return publiees;
}

/**
 * Arrête le partage de notes qui viennent d'être supprimées. Renvoie la phrase à montrer,
 * ou `null` si aucune n'était partagée. Un lien qui n'a pas pu être arrêté est signalé :
 * il reste listé dans le dialogue de partage.
 */
export async function arreterPartages(chemins: string[], arreter: (chemin: string) => Promise<void>): Promise<string | null> {
  if (chemins.length === 0) return null;
  let restants = 0;
  let cause = "";
  for (const chemin of chemins) {
    try {
      await arreter(chemin);
    } catch (e) {
      restants += 1;
      cause ||= texte(e);
    }
  }
  if (restants === 0) {
    return chemins.length === 1
      ? tr("Cette note était partagée : son lien est supprimé.")
      : tr("{0} notes supprimées étaient partagées : leurs liens sont supprimés.", chemins.length);
  }
  const suite = tr("Arrêtez-le depuis Fichier, Partager par un lien ({0}).", cause);
  const suites = tr("Arrêtez-les depuis Fichier, Partager par un lien ({0}).", cause);
  if (chemins.length === 1) return tr("Cette note était partagée et son lien est toujours en ligne. {0}", suite);
  return restants === 1
    ? tr("Le lien d'une note supprimée est toujours en ligne. {0}", suite)
    : tr("Les liens de {0} notes supprimées sont toujours en ligne. {1}", restants, suites);
}
