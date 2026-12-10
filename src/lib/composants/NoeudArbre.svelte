<script lang="ts">
  import { tr } from "../langue";
  import type { Noeud } from "../api";
  import { dossierParent, estDansDossier, titre } from "../chemins";
  import {
    basculerDossier,
    basculerFavori,
    cleDossier,
    deplacer,
    etat,
    glisser,
    menuArbre,
    ongletActif,
    ouvrirNote,
    ranger,
    renommer,
    supprimer,
  } from "../etat.svelte";
  import { zoneDepot, type Depot } from "../depot";
  import Icone from "./Icone.svelte";
  import Self from "./NoeudArbre.svelte";

  let { noeud, niveau }: { noeud: Noeud; niveau: number } = $props();

  const deplie = $derived(!!etat.deplies[cleDossier(noeud.chemin)]);
  const actif = $derived.by(() => {
    const onglet = ongletActif();
    return !noeud.dossier && onglet?.espace === etat.espaceActif && onglet?.chemin === noeud.chemin;
  });
  const favori = $derived(!noeud.dossier && etat.favoris.includes(noeud.chemin));
  const enEdition = $derived(etat.edition === noeud.chemin);
  let depot = $state<Depot | null>(null);
  let annule = false;

  function activer() {
    if (noeud.dossier) {
      etat.dossierCourant = noeud.chemin;
      basculerDossier(noeud.chemin);
    } else if (etat.espaceActif) {
      etat.dossierCourant = dossierParent(noeud.chemin);
      void ouvrirNote(etat.espaceActif, noeud.chemin);
    }
  }

  /** Ce que ferait un dépôt à cette hauteur de la ligne, ou `null` s'il n'est pas permis. */
  function depotVise(e: DragEvent): Depot | null {
    const source = glisser.chemin;
    if (source === null || source === noeud.chemin || estDansDossier(noeud.chemin, source)) return null;
    const cadre = (e.currentTarget as HTMLElement).getBoundingClientRect();
    return zoneDepot((e.clientY - cadre.top) / cadre.height, noeud.dossier, deplie);
  }

  function preparerSaisie(champ: HTMLInputElement) {
    annule = false;
    champ.focus();
    champ.select();
  }
</script>

<div
  class="ligne"
  class:actif
  class:survol={depot === "dans"}
  class:avant={depot === "avant"}
  class:apres={depot === "apres"}
  style:padding-left="{8 + niveau * 16}px"
  role="treeitem"
  tabindex="0"
  aria-selected={actif}
  aria-expanded={noeud.dossier ? deplie : undefined}
  draggable={!enEdition}
  onclick={(e) => {
    e.stopPropagation();
    if (!enEdition) activer();
  }}
  ondblclick={() => {
    if (!enEdition && !noeud.dossier && etat.espaceActif) void ouvrirNote(etat.espaceActif, noeud.chemin, true);
  }}
  onkeydown={(e) => {
    if (enEdition) return;
    if (e.key === "Enter") activer();
    if (e.key === "F2") etat.edition = noeud.chemin;
  }}
  oncontextmenu={(e) => {
    e.preventDefault();
    e.stopPropagation();
    menuArbre(e.clientX, e.clientY, noeud);
  }}
  ondragstart={(e) => {
    glisser.chemin = noeud.chemin;
    e.dataTransfer?.setData("text/plain", noeud.chemin);
    if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
  }}
  ondragend={() => (glisser.chemin = null)}
  ondragover={(e) => {
    e.stopPropagation();
    depot = depotVise(e);
    if (depot) e.preventDefault();
  }}
  ondragleave={() => (depot = null)}
  ondrop={(e) => {
    e.preventDefault();
    e.stopPropagation();
    const vise = depotVise(e);
    const source = glisser.chemin;
    depot = null;
    glisser.chemin = null;
    if (!vise || source === null) return;
    if (vise === "dans") void deplacer(source, noeud.chemin);
    else void ranger(source, noeud.chemin, vise === "apres");
  }}
>
  <span class="chevron">
    {#if noeud.dossier}<Icone nom={deplie ? "chevron-bas" : "chevron-droit"} taille={12} />{/if}
  </span>
  <span class="icone" class:dossier={noeud.dossier}>
    <Icone nom={noeud.dossier ? (deplie ? "dossier-ouvert" : "dossier") : "note"} taille={15} />
  </span>
  {#if enEdition}
    <input
      type="text"
      aria-label={tr("Nouveau nom")}
      value={titre(noeud.nom)}
      use:preparerSaisie
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => {
        e.stopPropagation();
        if (e.key === "Enter") e.currentTarget.blur();
        if (e.key === "Escape") {
          annule = true;
          e.currentTarget.blur();
        }
      }}
      onblur={(e) => {
        if (annule) etat.edition = null;
        else void renommer(noeud, e.currentTarget.value);
      }}
    />
  {:else}
    <span class="nom" class:dossier={noeud.dossier}>{titre(noeud.nom)}</span>
    <span class="outils">
      {#if !noeud.dossier}
        <button
          class:favori
          title={favori ? tr("Retirer des favoris") : tr("Ajouter aux favoris")}
          aria-label={favori ? tr("Retirer {0} des favoris", titre(noeud.nom)) : tr("Ajouter {0} aux favoris", titre(noeud.nom))}
          aria-pressed={favori}
          onclick={(e) => {
            e.stopPropagation();
            if (etat.espaceActif) void basculerFavori(etat.espaceActif, noeud.chemin);
          }}
        >
          <Icone nom="etoile" taille={13} />
        </button>
      {/if}
      <button
        title={tr("Renommer (F2)")}
        aria-label={tr("Renommer {0}", titre(noeud.nom))}
        onclick={(e) => {
          e.stopPropagation();
          etat.edition = noeud.chemin;
        }}
      >
        <Icone nom="crayon" taille={13} />
      </button>
      <button
        title={tr("Mettre à la corbeille")}
        aria-label={tr("Mettre {0} à la corbeille", titre(noeud.nom))}
        onclick={(e) => {
          e.stopPropagation();
          void supprimer(noeud);
        }}
      >
        <Icone nom="corbeille" taille={13} />
      </button>
    </span>
  {/if}
</div>

{#if noeud.dossier && deplie}
  {#each noeud.enfants as enfant (enfant.chemin)}
    <Self noeud={enfant} niveau={niveau + 1} />
  {/each}
{/if}

<style>
  .ligne {
    display: flex;
    align-items: center;
    gap: 5px;
    height: 28px;
    padding-right: 8px;
    margin: 1px 8px;
    border-radius: 6px;
    outline-offset: -2px;
    color: var(--texte);
  }
  .ligne:hover {
    background: var(--fond-survol);
  }
  .ligne.actif {
    background: var(--accent-doux);
  }
  .ligne.actif .icone {
    color: var(--accent);
  }
  .ligne.survol {
    box-shadow: inset 0 0 0 2px var(--accent);
  }
  .ligne.avant {
    box-shadow: inset 0 2px 0 var(--accent);
  }
  .ligne.apres {
    box-shadow: inset 0 -2px 0 var(--accent);
  }
  .chevron {
    width: 12px;
    flex-shrink: 0;
    color: var(--texte-discret);
  }
  .icone {
    color: var(--texte-discret);
  }
  .icone.dossier {
    color: var(--dossier);
  }
  .nom {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .nom.dossier {
    font-weight: 600;
  }
  .nom {
    flex: 1;
    min-width: 0;
  }
  .outils {
    display: none;
    flex-shrink: 0;
  }
  .ligne:hover .outils {
    display: flex;
  }
  .outils button {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    padding: 0;
    border: none;
    border-radius: 5px;
    background: transparent;
    color: var(--texte-discret);
  }
  .outils button:hover {
    background: var(--fond-actif);
    color: var(--texte);
  }
  .outils button.favori {
    color: var(--accent);
  }
  .outils button.favori :global(path) {
    fill: currentColor;
  }
  input {
    flex: 1;
    min-width: 0;
    height: 22px;
    padding: 0 4px;
  }
</style>
