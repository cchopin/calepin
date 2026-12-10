<script lang="ts">
  import { langueActuelle, tr } from "../langue";
  import type { Evenement } from "../api";
  import { creerNoteReunion, etat } from "../etat.svelte";

  const evenements = $derived(etat.dialogueReunion ?? []);
  const fermer = () => (etat.dialogueReunion = null);
  const heure = (instant: string) => (langueActuelle() === "en" ? instant.slice(11, 16) : instant.slice(11, 16).replace(":", " h "));

  function precision(e: Evenement): string {
    const quand = e.en_cours ? tr("En cours depuis {0}", heure(e.debut)) : tr("À {0}", heure(e.debut));
    const qui = e.participants.length > 0 ? e.participants.length > 1 ? tr(", {0} participants", e.participants.length) : tr(", 1 participant") : "";
    return quand + qui + (e.lieu ? `, ${e.lieu}` : "");
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape") fermer();
  }}
/>

<div class="voile" role="presentation" onclick={fermer}>
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div
    class="dialogue"
    role="dialog"
    aria-modal="true"
    tabindex="-1"
    aria-labelledby="titre-dialogue-reunion"
    onclick={(e) => e.stopPropagation()}
  >
    <h2 id="titre-dialogue-reunion">{tr("Note de réunion")}</h2>
    <p>{tr("Plusieurs réunions sont en cours ou commencent dans l'heure. Laquelle voulez-vous noter ?")}</p>
    <div class="liste">
      {#each evenements as evenement, i (i)}
        <!-- svelte-ignore a11y_autofocus -->
        <button autofocus={i === 0} onclick={() => void creerNoteReunion(evenement)}>
          <strong>{evenement.titre || tr("Sans titre")}</strong>
          <span>{precision(evenement)}</span>
        </button>
      {/each}
    </div>
    <div class="boutons">
      <button onclick={fermer}>{tr("Annuler")}</button>
      <button onclick={() => void creerNoteReunion(null)}>{tr("Note vierge")}</button>
    </div>
  </div>
</div>

<style>
  .voile {
    position: fixed;
    inset: 0;
    z-index: 10;
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding-top: 14vh;
    background: rgba(0, 0, 0, 0.3);
  }
  .dialogue {
    width: min(480px, 92vw);
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    background: var(--fond);
    border: 1px solid var(--bord);
    border-radius: 10px;
    box-shadow: 0 12px 40px rgba(0, 0, 0, 0.3);
    outline: none;
  }
  h2 {
    margin: 0;
    font-size: 15px;
  }
  p {
    margin: 0;
    color: var(--texte-discret);
    line-height: 1.5;
  }
  .liste {
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-height: 50vh;
    overflow: auto;
  }
  .liste button {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 8px 12px;
    text-align: left;
  }
  .liste span {
    color: var(--texte-discret);
    font-size: 12px;
  }
  .boutons {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
