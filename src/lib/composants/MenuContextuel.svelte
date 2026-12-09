<script lang="ts">
  import { etat, nouveauDossier, nouvelleNote, ouvrirNote, supprimer } from "../etat.svelte";

  interface Entree {
    libelle: string;
    action: () => void;
  }

  const entrees = $derived.by((): Entree[] => {
    const noeud = etat.menu?.noeud ?? null;
    if (!noeud) {
      return [
        { libelle: "Nouvelle note", action: () => void nouvelleNote("") },
        { libelle: "Nouveau dossier", action: () => void nouveauDossier("") },
      ];
    }
    const communes: Entree[] = [
      { libelle: "Renommer", action: () => (etat.edition = noeud.chemin) },
      { libelle: "Mettre à la corbeille", action: () => void supprimer(noeud) },
    ];
    if (noeud.dossier) {
      return [
        { libelle: "Nouvelle note ici", action: () => void nouvelleNote(noeud.chemin) },
        { libelle: "Nouveau dossier ici", action: () => void nouveauDossier(noeud.chemin) },
        ...communes,
      ];
    }
    return [
      { libelle: "Ouvrir", action: () => etat.espaceActif && void ouvrirNote(etat.espaceActif, noeud.chemin) },
      ...communes,
    ];
  });

  const fermer = () => (etat.menu = null);

  function placer(element: HTMLElement) {
    const { width, height } = element.getBoundingClientRect();
    const x = Math.min(etat.menu?.x ?? 0, window.innerWidth - width - 4);
    const y = Math.min(etat.menu?.y ?? 0, window.innerHeight - height - 4);
    element.style.left = `${Math.max(4, x)}px`;
    element.style.top = `${Math.max(4, y)}px`;
    element.querySelector("button")?.focus();
  }
</script>

<svelte:window
  onclick={fermer}
  onblur={fermer}
  onkeydown={(e) => {
    if (e.key === "Escape") fermer();
  }}
/>

<div class="menu" role="menu" use:placer>
  {#each entrees as entree (entree.libelle)}
    <button
      role="menuitem"
      onclick={(e) => {
        e.stopPropagation();
        fermer();
        entree.action();
      }}
    >
      {entree.libelle}
    </button>
  {/each}
</div>

<style>
  .menu {
    position: fixed;
    z-index: 20;
    min-width: 180px;
    padding: 4px;
    display: flex;
    flex-direction: column;
    background: var(--fond);
    border: 1px solid var(--bord);
    border-radius: 8px;
    box-shadow: 0 6px 24px rgba(0, 0, 0, 0.2);
  }
  button {
    text-align: left;
    border: none;
    background: transparent;
    padding: 5px 10px;
    border-radius: 5px;
  }
  button:hover,
  button:focus-visible {
    background: var(--accent);
    color: var(--accent-texte);
    outline: none;
  }
</style>
