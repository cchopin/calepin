<script lang="ts">
  import { tr } from "../langue";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { nomDeBase } from "../chemins";
  import { compteRendu, lienMailto } from "../compte-rendu";
  import { etat, ongletActif, pont } from "../etat.svelte";

  const onglet = ongletActif();
  const brouillon = compteRendu(onglet ? (pont.texte(onglet.id) ?? onglet.contenu) : "", nomDeBase(onglet?.chemin ?? ""));

  let objet = $state(brouillon.objet);
  let corps = $state(brouillon.corps);
  let message = $state<string | null>(null);

  const fermer = () => (etat.dialogueCompteRendu = false);

  async function copier() {
    try {
      await navigator.clipboard.writeText(`Objet : ${objet}\n\n${corps}`);
      message = tr("Brouillon copié dans le presse-papiers.");
    } catch {
      message = tr("La copie a échoué.");
    }
  }

  async function envoyer() {
    try {
      await openUrl(lienMailto({ objet, corps }));
      fermer();
    } catch (e) {
      message = tr("La messagerie n'a pas pu être ouverte : {0}", typeof e === "string" ? e : String(e));
    }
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
    aria-labelledby="titre-dialogue-compte-rendu"
    onclick={(e) => e.stopPropagation()}
  >
    <h2 id="titre-dialogue-compte-rendu">{tr("Compte rendu par mail")}</h2>
    <label>
      {tr("Objet")}
      <input type="text" bind:value={objet} spellcheck="false" />
    </label>
    <label>
      {tr("Message")}
      <textarea bind:value={corps} rows="14" spellcheck="false"></textarea>
    </label>
    <p>
      {tr("Le brouillon reprend les sections « Décisions » et « Actions » de la note. Rien n'est envoyé : la messagerie s'ouvre sur un brouillon, à vous d'ajouter les destinataires.")}
    </p>
    {#if message}<p role="status">{message}</p>{/if}
    <div class="boutons">
      <button onclick={fermer}>{tr("Fermer")}</button>
      <button onclick={() => void copier()}>{tr("Copier")}</button>
      <button class="principal" onclick={() => void envoyer()}>{tr("Ouvrir dans la messagerie")}</button>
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
    padding-top: 8vh;
    background: rgba(0, 0, 0, 0.3);
  }
  .dialogue {
    width: min(600px, 92vw);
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
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    color: var(--texte-discret);
  }
  label input,
  textarea {
    color: var(--texte);
  }
  textarea {
    padding: 8px;
    border: 1px solid var(--bord);
    border-radius: 6px;
    background: var(--fond);
    font: inherit;
    line-height: 1.5;
    resize: vertical;
    max-height: 50vh;
    user-select: text;
    -webkit-user-select: text;
  }
  p {
    margin: 0;
    color: var(--texte-discret);
    font-size: 12px;
    line-height: 1.5;
  }
  .boutons {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
