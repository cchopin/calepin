<script lang="ts">
  import { tr } from "./lib/langue";
  import { onMount } from "svelte";
  import BarreEtat from "./lib/composants/BarreEtat.svelte";
  import BarreLaterale from "./lib/composants/BarreLaterale.svelte";
  import DialogueCompteRendu from "./lib/composants/DialogueCompteRendu.svelte";
  import DialogueConflits from "./lib/composants/DialogueConflits.svelte";
  import DialogueChiffrement from "./lib/composants/DialogueChiffrement.svelte";
  import DialoguePartage from "./lib/composants/DialoguePartage.svelte";
  import DialogueDistant from "./lib/composants/DialogueDistant.svelte";
  import DialogueHistorique from "./lib/composants/DialogueHistorique.svelte";
  import DialogueEspace from "./lib/composants/DialogueEspace.svelte";
  import DialogueMiseAJour from "./lib/composants/DialogueMiseAJour.svelte";
  import DialogueObsidian from "./lib/composants/DialogueObsidian.svelte";
  import DialogueRaccourcis from "./lib/composants/DialogueRaccourcis.svelte";
  import DialogueRenommerEspace from "./lib/composants/DialogueRenommerEspace.svelte";
  import DialogueReglages from "./lib/composants/DialogueReglages.svelte";
  import DialogueJournal from "./lib/composants/DialogueJournal.svelte";
  import DialogueReunion from "./lib/composants/DialogueReunion.svelte";
  import DialogueSecrets from "./lib/composants/DialogueSecrets.svelte";
  import DialogueTableau from "./lib/composants/DialogueTableau.svelte";
  import Editeur from "./lib/composants/Editeur.svelte";
  import FilAriane from "./lib/composants/FilAriane.svelte";
  import Icone from "./lib/composants/Icone.svelte";
  import MenuContextuel from "./lib/composants/MenuContextuel.svelte";
  import Onglets from "./lib/composants/Onglets.svelte";
  import Palette from "./lib/composants/Palette.svelte";
  import Recherche from "./lib/composants/Recherche.svelte";
  import Retroliens from "./lib/composants/Retroliens.svelte";
  import VueTags from "./lib/composants/VueTags.svelte";
  import VueActions from "./lib/composants/VueActions.svelte";
  import { creerEspacesParDefaut, etat, initialiser, ouvrirEspaceExemple } from "./lib/etat.svelte";
  import { garderLeClavier } from "./lib/modales";
  import { demarrer, synchro } from "./lib/synchro.svelte";

  onMount(() => {
    void initialiser().then(demarrer);
    return garderLeClavier();
  });
</script>

{#if etat.pret && etat.espaces.length === 0}
  <div class="accueil">
    <div class="glisser" data-tauri-drag-region></div>
    <div class="carte">
      <span class="logo"><Icone nom="carnet" taille={34} /></span>
      <h1>{tr("Bienvenue dans Carnet")}</h1>
      <p>
        {tr("Vos notes sont de simples fichiers Markdown, rangés dans des espaces. Un espace est un dossier de votre Mac, par exemple un pour le travail et un pour le reste.")}
      </p>
      <div class="boutons">
        <button class="principal" onclick={() => void creerEspacesParDefaut()}>{tr("Créer les espaces par défaut")}</button>
        <button onclick={() => (etat.dialogueEspace = true)}>{tr("Choisir un dossier")}</button>
        <button onclick={() => (etat.dialogueObsidian = true)}>{tr("Importer un coffre Obsidian")}</button>
      </div>
      <p class="precision">{tr("Les espaces par défaut sont pro, perso et autres, rangés dans ~/Carnet.")}</p>
      <p class="precision">
        {tr("Pour découvrir l'application :")}
        <button class="lien" onclick={() => void ouvrirEspaceExemple()}>{tr("ouvrir l'espace d'exemple")}</button>{tr(", un mode d'emploi fait de notes.")}
      </p>
    </div>
  </div>
{:else if etat.pret}
  <div class="application">
    {#if etat.barreLaterale}<BarreLaterale />{/if}
    <main>
      <Onglets />
      <!-- L'éditeur reste monté sous la vue des actions : il garde l'état des onglets. -->
      <div class="notes" class:cache={etat.vue !== "notes"}>
        <FilAriane />
        <Editeur />
        <Retroliens />
        <BarreEtat />
      </div>
      {#if etat.vue === "actions"}<VueActions />{/if}
      {#if etat.vue === "tags"}<VueTags />{/if}
    </main>
  </div>
{/if}

{#if etat.menu}<MenuContextuel />{/if}
{#if etat.dialogueEspace}<DialogueEspace />{/if}
{#if etat.dialogueObsidian}<DialogueObsidian />{/if}
{#if etat.dialogueTableau}<DialogueTableau />{/if}
{#if etat.dialogueRenommerEspace}<DialogueRenommerEspace />{/if}
{#if etat.dialoguePartage}<DialoguePartage />{/if}
{#if etat.dialogueReunion}<DialogueReunion />{/if}
{#if etat.dialogueJournal}<DialogueJournal />{/if}
{#if etat.dialogueCompteRendu}<DialogueCompteRendu />{/if}
{#if etat.dialogueHistorique}<DialogueHistorique />{/if}
{#if etat.dialogueReglages}<DialogueReglages />{/if}
{#if etat.dialogueRaccourcis}<DialogueRaccourcis />{/if}
{#if etat.dialogueMiseAJour}<DialogueMiseAJour />{/if}
{#if etat.information}<div class="information" role="status">{etat.information}</div>{/if}
{#if etat.palette}<Palette />{/if}
{#if etat.recherche}<Recherche />{/if}
{#if synchro.dialogueDistant}<DialogueDistant />{/if}
{#if synchro.chiffrement}<DialogueChiffrement espace={synchro.chiffrement} />{/if}
{#if synchro.conflits}<DialogueConflits espace={synchro.conflits} />{/if}
{#if synchro.secrets}<DialogueSecrets espace={synchro.secrets} />{/if}

{#if synchro.fermeture}
  <div class="fermeture" role="status">
    <div>
      <strong>{tr("Enregistrement et envoi des notes...")}</strong>
      <span>{tr("Carnet se ferme juste après. Quittez de nouveau pour ne pas attendre.")}</span>
    </div>
  </div>
{/if}

{#if etat.erreur}
  <div class="bandeau-erreur" role="alert">
    <span>{etat.erreur}</span>
    <button onclick={() => (etat.erreur = null)}>{tr("Fermer")}</button>
  </div>
{/if}

<style>
  .information {
    position: fixed;
    left: 50%;
    bottom: 34px;
    transform: translateX(-50%);
    z-index: 20;
    max-width: 70vw;
    padding: 7px 14px;
    border: 1px solid var(--bord);
    border-radius: 8px;
    background: var(--fond-flottant);
    box-shadow: 0 6px 20px rgba(0, 0, 0, 0.2);
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .application {
    display: flex;
    height: 100vh;
  }
  main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .notes {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .notes.cache {
    display: none;
  }
  .accueil {
    height: 100vh;
    display: grid;
    place-items: center;
    background: var(--fond-lateral);
  }
  .glisser {
    position: fixed;
    inset: 0 0 auto 0;
    height: var(--hauteur-titre);
  }
  .carte {
    width: 440px;
    padding: 32px 32px 24px;
    text-align: center;
    background: var(--fond);
    border: 1px solid var(--bord);
    border-radius: 14px;
    box-shadow: var(--ombre);
  }
  .logo {
    display: inline-grid;
    place-items: center;
    width: 64px;
    height: 64px;
    border-radius: 16px;
    background: var(--accent-doux);
    color: var(--accent);
  }
  h1 {
    margin: 16px 0 8px;
    font-size: 20px;
  }
  p {
    margin: 0;
    color: var(--texte-discret);
    line-height: 1.55;
  }
  .boutons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    justify-content: center;
    margin: 22px 0 14px;
  }
  .boutons button {
    white-space: nowrap;
  }
  .precision {
    font-size: 12px;
  }
  .lien {
    padding: 0;
    border: none;
    background: transparent;
    color: var(--accent);
    font: inherit;
    text-decoration: underline;
  }
  .fermeture {
    position: fixed;
    inset: 0;
    z-index: 40;
    display: grid;
    place-items: center;
    background: rgba(0, 0, 0, 0.35);
  }
  .fermeture div {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 18px 22px;
    border-radius: 10px;
    background: var(--fond);
    border: 1px solid var(--bord);
    box-shadow: var(--ombre);
  }
  .fermeture span {
    color: var(--texte-discret);
    font-size: 12px;
  }
  .bandeau-erreur {
    position: fixed;
    left: 50%;
    bottom: 40px;
    transform: translateX(-50%);
    max-width: min(640px, 90vw);
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 8px 8px 14px;
    border-radius: 9px;
    background: var(--erreur-fond);
    color: var(--erreur-texte);
    border: 1px solid var(--erreur-bord);
    box-shadow: var(--ombre);
    z-index: 30;
  }
</style>
