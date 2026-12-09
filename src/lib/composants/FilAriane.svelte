<script lang="ts">
  import { titre } from "../chemins";
  import { couleurEspace } from "../espaces";
  import { etat, ongletActif } from "../etat.svelte";
  import Icone from "./Icone.svelte";

  const onglet = $derived(ongletActif());
  const espace = $derived(etat.espaces.find((e) => e.id === onglet?.espace));
  const parties = $derived(onglet ? onglet.chemin.split("/") : []);
  // Note de réunion : `type: réunion` dans l'en-tête YAML.
  const reunion = $derived(/^---\r?\n(?:.*\r?\n)*?type:\s*["']?r[ée]union\b/.test(onglet?.contenu ?? ""));
</script>

{#if onglet}
  <nav aria-label="Emplacement de la note">
    <span class="point" style:background={couleurEspace(onglet.espace)}></span>
    <span>{espace?.nom ?? onglet.espace}</span>
    {#each parties as partie, i (i)}
      <Icone nom="chevron-droit" taille={11} />
      <span class:courant={i === parties.length - 1}>{i === parties.length - 1 ? titre(partie) : partie}</span>
    {/each}
    {#if reunion}
      <span class="pousse"></span>
      <button title="Préparer un mail avec les décisions et les actions" onclick={() => (etat.dialogueCompteRendu = true)}>
        Compte rendu par mail
      </button>
    {/if}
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
  .pousse {
    flex: 1;
  }
  button {
    padding: 2px 9px;
    font-size: 11.5px;
    color: var(--texte);
  }
</style>
