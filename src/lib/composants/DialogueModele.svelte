<script lang="ts">
  import { etat, nouvelleNote, ouvrirModele } from "../etat.svelte";

  const modele = $derived(etat.apercuModele);
  const fermer = () => (etat.apercuModele = null);

  function puis(action: (nom: string) => void) {
    const nom = modele?.nom;
    fermer();
    if (nom) action(nom);
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape") fermer();
  }}
/>

{#if modele}
  <div class="voile" role="presentation" onclick={fermer}>
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
    <div class="cadre" role="dialog" tabindex="-1" aria-modal="true" aria-labelledby="titre-apercu-modele" onclick={(e) => e.stopPropagation()}>
      <h2 id="titre-apercu-modele">Modèle « {modele.nom} »</h2>
      <p>Modèle fourni avec Carnet. Pour le changer, modifiez-en une copie : elle le remplacera dans tous vos espaces.</p>
      <pre>{modele.texte}</pre>
      <div class="boutons">
        <button type="button" onclick={fermer}>Fermer</button>
        <button type="button" onclick={() => puis((nom) => void ouvrirModele(nom))}>Modifier une copie</button>
        <button type="button" class="principal" onclick={() => puis((nom) => void nouvelleNote(etat.dossierCourant, nom))}>
          Créer une note
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .voile {
    position: fixed;
    inset: 0;
    z-index: 10;
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding-top: 10vh;
    background: rgba(0, 0, 0, 0.3);
  }
  .cadre {
    width: min(560px, 90vw);
    max-height: 76vh;
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    background: var(--fond);
    border: 1px solid var(--bord);
    border-radius: 10px;
    box-shadow: 0 12px 40px rgba(0, 0, 0, 0.3);
  }
  h2 {
    margin: 0;
    font-size: 15px;
  }
  p {
    margin: 0;
    color: var(--texte-discret);
    font-size: 12px;
  }
  pre {
    flex: 1;
    min-height: 80px;
    margin: 0;
    padding: 10px 12px;
    overflow: auto;
    border: 1px solid var(--bord);
    border-radius: 8px;
    background: var(--code-fond);
    font-family: ui-monospace, "SF Mono", Menlo, monospace;
    font-size: 12px;
    white-space: pre-wrap;
    user-select: text;
  }
  .boutons {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
