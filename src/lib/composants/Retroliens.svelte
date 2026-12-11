<script lang="ts">
  import { tr } from "../langue";
  import * as api from "../api";
  import { dossierParent, nomDeBase, titre } from "../chemins";
  import { basculerRetroliens, etat, lierMention, ongletActif, ouvrirA } from "../etat.svelte";
  import Icone from "./Icone.svelte";
  import TexteEnLigne from "./TexteEnLigne.svelte";

  const onglet = $derived(ongletActif());
  const espace = $derived(onglet?.espace ?? null);
  const chemin = $derived(onglet?.chemin ?? null);

  // Relu quand la note active change et quand l'index bouge.
  $effect(() => {
    void etat.revision;
    if (espace === null || chemin === null) {
      etat.retroliens = [];
      etat.mentions = [];
      return;
    }
    let perime = false;
    api.mentions(espace, chemin).then(
      (mentions) => {
        if (!perime) etat.mentions = mentions;
      },
      () => {},
    );
    api.retroliens(espace, chemin).then(
      (liens) => {
        if (!perime) etat.retroliens = liens;
      },
      () => {},
    );
    return () => {
      perime = true;
    };
  });
</script>

{#if onglet && etat.panneauRetroliens}
  <section aria-labelledby="titre-retroliens">
    <header>
      <h2 id="titre-retroliens">{tr("Rétroliens")}</h2>
      <span class="compte">{etat.retroliens.length}</span>
      <span class="pousse"></span>
      <button class="fermer" title={tr("Masquer les rétroliens (Cmd+Maj+B)")} aria-label={tr("Masquer les rétroliens")} onclick={basculerRetroliens}>
        <Icone nom="croix" taille={12} />
      </button>
    </header>
    <div class="liste">
      {#each etat.retroliens as lien (lien.espace + ":" + lien.chemin + ":" + lien.ligne)}
        <button title={tr("Ouvrir la note à cette ligne")} onclick={() => void ouvrirA(lien.espace, lien.chemin, lien.ligne)}>
          <strong>{titre(nomDeBase(lien.chemin))}</strong>
          {#if lien.espace !== onglet.espace}
            <span class="dossier">{etat.espaces.find((e) => e.id === lien.espace)?.nom ?? lien.espace}</span>
          {/if}
          {#if dossierParent(lien.chemin)}<span class="dossier">{dossierParent(lien.chemin)}</span>{/if}
          <span class="texte"><TexteEnLigne texte={lien.texte} /></span>
        </button>
      {:else}
        <p>{tr("Aucune autre note ne cite celle-ci. Un lien s'écrit")} <code>{tr("[[titre de la note]]")}</code>.</p>
      {/each}
      {#if etat.mentions.length > 0}
        <h3>{tr("Citations sans lien")} <span class="compte">{etat.mentions.length}</span></h3>
        {#each etat.mentions as mention (mention.chemin + ":" + mention.ligne)}
          <div class="mention">
            <button title={tr("Ouvrir la note à cette ligne")} onclick={() => void ouvrirA(onglet.espace, mention.chemin, mention.ligne)}>
              <strong>{titre(nomDeBase(mention.chemin))}</strong>
              {#if dossierParent(mention.chemin)}<span class="dossier">{dossierParent(mention.chemin)}</span>{/if}
              <span class="texte"><TexteEnLigne texte={mention.texte} /></span>
            </button>
            <button class="lier" title={tr("Transformer cette citation en lien vers la note ouverte")} onclick={() => void lierMention(mention)}>
              {tr("Lier")}
            </button>
          </div>
        {/each}
      {/if}
    </div>
  </section>
{/if}

<style>
  section {
    flex-shrink: 0;
    max-height: 32%;
    display: flex;
    flex-direction: column;
    border-top: 1px solid var(--bord);
    background: var(--fond-lateral);
  }
  header {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px 2px 14px;
  }
  h2 {
    margin: 0;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--texte-discret);
  }
  .compte {
    padding: 0 6px;
    border-radius: 8px;
    background: var(--fond-survol);
    color: var(--texte-discret);
    font-size: 11px;
    font-variant-numeric: tabular-nums;
  }
  .pousse {
    flex: 1;
  }
  .fermer {
    display: grid;
    place-items: center;
    padding: 4px;
    border: none;
    background: transparent;
    color: var(--texte-discret);
  }
  .liste {
    overflow-y: auto;
    padding: 2px 6px 8px;
  }
  h3 {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 8px 0 2px;
    padding: 0 8px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--texte-discret);
  }
  .mention {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .mention > button:first-child {
    flex: 1;
    min-width: 0;
  }
  .liste .lier {
    width: auto;
    flex-shrink: 0;
    padding: 2px 10px;
    border: 1px solid var(--bord);
    color: var(--texte-discret);
    font-size: 11.5px;
  }
  .liste .lier:hover {
    color: var(--texte);
  }
  .liste button {
    width: 100%;
    display: flex;
    align-items: baseline;
    gap: 8px;
    padding: 4px 8px;
    border: none;
    border-radius: 6px;
    background: transparent;
    text-align: left;
    font-size: 12.5px;
  }
  .liste button:hover {
    background: var(--fond-survol);
  }
  strong {
    flex-shrink: 0;
    max-width: 40%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .dossier {
    flex-shrink: 0;
    color: var(--texte-discret);
    font-size: 11.5px;
  }
  .texte {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--texte-discret);
  }
  p {
    margin: 0;
    padding: 4px 8px;
    color: var(--texte-discret);
    font-size: 12.5px;
  }
  code {
    padding: 1px 5px;
    border-radius: 4px;
    background: var(--code-fond);
    font-family: ui-monospace, "SF Mono", Menlo, monospace;
  }
</style>
