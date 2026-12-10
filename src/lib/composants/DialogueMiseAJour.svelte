<script lang="ts">
  import { tr } from "../langue";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import * as api from "../api";
  import { etat } from "../etat.svelte";
  import { quitter } from "../synchro.svelte";

  const version = $derived(etat.miseAJour);
  let enCours = $state(false);
  let installee = $state(false);
  let erreur = $state<string | null>(null);

  const fermer = () => {
    if (!enCours) etat.dialogueMiseAJour = false;
  };
  const message = (e: unknown) => (typeof e === "string" ? e : e instanceof Error ? e.message : String(e));

  async function voirLaPage() {
    if (!version) return;
    try {
      await openUrl(version.page);
    } catch (e) {
      erreur = message(e);
    }
  }

  async function installer() {
    if (!version || enCours) return;
    enCours = true;
    erreur = null;
    try {
      await api.installerMiseAJour();
      installee = true;
    } catch (e) {
      erreur = message(e);
    } finally {
      enCours = false;
    }
  }

  async function relancer() {
    try {
      await api.rouvrirApresArret();
    } catch (e) {
      erreur = message(e);
      return;
    }
    // La fermeture habituelle : notes enregistrées et envoyées avant de quitter.
    await quitter();
  }
</script>

<svelte:window onkeydowncapture={(e) => e.key === "Escape" && fermer()} />

{#if version}
  <div class="voile" role="presentation" onclick={fermer}>
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <div
      class="cadre"
      role="dialog"
      tabindex="-1"
      aria-modal="true"
      aria-labelledby="titre-dialogue-version"
      onclick={(e) => e.stopPropagation()}
    >
      <h2 id="titre-dialogue-version">{tr("Nouvelle version de Carnet")}</h2>
      {#if installee}
        <p class="annonce">{tr("La version {0} est installée. Elle sera utilisée au prochain lancement.", version.version)}</p>
        <p>{tr("Relancer enregistre d'abord les notes et envoie ce qui attend, comme à la fermeture.")}</p>
      {:else}
        <p class="annonce">{tr("La version {0} est disponible. Vous utilisez la version {1}.", version.version, version.actuelle)}</p>
        {#if version.archive}
          <p>
            {tr("Carnet la télécharge depuis GitHub, vérifie le fichier reçu, puis remplace l'application. Vos notes et vos réglages ne sont pas touchés. Le système peut redemander certaines autorisations après l'installation.")}
          </p>
        {:else}
          <p>{tr("Cette version ne s'installe pas depuis Carnet sur ce système : téléchargez-la depuis sa page.")}</p>
        {/if}
      {/if}
      {#if enCours}<p role="status">{tr("Téléchargement et vérification en cours...")}</p>{/if}
      {#if erreur}<p class="erreur" role="alert">{erreur}</p>{/if}
      <div class="boutons">
        <button type="button" onclick={voirLaPage} disabled={enCours}>{tr("Voir les nouveautés")}</button>
        <span class="pousse"></span>
        <button type="button" onclick={fermer} disabled={enCours}>{tr("Plus tard")}</button>
        {#if installee}
          <button type="button" class="principal" onclick={relancer}>{tr("Relancer Carnet")}</button>
        {:else if version.archive}
          <button type="button" class="principal" onclick={installer} disabled={enCours}>{tr("Installer")}</button>
        {:else}
          <button type="button" class="principal" onclick={voirLaPage}>{tr("Ouvrir la page de téléchargement")}</button>
        {/if}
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
    padding-top: 12vh;
    background: rgba(0, 0, 0, 0.3);
  }
  .cadre {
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
  p {
    margin: 0;
    color: var(--texte-discret);
    font-size: 12.5px;
    line-height: 1.5;
  }
  .annonce {
    color: var(--texte);
    font-size: 13px;
  }
  .erreur {
    color: var(--erreur-texte);
  }
  .boutons {
    display: flex;
    gap: 8px;
    margin-top: 4px;
  }
  .pousse {
    flex: 1;
  }
</style>
