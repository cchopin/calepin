<script lang="ts">
  import { s } from "../plateforme";
  import { open } from "@tauri-apps/plugin-dialog";
  import * as api from "../api";
  import { ajouterEspace, etat, signaler } from "../etat.svelte";
  import { synchroniser } from "../synchro.svelte";

  let nom = $state("");
  let cheminSaisi = $state<string | null>(null);
  let distant = $state("");
  let token = $state("");
  let enCours = $state(false);

  const https = $derived(distant.trim().startsWith("https://"));

  // Tant que le chemin n'a pas été modifié à la main, il suit le nom.
  // Avec un dépôt qui réunit déjà plusieurs espaces, le nouvel espace y est proposé.
  let base = $state({ dossier: "~/Carnet", partage: false, distant: null as string | null });
  api.dossierDesEspaces().then((b) => (base = b), () => {});
  const chemin = $derived(cheminSaisi ?? (nom.trim() ? `${base.dossier}/${nom.trim()}` : ""));
  const dansLeDepot = $derived(base.partage && chemin.startsWith(`${base.dossier}/`));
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
    // Dans le dépôt des notes, l'espace suit ce dépôt : aucune adresse à lui donner.
    const adresse = dansLeDepot ? null : distant.trim() || null;
    const reussi = await ajouterEspace(nom, chemin, adresse, adresse && https && token ? token : null);
    enCours = false;
    if (!reussi) return;
    fermer();
    if (etat.espaceActif) void synchroniser(etat.espaceActif, true);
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
    {#if dansLeDepot}
      <p>
        Cet espace est rangé dans le dépôt de vos notes{#if base.distant}{" "}(<span class="adresse">{base.distant}</span>){/if} :
        il est synchronisé avec les autres espaces et apparaîtra sur {s("vos autres Mac")}. Aucune adresse à donner.
      </p>
    {:else}
      {#if base.partage && chemin.trim() !== ""}
        <p class="alerte">
          Ce dossier est hors du dépôt de vos notes ({base.dossier}) : l'espace restera sur {s("ce Mac")}, sauf si vous lui
          donnez son propre dépôt distant.
        </p>
      {/if}
      <label>
        Dépôt distant (facultatif)
        <input
          type="text"
          bind:value={distant}
          placeholder="git@github.com:compte/notes.git"
          autocomplete="off"
          spellcheck="false"
        />
      </label>
      {#if https}
        <label>
          Token GitHub (facultatif)
          <input type="password" bind:value={token} autocomplete="off" spellcheck="false" />
        </label>
        <p>Le token est rangé dans le {s("Trousseau de macOS")}. Carnet ne l'écrit dans aucun fichier.</p>
      {/if}
      <p>
        Avec une adresse, le dépôt est cloné si le dossier est vide ; sinon le dossier est relié au dépôt et les
        notes des deux côtés sont réunies. Sans adresse, les versions restent sur {s("ce Mac")}.
      </p>
    {/if}
    <div class="boutons">
      <button type="button" onclick={fermer}>Annuler</button>
      <button type="submit" class="principal" disabled={!valide || enCours}>
        {enCours ? "Préparation..." : "Ajouter"}
      </button>
    </div>
  </form>
</div>

<style>
  .adresse {
    font-family: ui-monospace, "SF Mono", Menlo, monospace;
    font-size: 0.95em;
  }
  p.alerte {
    color: var(--erreur-texte);
  }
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
