<script lang="ts">
  import { tr } from "../langue";
  import { s } from "../plateforme";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { onMount } from "svelte";
  import * as api from "../api";
  import { estLienDePartage, nomDeBase, titre } from "../chemins";
  import { enregistrer, etat, ongletActif, pont } from "../etat.svelte";
  import { titreDocument } from "../export";
  import { preparerPartage } from "../partage-note";

  // La note est celle qui était ouverte à l'ouverture du dialogue, même si l'onglet change ensuite.
  const onglet = ongletActif();
  const note = onglet ? { id: onglet.id, espace: onglet.espace, chemin: onglet.chemin } : null;
  const espace = note?.espace ?? etat.espaceActif ?? "";
  const nomNote = note ? titre(nomDeBase(note.chemin)) : "";

  let info = $state<api.EtatPartage | null>(null);
  let erreur = $state<string | null>(null);
  let message = $state<string | null>(null);
  let enCours = $state(false);
  let saisie = $state("");

  const autres = $derived((info?.partages ?? []).filter((p) => p.chemin !== note?.chemin));

  const texte = (e: unknown) => (typeof e === "string" ? e : e instanceof Error ? e.message : String(e));
  const fermer = () => (etat.dialoguePartage = false);

  async function faire(action: () => Promise<void>) {
    if (enCours) return;
    enCours = true;
    erreur = null;
    message = null;
    try {
      await action();
    } catch (e) {
      erreur = texte(e);
    } finally {
      enCours = false;
    }
  }

  const charger = async () => void (info = await api.etatPartage(espace, note?.chemin ?? null));

  onMount(() => void faire(charger));

  /** Copie sans faire échouer l'action : le lien reste affiché si le presse-papiers est refusé. */
  async function copierTexte(valeur: string): Promise<boolean> {
    try {
      await navigator.clipboard.writeText(valeur);
      return true;
    } catch {
      return false;
    }
  }

  const donnerToken = () =>
    faire(async () => {
      const compte = await api.definirTokenPartage(saisie);
      saisie = "";
      await charger();
      message = compte ? tr("Token enregistré dans le Trousseau (compte {0}).", compte) : tr("Token enregistré dans le Trousseau.");
    });

  const retirerToken = () =>
    faire(async () => {
      await api.retirerTokenPartage();
      await charger();
      message = tr("Token retiré du Trousseau. Les liens déjà créés restent en ligne.");
    });

  const publier = () =>
    faire(async () => {
      if (!note) return;
      await enregistrer(note.id);
      const brut = pont.texte(note.id) ?? etat.onglets.find((o) => o.id === note.id)?.contenu;
      if (brut === undefined) throw new Error(tr("la note a été fermée : rouvrez-la pour la partager"));
      const { texte: contenu, images, imagesOmises } = await preparerPartage(note.espace, note.chemin, brut);
      const publication = await api.partagerNote(note.espace, note.chemin, titreDocument(brut, nomNote), contenu, images);
      await charger();
      const copie = publication.nouveau && (await copierTexte(publication.partage.url));
      const phrases = [
        publication.remplace
          ? tr("L'ancien lien n'existait plus sur GitHub : un nouveau lien le remplace.")
          : publication.nouveau
            ? tr("Lien créé.")
            : tr("Lien mis à jour : il affiche la note telle qu'elle est maintenant."),
      ];
      if (copie) phrases.push(tr("Il est copié dans le presse-papiers."));
      if (images.length === 1) phrases.push(tr("Son image est jointe."));
      else if (images.length > 1) phrases.push(tr("Ses {0} images sont jointes.", images.length));
      if (imagesOmises === 1) phrases.push(tr("Une image n'a pas pu être jointe (introuvable, trop lourde ou d'un format non pris en charge)."));
      else if (imagesOmises > 1)
        phrases.push(tr("{0} images n'ont pas pu être jointes (introuvables, trop lourdes ou d'un format non pris en charge).", imagesOmises));
      message = phrases.join(" ");
    });

  const arreter = (chemin: string) =>
    faire(async () => {
      await api.arreterPartage(espace, chemin);
      await charger();
      message = tr("Partage arrêté : le lien ne fonctionne plus.");
    });

  const copier = (url: string) =>
    faire(async () => {
      if (!(await copierTexte(url))) throw new Error(tr("le presse-papiers est inaccessible : sélectionnez le lien pour le copier"));
      message = tr("Lien copié.");
    });

  const ouvrir = (url: string) => faire(() => openUrl(url));
  const TOKENS = "https://github.com/settings/tokens/new?scopes=gist&description=Carnet";
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape") fermer();
  }}
/>

<div class="voile" role="presentation" onclick={fermer}>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
  <div
    class="dialogue"
    role="dialog"
    aria-modal="true"
    aria-labelledby="titre-dialogue-partage"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
  >
    <h2 id="titre-dialogue-partage">{note ? tr("Partager « {0} » par un lien", nomNote) : tr("Notes partagées par un lien")}</h2>

    {#if info && !info.token}
      <p>
        {tr("Carnet publie la note dans un gist secret de votre compte GitHub et vous donne son adresse. Il lui faut pour cela un token GitHub limité au droit « gist », rangé dans le Trousseau de ce Mac.")}
      </p>
      <ul>
        <li>{tr("Token classique : cochez seulement « gist ».")}</li>
        <li>{tr("Token à droits fins : autorisez « Gists » en lecture et écriture.")}</li>
      </ul>
      <div class="actions">
        <button
          type="button"
          onclick={() => ouvrir(TOKENS)}
          disabled={enCours}
        >
          {tr("Créer un token sur GitHub")}
        </button>
      </div>
      <label>
        {tr("Token GitHub")}
        <input
          type="password"
          bind:value={saisie}
          placeholder={tr("ghp_... ou github_pat_...")}
          autocomplete="off"
          spellcheck="false"
          onkeydown={(e) => {
            if (e.key === "Enter" && saisie.trim()) void donnerToken();
          }}
        />
      </label>
    {:else if info && note}
      {#if info.partage}
        <p>{tr("Cette note est partagée. Dernière publication : {0}.", info.partage.date)}</p>
        <div class="champ">
          <span>{tr("Lien de partage")}</span>
          <code>{info.partage.url}</code>
        </div>
        <div class="actions">
          <button type="button" onclick={() => copier(info!.partage!.url)} disabled={enCours}>{tr("Copier le lien")}</button>
          {#if estLienDePartage(info.partage.url)}
            <button type="button" onclick={() => ouvrir(info!.partage!.url)} disabled={enCours}>{tr("Ouvrir")}</button>
          {/if}
          <button type="button" onclick={publier} disabled={enCours}>{tr("Mettre à jour")}</button>
          <button type="button" onclick={() => arreter(note.chemin)} disabled={enCours}>{tr("Arrêter le partage")}</button>
        </div>
        <p>
          {tr("Le lien suit la note : il est mis à jour à chaque synchronisation de l'espace, ou tout de suite avec « Mettre à jour ». Les versions publiées avant restent consultables dans l'historique du gist, jusqu'à l'arrêt du partage.")}
        </p>
      {:else}
        <p>{tr("Carnet publie une copie de cette note dans un gist secret de votre compte GitHub et vous donne son adresse.")}</p>
        <ul>
          <li>{tr("Toute personne qui a le lien peut lire la note, sans compte GitHub.")}</li>
          <li>{tr("La copie est en clair sur GitHub, hors du chiffrement de l'espace.")}</li>
          <li>{tr("Les images de la note partent avec elle, en clair aussi. Les liens vers d'autres notes deviennent du texte.")}</li>
          <li>{tr("Le lien suit la note : vos modifications y arrivent à chaque synchronisation, jusqu'à l'arrêt du partage.")}</li>
        </ul>
      {/if}
    {:else if info && autres.length === 0}
      <p>{tr("Aucune note de cet espace n'est partagée. Ouvrez une note pour la partager.")}</p>
    {/if}

    {#if info?.token && autres.length > 0}
      <div class="champ">
        <span>{note ? tr("Autres notes partagées de cet espace") : tr("Notes partagées de cet espace")}</span>
        <ul class="liste">
          {#each autres as partage (partage.chemin)}
            <li>
              <span class="nom">
                {partage.chemin.replace(/\.md$/i, "")}
                {#if !partage.existe}<em>{tr("(note supprimée, lien toujours en ligne)")}</em>{/if}
              </span>
              <button type="button" onclick={() => copier(partage.url)} disabled={enCours}>{tr("Copier")}</button>
              <button type="button" onclick={() => arreter(partage.chemin)} disabled={enCours}>{tr("Arrêter")}</button>
            </li>
          {/each}
        </ul>
      </div>
    {/if}

    {#if message}<p class="succes" role="status">{message}</p>{/if}
    {#if erreur}<p class="erreur" role="alert">{erreur}</p>{/if}

    <div class="boutons">
      {#if info?.token}
        <button type="button" onclick={retirerToken} disabled={enCours}>{tr("Retirer le token")}</button>
      {/if}
      <span class="ressort"></span>
      <button type="button" onclick={fermer}>{tr("Fermer")}</button>
      {#if info && !info.token}
        <button type="button" class="principal" onclick={donnerToken} disabled={enCours || !saisie.trim()}>
          {tr("Enregistrer le token")}
        </button>
      {:else if info && note && !info.partage}
        <button type="button" class="principal" onclick={publier} disabled={enCours}>{tr("Créer le lien")}</button>
      {/if}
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
    padding-top: 12vh;
    background: rgba(0, 0, 0, 0.3);
  }
  .dialogue {
    width: 540px;
    max-height: 76vh;
    overflow-y: auto;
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
    overflow-wrap: anywhere;
  }
  p,
  ul {
    margin: 0;
    color: var(--texte-discret);
    font-size: 12.5px;
    line-height: 1.5;
  }
  ul {
    padding-left: 18px;
  }
  label,
  .champ {
    display: flex;
    flex-direction: column;
    gap: 4px;
    color: var(--texte-discret);
    font-size: 12px;
  }
  input,
  code {
    padding: 7px 9px;
    border: 1px solid var(--bord);
    border-radius: 6px;
    background: var(--fond-survol);
    color: var(--texte);
    font-family: ui-monospace, "SF Mono", Menlo, monospace;
    font-size: 11px;
    line-height: 1.45;
  }
  input {
    background: var(--fond);
  }
  code {
    word-break: break-all;
    user-select: text;
    -webkit-user-select: text;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  ul.liste {
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  ul.liste li {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .nom {
    flex: 1;
    min-width: 0;
    color: var(--texte);
    overflow-wrap: anywhere;
  }
  .nom em {
    color: var(--erreur-texte);
    font-style: normal;
  }
  .erreur {
    color: var(--erreur-texte);
  }
  .succes {
    color: var(--texte);
  }
  .boutons {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .ressort {
    flex: 1;
  }
</style>
