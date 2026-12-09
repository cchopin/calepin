<script lang="ts">
  import { etat } from "../etat.svelte";
  import Icone from "./Icone.svelte";

  const entrees = $derived(etat.menu?.entrees ?? []);
  const avecCoches = $derived(entrees.some((e) => e.coche !== undefined));
  const fermer = () => (etat.menu = null);

  function placer(element: HTMLElement) {
    const { width, height } = element.getBoundingClientRect();
    const x = Math.min(etat.menu?.x ?? 0, window.innerWidth - width - 4);
    const y = Math.min(etat.menu?.y ?? 0, window.innerHeight - height - 4);
    element.style.left = `${Math.max(4, x)}px`;
    element.style.top = `${Math.max(4, y)}px`;
  }

  function surTouche(e: KeyboardEvent) {
    if (e.key === "Escape") {
      fermer();
      return;
    }
    if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
    e.preventDefault();
    const boutons = [...document.querySelectorAll<HTMLElement>(".menu-contextuel button")];
    const courant = boutons.indexOf(document.activeElement as HTMLElement);
    const suivant = e.key === "ArrowDown" ? courant + 1 : courant <= 0 ? boutons.length - 1 : courant - 1;
    boutons[suivant % boutons.length]?.focus();
  }
</script>

<svelte:window onclick={fermer} onblur={fermer} onkeydown={surTouche} />

<div class="menu-contextuel" role="menu" tabindex="-1" use:placer oncontextmenu={(e) => e.preventDefault()}>
  {#each entrees as entree, i (i)}
    {#if entree.separateur}<hr />{/if}
    <button
      role="menuitem"
      onmousedown={(e) => e.preventDefault()}
      onclick={(e) => {
        e.stopPropagation();
        fermer();
        entree.action();
      }}
    >
      {#if avecCoches}
        <span class="coche">{#if entree.coche}<Icone nom="coche" taille={13} />{/if}</span>
      {/if}
      {entree.libelle}
    </button>
  {/each}
</div>

<style>
  .menu-contextuel {
    position: fixed;
    z-index: 20;
    min-width: 190px;
    padding: 5px;
    display: flex;
    flex-direction: column;
    background: var(--fond-flottant);
    border: 1px solid var(--bord);
    border-radius: 9px;
    box-shadow: var(--ombre);
    outline: none;
  }
  hr {
    width: 100%;
    margin: 4px 0;
    border: none;
    border-top: 1px solid var(--bord);
  }
  button {
    display: flex;
    align-items: center;
    gap: 6px;
    text-align: left;
    border: none;
    background: transparent;
    padding: 5px 10px;
    border-radius: 5px;
  }
  button:hover,
  button:focus-visible {
    background: var(--accent);
    color: var(--accent-texte);
    outline: none;
  }
  .coche {
    width: 13px;
    flex-shrink: 0;
  }
</style>
