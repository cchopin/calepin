<script lang="ts">
  import {
    changerEspace,
    deplacer,
    etat,
    glisser,
    nouveauDossier,
    nouvelleNote,
    retirerEspaceActif,
  } from "../etat.svelte";
  import NoeudArbre from "./NoeudArbre.svelte";

  let survolRacine = $state(false);

  function surDepot(e: DragEvent) {
    e.preventDefault();
    survolRacine = false;
    if (glisser.chemin !== null) void deplacer(glisser.chemin, "");
    glisser.chemin = null;
  }
</script>

<aside>
  <div class="espaces">
    <select
      aria-label="Espace"
      value={etat.espaceActif}
      onchange={(e) => void changerEspace(e.currentTarget.value)}
    >
      {#each etat.espaces as espace (espace.id)}
        <option value={espace.id}>{espace.nom}</option>
      {/each}
    </select>
    <button title="Ajouter un espace" aria-label="Ajouter un espace" onclick={() => (etat.dialogueEspace = true)}>
      +
    </button>
    <button
      title="Retirer cet espace de Carnet"
      aria-label="Retirer cet espace de Carnet"
      onclick={() => void retirerEspaceActif()}
    >
      &minus;
    </button>
  </div>

  <div class="actions">
    <button onclick={() => void nouvelleNote("")}>Nouvelle note</button>
    <button onclick={() => void nouveauDossier("")}>Nouveau dossier</button>
  </div>

  <div
    class="arbre"
    class:survol={survolRacine}
    role="tree"
    tabindex="-1"
    aria-label="Notes de l'espace"
    onclick={() => (etat.dossierCourant = "")}
    onkeydown={() => {}}
    oncontextmenu={(e) => {
      e.preventDefault();
      etat.menu = { x: e.clientX, y: e.clientY, noeud: null };
    }}
    ondragover={(e) => {
      if (glisser.chemin === null) return;
      e.preventDefault();
      survolRacine = true;
    }}
    ondragleave={() => (survolRacine = false)}
    ondrop={surDepot}
  >
    {#each etat.arbre as noeud (noeud.chemin)}
      <NoeudArbre {noeud} niveau={0} />
    {:else}
      <p class="vide">Aucune note dans cet espace.</p>
    {/each}
  </div>
</aside>

<style>
  aside {
    width: 260px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    background: var(--fond-lateral);
    border-right: 1px solid var(--bord);
  }
  .espaces,
  .actions {
    display: flex;
    gap: 6px;
    padding: 8px 8px 0;
  }
  .espaces select,
  .actions button {
    flex: 1;
    min-width: 0;
  }
  .arbre {
    flex: 1;
    overflow-y: auto;
    margin-top: 8px;
    padding: 4px 0 24px;
    outline: none;
  }
  .arbre.survol {
    box-shadow: inset 0 0 0 2px var(--accent);
  }
  .vide {
    padding: 8px 12px;
    color: var(--texte-discret);
  }
</style>
