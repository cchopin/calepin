<script lang="ts">
  import { tr } from "../langue";
  import { estWindows, s, touchePrincipale } from "../plateforme";
  import { nomDeBase, titre } from "../chemins";
  import { etat, fermerOnglet, garderOnglet, menuOnglet, ongletNumero, ongletVoisin } from "../etat.svelte";
  import Icone from "./Icone.svelte";
  import IndicateurSynchro from "./IndicateurSynchro.svelte";

  function activer(id: number) {
    etat.actif = id;
    etat.vue = "notes";
  }

  function auClavier(e: KeyboardEvent) {
    if (e.ctrlKey && !e.metaKey && !e.altKey && e.key === "Tab") {
      e.preventDefault();
      ongletVoisin(e.shiftKey ? -1 : 1);
      return;
    }
    const chiffre = /^Digit([1-9])$/.exec(e.code)?.[1];
    if (chiffre && touchePrincipale(e) && (estWindows || !e.ctrlKey) && !e.altKey) {
      e.preventDefault();
      ongletNumero(Number(chiffre));
    }
  }
</script>

<svelte:window onkeydowncapture={auClavier} />

<div class="barre" class:sans-barre={!etat.barreLaterale} data-tauri-drag-region>
  <div class="onglets" role="tablist">
    {#each etat.onglets as onglet (onglet.id)}
      <div
        class="onglet"
        class:actif={onglet.id === etat.actif && etat.vue === "notes"}
        class:provisoire={onglet.provisoire}
        ondblclick={() => garderOnglet(onglet.id)}
        role="tab"
        tabindex="0"
        aria-selected={onglet.id === etat.actif}
        title="{etat.espaces.find((e) => e.id === onglet.espace)?.nom ?? onglet.espace} / {onglet.chemin}"
        onclick={() => activer(onglet.id)}
        onkeydown={(e) => {
          if (e.key === "Enter") activer(onglet.id);
        }}
        oncontextmenu={(e) => {
          e.preventDefault();
          menuOnglet(e.clientX, e.clientY, onglet.id);
        }}
        onauxclick={(e) => {
          if (e.button === 1) void fermerOnglet(onglet.id);
        }}
      >
        <Icone nom="note" taille={14} />
        <span class="titre">{titre(nomDeBase(onglet.chemin))}</span>
        <button
          class="fermer"
          class:modifie={onglet.modifie}
          title={tr("Fermer l'onglet (Cmd+W)")}
          aria-label={tr("Fermer l'onglet")}
          onclick={(e) => {
            e.stopPropagation();
            void fermerOnglet(onglet.id);
          }}
        >
          <span class="croix"><Icone nom="croix" taille={12} /></span>
          <span class="point" aria-hidden="true"></span>
        </button>
      </div>
    {/each}
  </div>
  <span class="pousse" data-tauri-drag-region></span>
  <IndicateurSynchro />
</div>

<style>
  /* Barre latérale masquée : la place des boutons de fenêtre reste libre. */
  .barre.sans-barre {
    padding-left: 92px;
  }
  :global(.windows) .barre.sans-barre {
    padding-left: 8px;
  }
  .barre {
    display: flex;
    align-items: flex-end;
    height: var(--hauteur-titre);
    flex-shrink: 0;
    padding: 0 8px;
    background: var(--fond-lateral);
    border-bottom: 1px solid var(--bord);
  }
  .onglets {
    min-width: 0;
    display: flex;
    gap: 2px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .pousse {
    flex: 1;
    align-self: stretch;
    min-width: 12px;
  }
  .onglet {
    position: relative;
    display: flex;
    align-items: center;
    gap: 7px;
    height: 31px;
    max-width: 220px;
    padding: 0 6px 0 11px;
    border: 1px solid transparent;
    border-bottom: none;
    border-radius: 8px 8px 0 0;
    color: var(--texte-discret);
    outline-offset: -2px;
  }
  .onglet:hover {
    background: var(--fond-survol);
  }
  .onglet.actif {
    background: var(--fond);
    border-color: var(--bord);
    color: var(--texte);
    /* Recouvre la bordure basse de la barre : l'onglet se fond dans la note. */
    margin-bottom: -1px;
    height: 32px;
  }
  .onglet.actif :global(svg) {
    color: var(--accent);
  }
  .onglet.actif .fermer :global(svg) {
    color: inherit;
  }
  .onglet.provisoire .titre {
    font-style: italic;
  }
  .titre {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .fermer {
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    padding: 0;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: var(--texte-discret);
    flex-shrink: 0;
  }
  .fermer:hover {
    background: var(--fond-actif);
    color: var(--texte);
  }
  .point {
    display: none;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--attente);
  }
  .fermer.modifie:not(:hover) .croix {
    display: none;
  }
  .fermer.modifie:not(:hover) .point {
    display: block;
  }
</style>
