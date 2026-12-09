<script lang="ts">
  import { onMount } from "svelte";
  import BarreLaterale from "./lib/composants/BarreLaterale.svelte";
  import DialogueEspace from "./lib/composants/DialogueEspace.svelte";
  import DialogueTableau from "./lib/composants/DialogueTableau.svelte";
  import Editeur from "./lib/composants/Editeur.svelte";
  import MenuContextuel from "./lib/composants/MenuContextuel.svelte";
  import Onglets from "./lib/composants/Onglets.svelte";
  import { creerEspacesParDefaut, etat, initialiser } from "./lib/etat.svelte";

  onMount(() => void initialiser());
</script>

{#if etat.pret && etat.espaces.length === 0}
  <div class="accueil">
    <h1>Bienvenue dans Carnet</h1>
    <p>
      Un espace est un dossier de notes Markdown. Commencez avec les trois espaces proposés
      (pro, perso, autres, rangés dans ~/Carnet) ou choisissez votre propre dossier.
    </p>
    <div class="boutons">
      <button class="principal" onclick={() => void creerEspacesParDefaut()}>Créer les espaces par défaut</button>
      <button onclick={() => (etat.dialogueEspace = true)}>Ajouter un espace</button>
    </div>
  </div>
{:else if etat.pret}
  <div class="application">
    <BarreLaterale />
    <main>
      <Onglets />
      <Editeur />
    </main>
  </div>
{/if}

{#if etat.menu}<MenuContextuel />{/if}
{#if etat.dialogueEspace}<DialogueEspace />{/if}
{#if etat.dialogueTableau}<DialogueTableau />{/if}

{#if etat.erreur}
  <div class="bandeau-erreur" role="alert">
    <span>{etat.erreur}</span>
    <button onclick={() => (etat.erreur = null)}>Fermer</button>
  </div>
{/if}

<style>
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
  .accueil {
    max-width: 460px;
    margin: 18vh auto 0;
    padding: 0 24px;
    text-align: center;
  }
  .accueil h1 {
    font-size: 22px;
    margin-bottom: 12px;
  }
  .accueil p {
    color: var(--texte-discret);
    line-height: 1.5;
  }
  .boutons {
    display: flex;
    gap: 8px;
    justify-content: center;
    margin-top: 20px;
  }
  .bandeau-erreur {
    position: fixed;
    left: 50%;
    bottom: 16px;
    transform: translateX(-50%);
    max-width: min(640px, 90vw);
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 8px 8px 14px;
    border-radius: 8px;
    background: var(--erreur-fond);
    color: var(--erreur-texte);
    border: 1px solid var(--erreur-bord);
    box-shadow: 0 4px 16px rgba(0, 0, 0, 0.18);
    z-index: 30;
  }
</style>
