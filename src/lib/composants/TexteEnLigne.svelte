<script lang="ts">
  import { morceauxEnLigne, type LienEnLigne } from "../enligne";

  interface Props {
    /** Ligne de Markdown à montrer mise en forme. */
    texte: string;
    /** Suit un lien cliqué. Sans cette fonction, les liens sont montrés mais ne se cliquent pas. */
    suivre?: (lien: LienEnLigne) => void;
  }
  let { texte, suivre }: Props = $props();

  const morceaux = $derived(morceauxEnLigne(texte));
</script>

{#each morceaux as morceau}{#if morceau.lien && suivre}{@const lien = morceau.lien}<button
      type="button"
      title={lien.cible}
      class:gras={morceau.gras}
      class:italique={morceau.italique}
      class:barre={morceau.barre}
      class:code={morceau.code}
      onclick={(e) => {
        e.stopPropagation();
        suivre(lien);
      }}>{morceau.texte}</button
    >{:else}<span
      class:lien={morceau.lien !== null}
      class:gras={morceau.gras}
      class:italique={morceau.italique}
      class:barre={morceau.barre}
      class:code={morceau.code}>{morceau.texte}</span
    >{/if}{/each}

<style>
  button,
  .lien {
    color: var(--accent);
    text-decoration: underline;
    text-decoration-color: var(--accent-doux);
    text-underline-offset: 3px;
  }
  /* Un lien cliquable est un bouton qui se lit comme du texte : rien ne navigue dans la fenêtre. */
  button {
    display: inline;
    padding: 0;
    border: none;
    border-radius: 2px;
    background: none;
    cursor: pointer;
  }
  button:hover {
    background: none;
    text-decoration-color: var(--accent);
  }
  .gras {
    font-weight: 600;
  }
  .italique {
    font-style: italic;
  }
  .barre {
    text-decoration: line-through;
  }
  .code {
    padding: 1px 5px;
    border-radius: 4px;
    background: var(--code-fond);
    color: var(--code-en-ligne);
    font-family: ui-monospace, "SF Mono", Menlo, monospace;
    font-size: 0.9em;
  }
</style>
