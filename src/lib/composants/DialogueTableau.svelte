<script lang="ts">
  import { tr } from "../langue";
  import { creer, formater } from "../tableaux/modele";
  import { etat, pont } from "../etat.svelte";

  let lignes = $state(2);
  let colonnes = $state(3);

  const borner = (valeur: number, max: number) => Math.max(1, Math.min(max, Math.round(valeur) || 1));
  const fermer = () => (etat.dialogueTableau = false);

  function valider(e: SubmitEvent) {
    e.preventDefault();
    fermer();
    pont.insererBloc(formater(creer(borner(lignes, 100), borner(colonnes, 20))));
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape") fermer();
  }}
/>

<div class="voile" role="presentation" onclick={fermer}>
  <!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role, a11y_click_events_have_key_events -->
  <form
    role="dialog"
    aria-modal="true"
    aria-labelledby="titre-dialogue-tableau"
    onsubmit={valider}
    onclick={(e) => e.stopPropagation()}
  >
    <h2 id="titre-dialogue-tableau">{tr("Insérer un tableau")}</h2>
    <div class="champs">
      <label>
        {tr("Colonnes")}
        <!-- svelte-ignore a11y_autofocus -->
        <input type="number" min="1" max="20" bind:value={colonnes} autofocus />
      </label>
      <label>
        {tr("Lignes")}
        <input type="number" min="1" max="100" bind:value={lignes} />
      </label>
    </div>
    <p>{tr("La ligne d'en-tête s'ajoute aux lignes demandées.")}</p>
    <div class="boutons">
      <button type="button" onclick={fermer}>{tr("Annuler")}</button>
      <button type="submit" class="principal">{tr("Insérer")}</button>
    </div>
  </form>
</div>

<style>
  .voile {
    position: fixed;
    inset: 0;
    z-index: 10;
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding-top: 16vh;
    background: rgba(0, 0, 0, 0.3);
  }
  form {
    width: 300px;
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
  .champs {
    display: flex;
    gap: 12px;
  }
  label {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 4px;
    color: var(--texte-discret);
  }
  input {
    width: 100%;
    padding: 4px 8px;
    border: 1px solid var(--bord);
    border-radius: 6px;
    background: var(--fond);
    color: var(--texte);
  }
  p {
    margin: 0;
    color: var(--texte-discret);
    font-size: 12px;
  }
  .boutons {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
