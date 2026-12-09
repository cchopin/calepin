<script lang="ts">
  import { titre } from "../chemins";
  import { couleurEspace } from "../espaces";
  import { etat, ongletActif } from "../etat.svelte";
  import Icone from "./Icone.svelte";

  const onglet = $derived(ongletActif());
  const espace = $derived(etat.espaces.find((e) => e.id === onglet?.espace));
  const parties = $derived(onglet ? onglet.chemin.split("/") : []);
</script>

{#if onglet}
  <nav aria-label="Emplacement de la note">
    <span class="point" style:background={couleurEspace(onglet.espace)}></span>
    <span>{espace?.nom ?? onglet.espace}</span>
    {#each parties as partie, i (i)}
      <Icone nom="chevron-droit" taille={11} />
      <span class:courant={i === parties.length - 1}>{i === parties.length - 1 ? titre(partie) : partie}</span>
    {/each}
  </nav>
{/if}

<style>
  nav {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 30px;
    flex-shrink: 0;
    padding: 0 16px;
    color: var(--texte-discret);
    font-size: 12px;
    white-space: nowrap;
    overflow: hidden;
  }
  .point {
    width: 8px;
    height: 8px;
    border-radius: 3px;
  }
  .courant {
    color: var(--texte);
  }
</style>
