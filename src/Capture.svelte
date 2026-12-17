<script lang="ts">
  import { tr } from "./lib/langue";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount } from "svelte";
  import * as api from "./lib/api";

  const CLE_ESPACE = "capture-espace";
  const CLE_BROUILLON = "capture-brouillon";

  // Le texte en cours traverse le rechargement qui suit un changement de langue.
  let texte = $state(sessionStorage.getItem(CLE_BROUILLON) ?? "");
  sessionStorage.removeItem(CLE_BROUILLON);
  let espaces = $state<api.Espace[]>([]);
  let espace = $state("");
  let erreur = $state<string | null>(null);
  let envoi = $state(false);
  let champ: HTMLTextAreaElement;

  async function preparer() {
    erreur = null;
    try {
      const config = await api.lireConfig();
      espaces = config.espaces;
      const memorise = localStorage.getItem(CLE_ESPACE);
      espace = (espaces.find((e) => e.id === memorise) ?? espaces.find((e) => e.id === config.espace_actif) ?? espaces[0])?.id ?? "";
    } catch (e) {
      erreur = String(e);
    }
    champ?.focus();
  }

  const fermer = () => void api.fermerCapture();

  async function ajouter() {
    if (envoi || texte.trim() === "" || espace === "") return;
    envoi = true;
    erreur = null;
    try {
      await api.capturer(espace, texte);
      localStorage.setItem(CLE_ESPACE, espace);
      texte = "";
      fermer();
    } catch (e) {
      erreur = String(e);
    } finally {
      envoi = false;
    }
  }

  function touche(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      fermer();
    } else if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) {
      e.preventDefault();
      void ajouter();
    }
  }

  onMount(() => {
    void preparer();
    const ecoutes = [
      listen("capture-ouverte", () => void preparer()),
      listen("langue-changee", () => {
        sessionStorage.setItem(CLE_BROUILLON, texte);
        location.reload();
      }),
      // Un clic ailleurs referme la fenêtre ; le texte en cours est gardé pour la prochaine fois.
      getCurrentWindow().onFocusChanged(({ payload: active }) => {
        if (!active) fermer();
      }),
    ];
    return () => ecoutes.forEach((e) => void e.then((arreter) => arreter()));
  });
</script>

<svelte:window onkeydown={touche} />

<div class="capture">
  <textarea bind:this={champ} bind:value={texte} placeholder={tr("Une idée, une tâche, un lien...")} spellcheck="true"></textarea>
  {#if erreur}<p class="erreur" role="alert">{erreur}</p>{/if}
  <div class="pied">
    {#if espaces.length === 0}
      <span>{tr("Aucun espace : ouvrez Carnet pour en créer un.")}</span>
    {:else}
      <label>
        <span>{tr("Inbox de")}</span>
        <select bind:value={espace}>
          {#each espaces as e (e.id)}<option value={e.id}>{e.nom}</option>{/each}
        </select>
      </label>
    {/if}
    <span class="aide">{tr("Cmd Entrée")}</span>
    <button class="principal" disabled={envoi || texte.trim() === "" || espace === ""} onclick={() => void ajouter()}>{tr("Ajouter")}</button>
  </div>
</div>

<style>
  :global(html),
  :global(body) {
    height: 100%;
    margin: 0;
    overflow: hidden;
  }
  .capture {
    height: 100vh;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    background: var(--fond);
    border: 1px solid var(--bord);
  }
  textarea {
    flex: 1;
    min-height: 0;
    resize: none;
    padding: 8px 10px;
    font: inherit;
    line-height: 1.5;
    color: var(--texte);
    background: var(--fond);
    border: 1px solid var(--bord);
    border-radius: 6px;
    user-select: text;
    -webkit-user-select: text;
  }
  .pied {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--texte-discret);
  }
  label {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-right: auto;
  }
  .aide {
    margin-left: auto;
  }
  label + .aide {
    margin-left: 0;
  }
  .erreur {
    margin: 0;
    font-size: 12px;
    color: var(--erreur-texte);
  }
</style>
