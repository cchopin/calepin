<script lang="ts">
  import { nomDeBase, titre } from "../chemins";
  import { etat, fermerOnglet, ongletActif } from "../etat.svelte";

  const statut = $derived.by(() => {
    const onglet = ongletActif();
    if (!onglet) return "";
    if (etat.sauvegardeEnErreur) return "Erreur d'enregistrement";
    return onglet.modifie ? "Modifications en attente" : "Enregistré";
  });
</script>

<div class="barre">
  <div class="onglets" role="tablist">
    {#each etat.onglets as onglet (onglet.id)}
      <div
        class="onglet"
        class:actif={onglet.id === etat.actif}
        role="tab"
        tabindex="0"
        aria-selected={onglet.id === etat.actif}
        title="{etat.espaces.find((e) => e.id === onglet.espace)?.nom ?? onglet.espace} / {onglet.chemin}"
        onclick={() => (etat.actif = onglet.id)}
        onkeydown={(e) => {
          if (e.key === "Enter") etat.actif = onglet.id;
        }}
        onauxclick={(e) => {
          if (e.button === 1) void fermerOnglet(onglet.id);
        }}
      >
        <span class="titre">{titre(nomDeBase(onglet.chemin))}</span>
        <button
          class="fermer"
          class:modifie={onglet.modifie}
          title="Fermer l'onglet"
          aria-label="Fermer l'onglet"
          onclick={(e) => {
            e.stopPropagation();
            void fermerOnglet(onglet.id);
          }}
        >
          <span class="croix" aria-hidden="true">&times;</span>
          <span class="point" aria-hidden="true">&bull;</span>
        </button>
      </div>
    {/each}
  </div>
  <span class="statut" class:erreur={etat.sauvegardeEnErreur}>{statut}</span>
</div>

<style>
  .barre {
    display: flex;
    align-items: stretch;
    height: 34px;
    flex-shrink: 0;
    background: var(--fond-lateral);
    border-bottom: 1px solid var(--bord);
  }
  .onglets {
    flex: 1;
    min-width: 0;
    display: flex;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .onglet {
    display: flex;
    align-items: center;
    gap: 6px;
    max-width: 200px;
    padding: 0 6px 0 12px;
    border-right: 1px solid var(--bord);
    color: var(--texte-discret);
    outline-offset: -2px;
  }
  .onglet.actif {
    background: var(--fond);
    color: var(--texte);
  }
  .titre {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .fermer {
    width: 18px;
    height: 18px;
    padding: 0;
    border: none;
    background: transparent;
    line-height: 1;
    flex-shrink: 0;
  }
  .fermer:hover {
    background: var(--fond-survol);
  }
  .point,
  .fermer.modifie:not(:hover) .croix {
    display: none;
  }
  .fermer.modifie:not(:hover) .point {
    display: inline;
  }
  .statut {
    align-self: center;
    padding: 0 12px;
    color: var(--texte-discret);
    font-size: 12px;
    white-space: nowrap;
  }
  .statut.erreur {
    color: var(--erreur-texte);
  }
</style>
