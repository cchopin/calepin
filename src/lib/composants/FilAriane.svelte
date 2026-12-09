<script lang="ts">
  import { titre } from "../chemins";
  import { couleurEspace } from "../espaces";
  import { basculerFavori, etat, ongletActif, renommerChemin } from "../etat.svelte";
  import Icone from "./Icone.svelte";

  const onglet = $derived(ongletActif());
  const espace = $derived(etat.espaces.find((e) => e.id === onglet?.espace));
  const parties = $derived(onglet ? onglet.chemin.split("/") : []);
  // Note de réunion : `type: réunion` dans l'en-tête YAML.
  const reunion = $derived(/^---\r?\n(?:.*\r?\n)*?type:\s*["']?r[ée]union\b/.test(onglet?.contenu ?? ""));

  const favori = $derived(!!onglet && onglet.espace === etat.espaceActif && etat.favoris.includes(onglet.chemin));

  let annule = false;

  function preparer(champ: HTMLInputElement) {
    annule = false;
    champ.focus();
    champ.select();
  }

  function valider(saisie: string) {
    etat.renommage = false;
    if (!annule && onglet) void renommerChemin(onglet.espace, onglet.chemin, saisie);
  }
</script>

<svelte:window
  onkeydown={(e) => {
    // F2 dans l'éditeur renomme la note ouverte, comme dans l'arborescence.
    if (e.key === "F2" && onglet && (e.target as HTMLElement | null)?.closest?.(".cm-editor")) {
      e.preventDefault();
      etat.renommage = true;
    }
  }}
/>

{#if onglet}
  <nav aria-label="Emplacement de la note">
    <span class="point" style:background={couleurEspace(onglet.espace)}></span>
    <span>{espace?.nom ?? onglet.espace}</span>
    {#each parties as partie, i (i)}
      <Icone nom="chevron-droit" taille={11} />
      {#if i < parties.length - 1}
        <span>{partie}</span>
      {:else if etat.renommage}
        <input
          type="text"
          aria-label="Nouveau nom de la note"
          value={titre(partie)}
          use:preparer
          onkeydown={(e) => {
            e.stopPropagation();
            if (e.key === "Enter") e.currentTarget.blur();
            if (e.key === "Escape") {
              annule = true;
              e.currentTarget.blur();
            }
          }}
          onblur={(e) => valider(e.currentTarget.value)}
        />
      {:else}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <span class="courant" title="Double-clic ou F2 pour renommer" ondblclick={() => (etat.renommage = true)}>
          {titre(partie)}
        </span>
      {/if}
    {/each}
    {#if onglet.espace === etat.espaceActif && !etat.renommage}
      <button
        class="etoile"
        class:favori
        title={favori ? "Retirer des favoris" : "Ajouter aux favoris"}
        aria-label={favori ? "Retirer des favoris" : "Ajouter aux favoris"}
        aria-pressed={favori}
        onclick={() => void basculerFavori(onglet.espace, onglet.chemin)}
      >
        <Icone nom="etoile" taille={13} />
      </button>
    {/if}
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
  .etoile {
    display: grid;
    place-items: center;
    padding: 2px;
    border: none;
    background: transparent;
    color: var(--texte-discret);
    opacity: 0.55;
  }
  .etoile:hover,
  .etoile.favori {
    opacity: 1;
  }
  .etoile.favori {
    color: var(--accent);
  }
  .etoile.favori :global(path) {
    fill: currentColor;
  }
  input {
    width: 260px;
    height: 22px;
    padding: 0 6px;
    font-size: 12px;
  }
  button {
    padding: 2px 9px;
    font-size: 11.5px;
    color: var(--texte);
  }
</style>
