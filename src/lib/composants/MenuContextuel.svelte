<script lang="ts">
  import { etat } from "../etat.svelte";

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

<!-- Le clic droit qui ouvre le menu ne doit pas le refermer aussitôt. -->
<div class="menu-contextuel" role="menu" tabindex="-1" use:placer oncontextmenu={(e) => e.preventDefault()}>
  {#each etat.menu?.entrees ?? [] as entree (entree.libelle)}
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
      {entree.libelle}
    </button>
  {/each}
</div>

<style>
  .menu-contextuel {
    position: fixed;
    z-index: 20;
    min-width: 180px;
    padding: 4px;
    display: flex;
    flex-direction: column;
    background: var(--fond);
    border: 1px solid var(--bord);
    border-radius: 8px;
    box-shadow: 0 6px 24px rgba(0, 0, 0, 0.2);
  }
  hr {
    width: 100%;
    margin: 4px 0;
    border: none;
    border-top: 1px solid var(--bord);
  }
  button {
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
</style>
