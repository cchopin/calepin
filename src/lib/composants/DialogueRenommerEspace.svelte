<script lang="ts">
  import { etat, renommerEspaceActif } from "../etat.svelte";

  const espace = etat.espaces.find((e) => e.id === etat.espaceActif);
  let nom = $state(espace?.nom ?? "");
  let erreur = $state("");
  let enCours = $state(false);

  const fermer = () => (etat.dialogueRenommerEspace = false);

  async function valider(e: SubmitEvent) {
    e.preventDefault();
    if (enCours) return;
    if (nom.trim() === espace?.nom) return fermer();
    enCours = true;
    const refus = await renommerEspaceActif(nom);
    enCours = false;
    if (refus) erreur = refus;
    else fermer();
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
    aria-labelledby="titre-renommer-espace"
    onsubmit={valider}
    onclick={(e) => e.stopPropagation()}
  >
    <h2 id="titre-renommer-espace">Renommer l'espace</h2>
    <label>
      Nom
      <!-- svelte-ignore a11y_autofocus -->
      <input
        type="text"
        bind:value={nom}
        oninput={() => (erreur = "")}
        onfocus={(e) => e.currentTarget.select()}
        autofocus
        autocomplete="off"
        spellcheck="false"
      />
    </label>
    <p>
      Seul le nom affiché change : le dossier et le dépôt distant restent les mêmes. Les liens
      écrits avec l'ancien nom sont corrigés dans tous les espaces.
    </p>
    {#if erreur}<p class="erreur" role="alert">{erreur}</p>{/if}
    <div class="boutons">
      <button type="button" onclick={fermer}>Annuler</button>
      <button type="submit" class="principal" disabled={enCours || nom.trim() === ""}>Renommer</button>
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
    width: 340px;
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
  label {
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
  .erreur {
    color: var(--danger, #e5484d);
  }
  .boutons {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
