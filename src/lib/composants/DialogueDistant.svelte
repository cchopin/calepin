<script lang="ts">
  import { tr } from "../langue";
  import { s } from "../plateforme";
  import * as api from "../api";
  import { etat } from "../etat.svelte";
  import { synchro, synchroniser } from "../synchro.svelte";

  const espace = etat.espaces.find((e) => e.id === etat.espaceActif);
  const actuel = (espace && synchro.suivis[espace.id]?.etat?.distant) ?? espace?.distant ?? "";

  let url = $state(actuel);
  let token = $state("");
  let enCours = $state(false);
  let erreur = $state<string | null>(null);

  const https = $derived(url.trim().startsWith("https://"));
  const fermer = () => (synchro.dialogueDistant = false);

  async function valider(e: SubmitEvent) {
    e.preventDefault();
    if (!espace || enCours) return;
    enCours = true;
    erreur = null;
    try {
      const config = await api.definirDistant(espace.id, url.trim() || null, https && token ? token : null);
      etat.espaces = config.espaces;
      fermer();
      void synchroniser(espace.id, true);
    } catch (e) {
      erreur = typeof e === "string" ? e : String(e);
    } finally {
      enCours = false;
    }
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
    aria-labelledby="titre-dialogue-distant"
    onsubmit={valider}
    onclick={(e) => e.stopPropagation()}
  >
    <h2 id="titre-dialogue-distant">{tr("Dépôt distant de l'espace {0}", espace?.nom ?? "")}</h2>
    <label>
      {tr("Adresse du dépôt")}
      <!-- svelte-ignore a11y_autofocus -->
      <input
        type="text"
        bind:value={url}
        placeholder={tr("git@github.com:compte/notes.git")}
        autofocus
        autocomplete="off"
        spellcheck="false"
      />
    </label>
    {#if https}
      <label>
        {tr("Token GitHub (facultatif)")}
        <input type="password" bind:value={token} autocomplete="off" spellcheck="false" />
      </label>
      <p>{tr("Le token est rangé dans le Trousseau de macOS. Carnet ne l'écrit dans aucun fichier.")}</p>
    {:else}
      <p>
        {tr("Une adresse SSH utilise vos clés habituelles, par l'agent SSH. Une adresse https:// permet d'utiliser un token GitHub. Laissez le champ vide pour ne garder les versions que sur ce Mac.")}
      </p>
    {/if}
    {#if erreur}<p class="erreur" role="alert">{erreur}</p>{/if}
    <div class="boutons">
      <button type="button" onclick={fermer}>{tr("Annuler")}</button>
      <button type="submit" class="principal" disabled={enCours}>{tr("Enregistrer et synchroniser")}</button>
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
    width: 480px;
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
  label input {
    color: var(--texte);
  }
  p {
    margin: 0;
    color: var(--texte-discret);
    font-size: 12px;
    line-height: 1.5;
  }
  .erreur {
    color: var(--erreur-texte);
  }
  .boutons {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
