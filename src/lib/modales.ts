import { touchePrincipale } from "./plateforme";
// Garde du clavier pour les dialogues : tant qu'un dialogue est ouvert, la frappe ne doit pas
// continuer dans la note restée derrière lui.

const SELECTEUR = ".voile";

function dialogueOuvert(racine: ParentNode): HTMLElement | null {
  const voiles = racine.querySelectorAll<HTMLElement>(SELECTEUR);
  return voiles.length > 0 ? voiles[voiles.length - 1] : null;
}

/**
 * Surveille l'ouverture et la fermeture des dialogues. À l'ouverture, le clavier passe au
 * dialogue s'il ne l'a pas déjà pris ; à la fermeture, il revient là où il était.
 * Renvoie la fonction d'arrêt.
 */
export function garderLeClavier(racine: HTMLElement = document.body): () => void {
  let avant: HTMLElement | null = null;
  let ouvert = false;

  const verifier = () => {
    const voile = dialogueOuvert(racine);
    if (voile) {
      const actif = document.activeElement as HTMLElement | null;
      if (!ouvert) avant = actif && !voile.contains(actif) ? actif : null;
      ouvert = true;
      if (actif && voile.contains(actif)) return;
      const cadre = voile.querySelector<HTMLElement>("[autofocus]") ?? (voile.firstElementChild as HTMLElement | null) ?? voile;
      if (!cadre.hasAttribute("tabindex") && !/^(INPUT|SELECT|TEXTAREA|BUTTON)$/.test(cadre.tagName)) {
        cadre.tabIndex = -1;
        cadre.style.outline = "none";
      }
      // WebKit continue d'écrire là où se trouve la sélection, même sans le clavier.
      actif?.blur();
      window.getSelection()?.removeAllRanges();
      cadre.focus();
    } else if (ouvert) {
      ouvert = false;
      const retour = avant;
      avant = null;
      // Le dialogue a pu lui-même donner le clavier ailleurs (une note qu'il vient d'ouvrir).
      if (document.activeElement === document.body || document.activeElement === null) {
        (retour?.isConnected ? retour : racine.querySelector<HTMLElement>(".cm-content"))?.focus();
      }
    }
  };

  const observateur = new MutationObserver(verifier);
  observateur.observe(racine, { childList: true, subtree: true });
  // Un clic dans le vide du dialogue ne doit pas rendre le clavier à la page.
  const surFrappe = (e: KeyboardEvent) => {
    const voile = dialogueOuvert(racine);
    if (!voile) return;
    const cible = e.target as HTMLElement;
    if (voile.contains(cible)) {
      // Dans le dialogue, une lettre tapée hors d'un champ ne doit rien écrire nulle part.
      const saisie = /^(INPUT|TEXTAREA|SELECT|BUTTON|A)$/.test(cible.tagName) || cible.isContentEditable;
      if (!saisie && e.key.length === 1 && !e.metaKey && !e.ctrlKey) e.preventDefault();
      return;
    }
    verifier();
    if (e.key !== "Escape" && !touchePrincipale(e)) {
      e.preventDefault();
      e.stopPropagation();
    }
  };
  window.addEventListener("keydown", surFrappe, true);
  return () => {
    observateur.disconnect();
    window.removeEventListener("keydown", surFrappe, true);
  };
}
