<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import { ajouterEspace, etat, signaler } from "../etat.svelte";

  let nom = $state("");
  let cheminSaisi = $state<string | null>(null);
  let enCours = $state(false);

  // Tant que le chemin n'a pas été modifié à la main, il suit le nom.
  const chemin = $derived(cheminSaisi ?? (nom.trim() ? `~/Carnet/${nom.trim()}` : ""));
  const valide = $derived(nom.trim() !== "" && chemin.trim() !== "");

  const fermer = () => (etat.dialogueEspace = false);

  async function choisirDossier() {
    try {
      const choix = await open({ directory: true, canCreateDirectories: true, title: "Dossier de l'espace" });
      if (typeof choix === "string") {
        cheminSaisi = choix;
        if (nom.trim() === "") nom = choix.split("/").filter(Boolean).pop() ?? "";
      }
    } catch (e) {
      signaler(e);
    }
  }

  async function valider(e: SubmitEvent) {
    e.preventDefault();
    if (!valide || enCours) return;
    enCours = true;
    const reussi = await ajouterEspace(nom, chemin);
    enCours = false;
    if (reussi) fermer();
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
    aria-labelledby="titre-dialogue-espace"
    onsubmit={valider}
    onclick={(e) => e.stopPropagation()}
  >
    <h2 id="titre-dialogue-espace">Ajouter un espace</h2>
    <label>
      Nom
      <!-- svelte-ignore a11y_autofocus -->
      <input type="text" bind:value={nom} placeholder="pro" autofocus autocomplete="off" spellcheck="false" />
    </label>
    <label>
      Dossier
      <span class="dossier">
        <input
          type="text"
          value={chemin}
          oninput={(e) => (cheminSaisi = e.currentTarget.value)}
          autocomplete="off"
          spellcheck="false"
        />
        <button type="button" onclick={() => void choisirDossier()}>Choisir</button>
      </span>
    </label>
    <p>Le dossier est créé s'il n'existe pas. Un dossier contenant déjà des notes est repris tel quel.</p>
    <div class="boutons">
      <button type="button" onclick={fermer}>Annuler</button>
      <button type="submit" class="principal" disabled={!valide || enCours}>Ajouter</button>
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
    width: 440px;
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
  .dossier {
    display: flex;
    gap: 6px;
  }
  .dossier input {
    flex: 1;
    min-width: 0;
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
