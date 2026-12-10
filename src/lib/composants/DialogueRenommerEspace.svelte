<script lang="ts">
  import { tr } from "../langue";
  import { couleurEspace, ICONES_ESPACE, iconeEspace, initiale } from "../espaces";
  import { definirIconeEspaceActif, etat, renommerEspaceActif } from "../etat.svelte";
  import Icone from "./Icone.svelte";

  const espace = etat.espaces.find((e) => e.id === etat.espaceActif);
  let nom = $state(espace?.nom ?? "");
  const iconeAvant = iconeEspace(espace?.icone);
  let icone = $state<string | null>(iconeAvant);
  let erreur = $state("");
  let enCours = $state(false);

  const fermer = () => (etat.dialogueRenommerEspace = false);

  async function valider(e: SubmitEvent) {
    e.preventDefault();
    if (enCours) return;
    enCours = true;
    let refus = icone === iconeAvant ? null : await definirIconeEspaceActif(icone);
    if (!refus && nom.trim() !== espace?.nom) refus = await renommerEspaceActif(nom);
    enCours = false;
    if (refus) erreur = refus;
    else fermer();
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
    aria-labelledby="titre-renommer-espace"
    onsubmit={valider}
    onclick={(e) => e.stopPropagation()}
  >
    <h2 id="titre-renommer-espace">{tr("Nom et icône de l'espace")}</h2>
    <label>
      {tr("Nom")}
      <!-- svelte-ignore a11y_autofocus -->
      <input
        type="text"
        bind:value={nom}
        oninput={() => (erreur = "")}
        onfocus={(e) => e.currentTarget.select()}
        autofocus
        autocomplete="off"
        spellcheck="false"
      />
    </label>
    <div class="champ">
      {tr("Icône")}
      <div class="icones" role="radiogroup" aria-label={tr("Icône de l'espace")}>
        <button
          type="button"
          role="radio"
          aria-checked={icone === null}
          title={tr("Initiale du nom")}
          style:--couleur={couleurEspace(espace?.id ?? "")}
          onclick={() => (icone = null)}
        >
          {initiale(nom)}
        </button>
        {#each ICONES_ESPACE as [identifiant, libelle] (identifiant)}
          <button
            type="button"
            role="radio"
            aria-checked={icone === identifiant}
            aria-label={libelle}
            title={libelle}
            style:--couleur={couleurEspace(espace?.id ?? "")}
            onclick={() => (icone = identifiant)}
          >
            <Icone nom={identifiant} taille={16} />
          </button>
        {/each}
      </div>
    </div>
    <p>
      {tr("Seul le nom affiché change : le dossier et le dépôt distant restent les mêmes. Les liens écrits avec l'ancien nom sont corrigés dans tous les espaces.")}
    </p>
    {#if erreur}<p class="erreur" role="alert">{erreur}</p>{/if}
    <div class="boutons">
      <button type="button" onclick={fermer}>{tr("Annuler")}</button>
      <button type="submit" class="principal" disabled={enCours || nom.trim() === ""}>{tr("Enregistrer")}</button>
    </div>
  </form>
</div>

<style>
  .champ {
    display: flex;
    flex-direction: column;
    gap: 6px;
    color: var(--texte-discret);
  }
  .icones {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .icones button {
    width: 30px;
    height: 30px;
    display: grid;
    place-items: center;
    padding: 0;
    border: 1px solid var(--bord);
    border-radius: 7px;
    background: transparent;
    color: var(--texte-discret);
    font-weight: 700;
    font-size: 12px;
  }
  .icones button:hover {
    color: var(--texte);
    background: var(--fond-survol);
  }
  .icones button[aria-checked="true"] {
    border-color: transparent;
    background: var(--couleur);
    color: #fff;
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
    width: 340px;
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
  input {
    width: 100%;
    padding: 4px 8px;
    border: 1px solid var(--bord);
    border-radius: 6px;
    background: var(--fond);
    color: var(--texte);
  }
  p {
    margin: 0;
    color: var(--texte-discret);
    font-size: 12px;
  }
  .erreur {
    color: var(--danger, #e5484d);
  }
  .boutons {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
