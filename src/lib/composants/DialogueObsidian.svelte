<script lang="ts">
  import { tr } from "../langue";
  import { open } from "@tauri-apps/plugin-dialog";
  import * as api from "../api";
  import { etat, importerObsidian, signaler } from "../etat.svelte";
  import { suivreNouvelEspace } from "../synchro.svelte";

  let coffre = $state("");
  let nomSaisi = $state<string | null>(null);
  let cheminSaisi = $state<string | null>(null);
  let enCours = $state(false);
  let bilan = $state<api.BilanObsidian | null>(null);

  // Le nom suit celui du coffre, et le dossier suit le nom, tant qu'ils ne sont pas modifiés.
  let base = $state({ dossier: "~/Carnet", partage: false, distant: null as string | null });
  api.dossierDesEspaces().then((b) => (base = b), () => {});
  const nom = $derived(nomSaisi ?? coffre.split(/[/\\]/).filter(Boolean).pop() ?? "");
  const chemin = $derived(cheminSaisi ?? (nom.trim() ? `${base.dossier}/${nom.trim()}` : ""));
  const dansLeDepot = $derived(base.partage && chemin.startsWith(`${base.dossier}/`));
  const valide = $derived(coffre.trim() !== "" && nom.trim() !== "" && chemin.trim() !== "");

  const aVerifier = $derived(
    bilan
      ? [
          { titre: tr("Images ou fichiers absents du coffre"), liste: bilan.introuvables },
          { titre: tr("Notes dont l'encodage n'est pas UTF-8, copiées sans conversion"), liste: bilan.illisibles },
          { titre: tr("Notes de plus de 20 Mo, copiées sans conversion"), liste: bilan.demesurees },
          { titre: tr("Modèles illisibles ou trop longs, non copiés"), liste: bilan.non_repris },
          { titre: tr("Fichiers de plus de 100 Mo, que GitHub refuse"), liste: bilan.trop_gros },
        ].filter((r) => r.liste.length > 0)
      : [],
  );

  function fermer() {
    if (!enCours) etat.dialogueObsidian = false;
  }

  async function choisir(titre: string, retenir: (dossier: string) => void) {
    try {
      const choix = await open({ directory: true, canCreateDirectories: true, title: titre });
      if (typeof choix === "string") retenir(choix);
    } catch (e) {
      signaler(e);
    }
  }

  async function valider(e: SubmitEvent) {
    e.preventDefault();
    if (bilan) return fermer();
    if (!valide || enCours) return;
    enCours = true;
    // L'erreur d'un essai précédent ne doit pas rester affichée après une réussite.
    etat.erreur = null;
    bilan = await importerObsidian(coffre, nom, chemin);
    enCours = false;
    if (bilan && etat.espaceActif) suivreNouvelEspace(etat.espaceActif);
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
    aria-labelledby="titre-dialogue-obsidian"
    onsubmit={valider}
    onclick={(e) => e.stopPropagation()}
  >
    {#if bilan}
      <h2 id="titre-dialogue-obsidian">{tr("Import terminé")}</h2>
      <dl>
        <dt>{tr("Notes")}</dt>
        <dd>{bilan.notes}</dd>
        <dt>{tr("Dont notes quotidiennes rangées dans le journal")}</dt>
        <dd>{bilan.journal}</dd>
        <dt>{tr("Images et autres fichiers")}</dt>
        <dd>{bilan.pieces}</dd>
        <dt>{tr("Modèles")}</dt>
        <dd>{bilan.modeles}</dd>
        <dt>{tr("Liens et images réécrits")}</dt>
        <dd>{bilan.liens}</dd>
        {#if bilan.inclusions > 0}
          <dt>{tr("Dont notes incluses, devenues de simples liens")}</dt>
          <dd>{bilan.inclusions}</dd>
        {/if}
        {#if bilan.ignores > 0}
          <dt>{tr("Liens symboliques laissés de côté")}</dt>
          <dd>{bilan.ignores}</dd>
        {/if}
      </dl>
      {#each aVerifier as rubrique (rubrique.titre)}
        <details>
          <summary>{rubrique.titre} ({rubrique.liste.length})</summary>
          <ul>
            {#each rubrique.liste as element, i (i)}<li>{element}</li>{/each}
          </ul>
        </details>
      {/each}
      <p>{tr("Votre coffre Obsidian n'a pas été modifié. Gardez-le le temps de vérifier vos notes.")}</p>
      <div class="boutons">
        <!-- svelte-ignore a11y_autofocus -->
        <button type="submit" class="principal" autofocus>{tr("Fermer")}</button>
      </div>
    {:else}
      <h2 id="titre-dialogue-obsidian">{tr("Importer un coffre Obsidian")}</h2>
      <p>{tr("Les notes et les fichiers sont copiés dans un nouvel espace. Le coffre n'est pas modifié.")}</p>
      <label>
        {tr("Coffre Obsidian")}
        <span class="dossier">
          <!-- svelte-ignore a11y_autofocus -->
          <input type="text" bind:value={coffre} autofocus autocomplete="off" spellcheck="false" />
          <button type="button" onclick={() => void choisir(tr("Coffre Obsidian"), (d) => (coffre = d))}>{tr("Choisir")}</button>
        </span>
      </label>
      <label>
        {tr("Nom")}
        <input type="text" value={nom} oninput={(e) => (nomSaisi = e.currentTarget.value)} autocomplete="off" spellcheck="false" />
      </label>
      <label>
        {tr("Dossier")}
        <span class="dossier">
          <input type="text" value={chemin} oninput={(e) => (cheminSaisi = e.currentTarget.value)} autocomplete="off" spellcheck="false" />
          <button type="button" onclick={() => void choisir(tr("Dossier de l'espace"), (d) => (cheminSaisi = d))}>{tr("Choisir")}</button>
        </span>
      </label>
      {#if dansLeDepot}
        <p>
          {tr("Cet espace sera rangé dans le dépôt de vos notes : tout le coffre sera envoyé avec elles à la prochaine synchronisation.")}
          {#if base.distant}<span class="adresse">{base.distant}</span>{/if}
        </p>
      {/if}
      <div class="boutons">
        <button type="button" onclick={fermer} disabled={enCours}>{tr("Annuler")}</button>
        <button type="submit" class="principal" disabled={!valide || enCours}>
          {enCours ? tr("Import en cours...") : tr("Importer")}
        </button>
      </div>
    {/if}
  </form>
</div>

<style>
  .adresse {
    font-family: ui-monospace, "SF Mono", Menlo, monospace;
    font-size: 0.95em;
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
    width: 460px;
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
  dl {
    margin: 0;
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 4px 12px;
  }
  dd {
    margin: 0;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  details ul {
    max-height: 160px;
    overflow-y: auto;
    margin: 6px 0 0;
    padding-left: 18px;
    font-size: 12px;
    overflow-wrap: anywhere;
    user-select: text;
  }
  .boutons {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
