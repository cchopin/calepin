<script lang="ts">
  import { touches, tr, type ReglageLangue } from "../langue";
  import * as api from "../api";
  import { changerLangue, etat } from "../etat.svelte";
  import { depuisFrappe, lisible } from "../raccourcis";

  let minutes = $state(etat.inactiviteMinutes);
  let raccourci = $state(etat.raccourciReunion);
  let espaceReunions = $state(etat.espaceReunions ?? "");
  let lancement = $state(etat.lancementSession);
  let rappel = $state(etat.rappelActions);
  let versions = $state(etat.verifierVersions);
  let langue = $state<ReglageLangue>(etat.langue);
  /** Vrai pendant qu'on attend la frappe du nouveau raccourci. */
  let saisie = $state(false);
  let enCours = $state(false);
  let erreur = $state<string | null>(null);

  const fermer = () => (etat.dialogueReglages = false);

  function surTouche(e: KeyboardEvent) {
    if (saisie) {
      e.preventDefault();
      e.stopPropagation();
      if (e.key === "Escape") {
        saisie = false;
        return;
      }
      const trouve = depuisFrappe(e);
      if (trouve) {
        raccourci = trouve;
        saisie = false;
      }
      return;
    }
    if (e.key === "Escape") fermer();
  }

  async function valider(e: SubmitEvent) {
    e.preventDefault();
    if (enCours) return;
    if (!Number.isFinite(minutes) || minutes < 1 || minutes > 240) {
        erreur = tr("Le délai va de 1 à 240 minutes.");
        return;
    }
    enCours = true;
    erreur = null;
    try {
      const config = await api.definirReglages({
        inactiviteMinutes: Math.round(minutes),
        raccourciReunion: raccourci,
        espaceReunions: espaceReunions || null,
        lancementSession: lancement,
        rappelActions: rappel,
        verifierVersions: versions,
      });
      etat.inactiviteMinutes = config.inactivite_minutes;
      etat.raccourciReunion = config.raccourci_reunion;
      etat.espaceReunions = config.espace_reunions;
      etat.lancementSession = config.lancement_session;
      etat.rappelActions = config.rappel_actions;
      etat.verifierVersions = config.verifier_versions;
      fermer();
      if (langue !== etat.langue) await changerLangue(langue);
    } catch (e) {
      erreur = typeof e === "string" ? e : String(e);
    } finally {
      enCours = false;
    }
  }
</script>

<svelte:window onkeydowncapture={surTouche} />

<div class="voile" role="presentation" onclick={fermer}>
  <!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role, a11y_click_events_have_key_events -->
  <form
    role="dialog"
    aria-modal="true"
    aria-labelledby="titre-dialogue-reglages"
    onsubmit={valider}
    onclick={(e) => e.stopPropagation()}
  >
    <h2 id="titre-dialogue-reglages">{tr("Réglages")}</h2>

    <label>
      {tr("Synchronisation automatique après")}
      <span class="ligne">
        <input type="number" min="1" max="240" step="1" bind:value={minutes} required />
        {tr("minutes sans modification")}
      </span>
    </label>

    <div class="champ">
      {tr("Raccourci de la note de réunion")}
      <span class="ligne">
        <kbd class:attente={saisie}>{saisie ? tr("Tapez le raccourci") : raccourci ? touches(lisible(raccourci)) : tr("Aucun")}</kbd>
        <button type="button" onclick={() => (saisie = !saisie)}>{saisie ? tr("Annuler") : tr("Modifier")}</button>
        {#if raccourci && !saisie}
          <button type="button" onclick={() => (raccourci = "")}>{tr("Retirer")}</button>
        {/if}
      </span>
      <p>{tr("Il fonctionne même quand Carnet est en arrière-plan, et passe alors avant celui des autres applications.")}</p>
    </div>

    <label>
      {tr("Espace des notes de réunion")}
      <select bind:value={espaceReunions}>
        <option value="">{tr("Automatique (espace pro, sinon l'espace affiché)")}</option>
        {#each etat.espaces as espace (espace.id)}
          <option value={espace.id}>{espace.nom}</option>
        {/each}
      </select>
    </label>

    <label class="case">
      <input type="checkbox" bind:checked={lancement} />
      {tr("Lancer Carnet à l'ouverture de session")}
    </label>
    <p>
      {tr("Carnet démarre alors sans fenêtre et reste dans la barre de menus : la capture rapide est toujours disponible. Fermer la fenêtre ne quitte plus Carnet, Cmd+Q le quitte.")}
    </p>

    <label class="case">
      <input type="checkbox" bind:checked={rappel} />
      {tr("Rappeler le matin les actions du jour et en retard")}
    </label>
    <p>{tr("Une notification de macOS, une fois par jour à partir de 8 heures, si Carnet est lancé.")}</p>

    <label class="case">
      <input type="checkbox" bind:checked={versions} />
      {tr("Chercher les nouvelles versions au lancement")}
    </label>
    <p>
      {tr("Carnet interroge alors GitHub, sans rien envoyer d'autre que la demande, et propose l'installation. Rien ne s'installe sans votre accord. Le menu Aide permet aussi de chercher à la demande.")}
    </p>

    <label>
      {tr("Langue")}
      <select bind:value={langue}>
        <option value="systeme">{tr("Langue du système")}</option>
        <option value="fr">Français</option>
        <option value="en">English</option>
      </select>
    </label>
    <p>{tr("Le changement est immédiat. Vos notes ne sont pas traduites.")}</p>

    {#if erreur}<p class="erreur" role="alert">{erreur}</p>{/if}
    <div class="boutons">
      <button type="button" onclick={fermer}>{tr("Annuler")}</button>
      <button type="submit" class="principal" disabled={enCours || saisie}>{tr("Enregistrer")}</button>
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
    padding-top: 12vh;
    background: rgba(0, 0, 0, 0.3);
  }
  form {
    width: 480px;
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    background: var(--fond);
    border: 1px solid var(--bord);
    border-radius: 10px;
    box-shadow: 0 12px 40px rgba(0, 0, 0, 0.3);
  }
  h2 {
    margin: 0;
    font-size: 15px;
  }
  label,
  .champ {
    display: flex;
    flex-direction: column;
    gap: 5px;
    color: var(--texte-discret);
  }
  .ligne {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--texte);
  }
  input[type="number"] {
    width: 70px;
    padding: 5px 8px;
    border: 1px solid var(--bord);
    border-radius: 6px;
    background: var(--fond);
    color: var(--texte);
    font: inherit;
  }
  select {
    padding: 5px 8px;
    border: 1px solid var(--bord);
    border-radius: 6px;
    background: var(--fond);
    color: var(--texte);
    font: inherit;
  }
  kbd {
    min-width: 110px;
    padding: 4px 10px;
    border: 1px solid var(--bord);
    border-radius: 6px;
    background: var(--fond-survol);
    color: var(--texte);
    font: inherit;
    text-align: center;
  }
  kbd.attente {
    border-color: var(--accent);
    color: var(--texte-discret);
  }
  .case {
    flex-direction: row;
    align-items: center;
    gap: 8px;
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
