<script lang="ts">
  import { tr } from "../langue";
  import { s } from "../plateforme";
  import { open, save } from "@tauri-apps/plugin-dialog";
  import { onMount, untrack } from "svelte";
  import * as api from "../api";
  import { etat } from "../etat.svelte";
  import { synchro, synchroniser } from "../synchro.svelte";

  // Copie locale : la prop se vide quand le dialogue se ferme.
  const { espace: recu }: { espace: string } = $props();
  const espace = untrack(() => recu);
  const nom = etat.espaces.find((e) => e.id === espace)?.nom ?? "";

  let info = $state<api.InfoChiffrement | null>(null);
  let erreur = $state<string | null>(null);
  let message = $state<string | null>(null);
  let enCours = $state(false);
  /** Vrai juste après l'activation : la sauvegarde de la clé est mise en avant. */
  let nouvelle = $state(false);
  let compris = $state(false);
  let cle = $state<string | null>(null);
  let saisie = $state("");

  const texte = (e: unknown) => (typeof e === "string" ? e : e instanceof Error ? e.message : String(e));
  const fermer = () => (synchro.chiffrement = null);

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

  onMount(() => void faire(async () => void (info = await api.etatChiffrement(espace))));

  const activer = () =>
    faire(async () => {
      info = await api.activerChiffrement(espace);
      nouvelle = true;
      void synchroniser(espace);
    });

  const afficher = () =>
    faire(async () => {
      cle = cle === null ? await api.cleChiffrement(espace) : null;
    });

  const copier = () =>
    faire(async () => {
      await navigator.clipboard.writeText(await api.cleChiffrement(espace));
      message = tr("Clé copiée. Collez-la dans votre gestionnaire de mots de passe, puis videz le presse-papiers.");
    });

  const enregistrer = () =>
    faire(async () => {
      const chemin = await save({
        title: tr("Enregistrer la clé de chiffrement"),
        defaultPath: `cle-carnet-${nom || espace}.txt`,
      });
      if (!chemin) return;
      await api.exporterCle(espace, chemin);
      message = tr("Clé enregistrée. Rangez ce fichier hors de ce Mac, il n'est pas protégé par un mot de passe.");
    });

  const deverrouiller = (fichier: string | null) =>
    faire(async () => {
      info = await api.deverrouillerEspace(espace, fichier ? null : saisie, fichier);
      saisie = "";
      message = tr("Espace déverrouillé : les notes sont de nouveau lisibles sur ce Mac.");
      void synchroniser(espace, true);
    });

  async function importer() {
    const fichier = await open({ title: tr("Choisir le fichier de la clé"), multiple: false, directory: false });
    if (typeof fichier === "string") await deverrouiller(fichier);
  }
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
    aria-labelledby="titre-dialogue-chiffrement"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
  >
    <h2 id="titre-dialogue-chiffrement">{tr("Chiffrement de l'espace {0}", nom)}</h2>

    {#if info?.etat === "clair"}
      <p>
        {tr("Une fois le chiffrement activé, le contenu de vos notes et de vos images est chiffré avant d'être envoyé sur le dépôt distant. Sur ce Mac, rien ne change : les notes restent des fichiers Markdown lisibles.")}
      </p>
      <ul>
        <li>{tr("Les noms des fichiers et des dossiers restent visibles sur le dépôt distant.")}</li>
        <li>{tr("La clé est créée sur ce Mac et rangée dans le Trousseau. Pensez à la sauvegarder.")}</li>
        <li>{tr("Le chiffrement ne se désactive pas depuis Carnet.")}</li>
      </ul>
      {#if info.deja_envoye}
        <p class="alerte" role="alert">
          {tr("Des notes de cet espace ont déjà été envoyées en clair. Leurs anciennes versions resteront lisibles dans l'historique du dépôt distant : seules les versions à venir seront chiffrées. Pour un historique entièrement chiffré, repartez d'un dépôt distant vide.")}
        </p>
        <label class="case">
          <input type="checkbox" bind:checked={compris} />
          {tr("J'ai compris que les versions déjà envoyées restent lisibles")}
        </label>
      {/if}
    {:else if info?.etat === "actif"}
      {#if nouvelle}
        <p class="succes" role="status">
          {tr("Chiffrement activé. Sauvegardez la clé maintenant : sans elle, la copie de vos notes sur le dépôt distant est illisible, et aucun autre Mac ne pourra ouvrir cet espace.")}
        </p>
      {:else}
        <p>
          {tr("Cet espace est chiffré : son contenu est illisible sur le dépôt distant. La clé est dans le Trousseau de ce Mac.")}
        </p>
      {/if}
      <div class="champ">
        <span>{tr("Clé publique (visible sur le dépôt distant)")}</span>
        <code>{info.destinataire}</code>
      </div>
      {#if cle}
        <div class="champ">
          <span>{tr("Clé secrète (à ne montrer à personne)")}</span>
          <code class="secret">{cle}</code>
        </div>
      {/if}
      <div class="actions">
        <button type="button" onclick={afficher} disabled={enCours}>{cle ? tr("Masquer la clé") : tr("Afficher la clé")}</button>
        <button type="button" onclick={copier} disabled={enCours}>{tr("Copier la clé")}</button>
        <button type="button" onclick={enregistrer} disabled={enCours}>{tr("Enregistrer dans un fichier...")}</button>
      </div>
      <p>
        {tr("Pour ouvrir cet espace sur un autre Mac, ajoutez-le dans Carnet à partir de son dépôt distant, puis donnez cette clé quand Carnet la demande.")}
      </p>
    {:else if info?.etat === "verrouille"}
      <p>
        {tr("Cet espace est chiffré et sa clé n'est pas dans le Trousseau de ce Mac. Tant qu'elle manque, les notes sont illisibles et rien n'est synchronisé.")}
      </p>
      <label>
        {tr("Clé de l'espace")}
        <textarea
          bind:value={saisie}
          rows="4"
          placeholder={tr("AGE-SECRET-KEY-PQ-1...")}
          autocomplete="off"
          spellcheck="false"
        ></textarea>
      </label>
    {/if}

    {#if message}<p class="succes" role="status">{message}</p>{/if}
    {#if erreur}<p class="erreur" role="alert">{erreur}</p>{/if}

    <div class="boutons">
      {#if info?.etat === "verrouille"}
        <button type="button" onclick={importer} disabled={enCours}>{tr("Lire un fichier de clé...")}</button>
      {/if}
      <span class="ressort"></span>
      <button type="button" onclick={fermer}>{info?.etat === "actif" ? tr("Fermer") : tr("Annuler")}</button>
      {#if info?.etat === "clair"}
        <button type="button" class="principal" onclick={activer} disabled={enCours || (info.deja_envoye && !compris)}>
          {tr("Activer le chiffrement")}
        </button>
      {:else if info?.etat === "verrouille"}
        <button
          type="button"
          class="principal"
          onclick={() => deverrouiller(null)}
          disabled={enCours || !saisie.trim()}
        >
          {tr("Déverrouiller")}
        </button>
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
  label.case {
    flex-direction: row;
    align-items: center;
    gap: 8px;
    color: var(--texte);
  }
  textarea,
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
  textarea {
    resize: vertical;
    background: var(--fond);
  }
  code {
    max-height: 62px;
    overflow-y: auto;
    word-break: break-all;
    user-select: text;
    -webkit-user-select: text;
  }
  code.secret {
    max-height: 110px;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .alerte,
  .erreur {
    color: var(--erreur-texte);
  }
  .alerte {
    padding: 8px 10px;
    border: 1px solid var(--erreur-bord);
    border-radius: 6px;
    background: var(--erreur-fond);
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
