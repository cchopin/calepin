<script lang="ts">
  import { tr } from "../langue";
  import * as api from "../api";
  import { dossierParent, nomDeBase, titre } from "../chemins";
  import { couleurEspace } from "../espaces";
  import { etat, ouvrirA, signaler } from "../etat.svelte";

  // La vue s'ouvre sur l'espace affiché et le suit ; « Tous les espaces » reste au choix.
  let espace = $state<string | null>(etat.espaceActif);
  $effect(() => {
    espace = etat.espaceActif;
  });
  let tags = $state<api.TagCompte[]>([]);
  let notes = $state<api.NoteListee[]>([]);
  let charge = $state(false);

  const nomEspace = (id: string) => etat.espaces.find((e) => e.id === id)?.nom ?? id;

  // Relu quand le filtre change et quand l'index bouge.
  $effect(() => {
    void etat.revision;
    const filtre = espace;
    api.listerTags(filtre).then((liste) => {
      if (filtre !== espace) return;
      tags = liste;
      charge = true;
      if (etat.tag !== null && !liste.some((t) => t.tag === etat.tag)) etat.tag = null;
    }, signaler);
  });

  $effect(() => {
    void etat.revision;
    const tag = etat.tag;
    const filtre = espace;
    if (tag === null) {
      notes = [];
      return;
    }
    api.notesDuTag(tag, filtre).then((liste) => {
      if (tag === etat.tag && filtre === espace) notes = liste;
    }, signaler);
  });
</script>

<section class="vue" aria-labelledby="titre-tags">
  <header>
    <h1 id="titre-tags">{tr("Tags")}</h1>
    <span class="compte">{tags.length}</span>
    <span class="pousse"></span>
    <select aria-label={tr("Espace")} bind:value={espace}>
      <option value={null}>{tr("Tous les espaces")}</option>
      {#each etat.espaces as e (e.id)}
        <option value={e.id}>{e.nom}</option>
      {/each}
    </select>
  </header>

  {#if tags.length > 0}
    <div class="tags">
      {#each tags as t (t.tag)}
        <button class:choisi={t.tag === etat.tag} onclick={() => (etat.tag = t.tag === etat.tag ? null : t.tag)}>
          #{t.tag}
          <span>{t.notes}</span>
        </button>
      {/each}
    </div>
    <div class="liste">
      {#each notes as note (note.espace + ":" + note.chemin)}
        <button class="note" onclick={() => void ouvrirA(note.espace, note.chemin)}>
          <span class="titre">{titre(nomDeBase(note.chemin))}</span>
          <span class="source">
            <span class="point" style:background={couleurEspace(note.espace)}></span>
            {[nomEspace(note.espace), dossierParent(note.chemin)].filter(Boolean).join(" / ")}
          </span>
        </button>
      {:else}
        <p class="aide">{etat.tag === null ? "Choisissez un tag pour voir ses notes." : "Aucune note ne porte ce tag ici."}</p>
      {/each}
    </div>
  {:else if charge}
    <div class="vide">
      <p>{tr("Aucun tag pour le moment.")}</p>
      <p class="aide">
        {tr("Un tag s'écrit")} <code>{tr("#projet")}</code> {tr("dans le texte, ou")} <code>{tr("tags: [projet, prod]")}</code> {tr("dans l'en-tête de la note.")}
      </p>
    </div>
  {/if}
</section>

<style>
  .vue {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  header {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 14px 20px 12px;
    border-bottom: 1px solid var(--bord);
  }
  h1 {
    margin: 0;
    font-size: 16px;
  }
  .compte {
    padding: 1px 7px;
    border-radius: 9px;
    background: var(--fond-survol);
    color: var(--texte-discret);
    font-size: 11.5px;
    font-variant-numeric: tabular-nums;
  }
  .pousse {
    flex: 1;
  }
  .tags {
    flex-shrink: 0;
    max-height: 38%;
    overflow-y: auto;
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    padding: 14px 20px;
    border-bottom: 1px solid var(--bord);
  }
  .tags button {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 3px 10px;
    border-radius: 12px;
    color: var(--accent);
    background: var(--accent-doux);
    border-color: transparent;
  }
  .tags button.choisi {
    background: var(--accent);
    color: var(--accent-texte);
  }
  .tags span {
    font-size: 11px;
    opacity: 0.75;
    font-variant-numeric: tabular-nums;
  }
  .liste {
    flex: 1;
    overflow-y: auto;
    padding: 8px 12px 20px;
  }
  .note {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 7px 10px;
    border: none;
    border-radius: 7px;
    background: transparent;
    text-align: left;
  }
  .note:hover {
    background: var(--fond-survol);
  }
  .titre {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .source {
    flex-shrink: 0;
    max-width: 45%;
    display: flex;
    align-items: center;
    gap: 6px;
    overflow: hidden;
    white-space: nowrap;
    color: var(--texte-discret);
    font-size: 11.5px;
  }
  .point {
    width: 7px;
    height: 7px;
    border-radius: 3px;
    flex-shrink: 0;
  }
  .vide {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding-top: 14vh;
    color: var(--texte-discret);
  }
  p {
    margin: 0;
  }
  .aide {
    padding: 8px 10px;
    font-size: 12px;
    color: var(--texte-discret);
  }
  code {
    padding: 1px 5px;
    border-radius: 4px;
    background: var(--code-fond);
    font-family: ui-monospace, "SF Mono", Menlo, monospace;
  }
</style>
