<script lang="ts">
  import * as api from "../api";
  import { etat, signaler } from "../etat.svelte";
  import { ouvrirSecret, synchro, synchroniser } from "../synchro.svelte";

  let { espace }: { espace: string } = $props();

  let occupe = $state(false);
  const trouvailles = $derived(synchro.suivis[espace]?.secrets ?? []);
  const nomEspace = $derived(etat.espaces.find((e) => e.id === espace)?.nom ?? espace);

  const fermer = () => (synchro.secrets = null);

  function reessayer() {
    // Fermer le dialogue vide la propriété `espace` : elle est lue avant.
    const id = espace;
    fermer();
    void synchroniser(id, true);
  }

  async function ignorer(trouvaille: api.Trouvaille) {
    if (occupe) return;
    occupe = true;
    try {
      await api.ignorerSecret(espace, trouvaille.empreinte);
      const s = synchro.suivis[espace];
      if (s) s.secrets = s.secrets.filter((t) => t.empreinte !== trouvaille.empreinte);
      if (trouvailles.length === 0) reessayer();
    } catch (e) {
      signaler(e);
    } finally {
      occupe = false;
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
    aria-labelledby="titre-dialogue-secrets"
    onclick={(e) => e.stopPropagation()}
  >
    <h2 id="titre-dialogue-secrets">Envoi bloqué : secret détecté</h2>
    <p>
      Les notes de l'espace {nomEspace} ne sont ni enregistrées dans l'historique ni envoyées tant que ces secrets
      sont présents. Retirez-les des notes, ou ignorez ceux qui n'en sont pas.
    </p>
    <ul>
      {#each trouvailles as trouvaille (trouvaille.chemin + ":" + trouvaille.ligne)}
        <li>
          <div class="ou">
            <strong>{trouvaille.chemin}</strong>
            <span>ligne {trouvaille.ligne}</span>
          </div>
          <div class="quoi">{trouvaille.regle} <code>{trouvaille.extrait}</code></div>
          <div class="actions">
            {#if trouvaille.chemin.endsWith(".md")}
              <button onclick={() => void ouvrirSecret(espace, trouvaille.chemin, trouvaille.ligne)}>Ouvrir la note</button>
            {/if}
            <button
              disabled={occupe}
              title="Ce secret ne bloquera plus l'envoi. Seule son empreinte est consignée, jamais sa valeur."
              onclick={() => void ignorer(trouvaille)}
            >
              Ignorer ce secret
            </button>
          </div>
        </li>
      {:else}
        <li class="vide">Plus aucun secret signalé.</li>
      {/each}
    </ul>
    <div class="boutons">
      <button onclick={fermer}>Fermer</button>
      <button class="principal" onclick={reessayer}>Réessayer</button>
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
    width: min(620px, 92vw);
    max-height: 76vh;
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
  p {
    margin: 0;
    color: var(--texte-discret);
    line-height: 1.5;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    overflow: auto;
    border: 1px solid var(--bord);
    border-radius: 8px;
  }
  li {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 4px 12px;
    padding: 10px 12px;
    border-top: 1px solid var(--bord);
  }
  li:first-child {
    border-top: none;
  }
  .ou {
    display: flex;
    gap: 8px;
    align-items: baseline;
    min-width: 0;
  }
  .ou strong {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .ou span,
  .quoi {
    color: var(--texte-discret);
    font-size: 12px;
    white-space: nowrap;
  }
  .quoi {
    grid-column: 1;
  }
  code {
    margin-left: 4px;
    padding: 1px 5px;
    border-radius: 4px;
    background: var(--code-fond);
    font-family: ui-monospace, "SF Mono", Menlo, monospace;
  }
  .actions button {
    white-space: nowrap;
  }
  .actions {
    grid-column: 2;
    grid-row: 1 / span 2;
    display: flex;
    gap: 6px;
    align-items: center;
  }
  .vide {
    display: block;
    color: var(--texte-discret);
  }
  .boutons {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
