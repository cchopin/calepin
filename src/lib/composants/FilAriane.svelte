<script lang="ts">
  import { tr } from "../langue";
  import { titre } from "../chemins";
  import { couleurEspace } from "../espaces";
  import { actualiserPartagees, basculerFavori, estPartagee, etat, ongletActif, renommerChemin } from "../etat.svelte";
  import { synchro } from "../synchro.svelte";
  import Icone from "./Icone.svelte";

  const onglet = $derived(ongletActif());
  const espace = $derived(etat.espaces.find((e) => e.id === onglet?.espace));
  const parties = $derived(onglet ? onglet.chemin.split("/") : []);
  // Note de réunion : `type: réunion` dans l'en-tête YAML.
  const reunion = $derived(/^---\r?\n(?:.*\r?\n)*?type:\s*["']?(?:r[ée]union|meeting)\b/.test(onglet?.contenu ?? ""));

  const favori = $derived(!!onglet && onglet.espace === etat.espaceActif && etat.favoris.includes(onglet.chemin));

  const partagee = $derived(!!onglet && estPartagee(onglet.espace, onglet.chemin));

  // La liste est relue quand la note change, quand le dialogue de partage se ferme,
  // et après une synchronisation, qui peut apporter les partages faits sur un autre Mac.
  $effect(() => {
    const espace = onglet?.espace;
    void onglet?.chemin;
    if (!espace || etat.dialoguePartage || synchro.suivis[espace]?.enCours) return;
    void actualiserPartagees(espace);
  });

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
  <nav aria-label={tr("Emplacement de la note")}>
    <span class="point" style:background={couleurEspace(onglet.espace)}></span>
    <span>{espace?.nom ?? onglet.espace}</span>
    {#each parties as partie, i (i)}
      <Icone nom="chevron-droit" taille={11} />
      {#if i < parties.length - 1}
        <span>{partie}</span>
      {:else if etat.renommage}
        <input
          type="text"
          aria-label={tr("Nouveau nom de la note")}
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
        <span class="courant" title={tr("Double-clic ou F2 pour renommer")} ondblclick={() => (etat.renommage = true)}>
          {titre(partie)}
        </span>
      {/if}
    {/each}
    {#if onglet.espace === etat.espaceActif && !etat.renommage}
      <button
        class="etoile"
        class:favori
        title={favori ? tr("Retirer des favoris") : tr("Ajouter aux favoris")}
        aria-label={favori ? tr("Retirer des favoris") : tr("Ajouter aux favoris")}
        aria-pressed={favori}
        onclick={() => void basculerFavori(onglet.espace, onglet.chemin)}
      >
        <Icone nom="etoile" taille={13} />
      </button>
    {/if}
    <span class="pousse"></span>
    {#if reunion}
      <button title={tr("Préparer un mail avec les décisions et les actions")} onclick={() => (etat.dialogueCompteRendu = true)}>
        {tr("Compte rendu par mail")}
      </button>
    {/if}
    <button
      class="partage"
      class:partagee
      title={partagee
        ? tr("Cette note est lisible par un lien : le copier, le mettre à jour ou arrêter le partage")
        : tr("Partager cette note par un lien")}
      onclick={() => (etat.dialoguePartage = true)}
    >
      <Icone nom="lien" taille={12} />
      {partagee ? tr("Partagée") : tr("Partager")}
    </button>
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
  .partage {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .partage.partagee {
    border-color: var(--accent);
    color: var(--accent);
  }
</style>
