<script lang="ts">
  import { tr } from "../langue";
  import { etat, ouvrirMenu } from "../etat.svelte";
  import { indicateur } from "../synchro";
  import { agir, synchro, synchroniser } from "../synchro.svelte";
  import Icone from "./Icone.svelte";

  const espace = $derived(etat.espaceActif);
  const info = $derived(indicateur(espace ? synchro.suivis[espace] : undefined));
  const alerte = $derived(["erreur", "conflit", "secrets", "verrouille"].includes(info.voyant));
  const chiffre = $derived(!!espace && synchro.suivis[espace]?.etat?.chiffrement === "actif");

  function menu(e: MouseEvent) {
    e.preventDefault();
    e.stopPropagation();
    const id = espace;
    if (!id) return;
    ouvrirMenu(e.clientX, e.clientY, [
      { libelle: tr("Synchroniser maintenant"), action: () => void synchroniser(id, true) },
      { libelle: tr("Dépôt distant..."), action: () => (synchro.dialogueDistant = true) },
      { libelle: tr("Chiffrement de l'espace..."), action: () => (synchro.chiffrement = id) },
    ]);
  }
</script>

{#if espace}
  <button
    class="indicateur {info.voyant}"
    title={[info.detail, tr("Clic droit : autres actions.")].filter(Boolean).join("\n")}
    aria-live="polite"
    onclick={() => agir(espace)}
    oncontextmenu={menu}
  >
    {#if alerte}
      <Icone nom="alerte" taille={14} />
    {:else if info.voyant === "en-cours"}
      <span class="rotation"><Icone nom="synchro" taille={13} /></span>
    {:else}
      <span class="voyant"></span>
    {/if}
    <span>{info.libelle}</span>
    {#if chiffre && !alerte}<Icone nom="cadenas" taille={12} />{/if}
  </button>
{/if}

<style>
  .indicateur {
    align-self: center;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    gap: 7px;
    height: 24px;
    margin-left: 12px;
    padding: 0 9px;
    border: 1px solid transparent;
    border-radius: 12px;
    background: transparent;
    color: var(--texte-discret);
    font-size: 11.5px;
    white-space: nowrap;
  }
  .indicateur:hover {
    background: var(--fond-survol);
    color: var(--texte);
  }
  .voyant {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--texte-discret);
  }
  .a-jour .voyant {
    background: var(--succes);
  }
  .modifications .voyant {
    background: var(--attente);
  }
  .erreur,
  .conflit,
  .secrets,
  .verrouille {
    background: var(--erreur-fond);
    border-color: var(--erreur-bord);
    color: var(--erreur-texte);
  }
  .erreur:hover,
  .conflit:hover,
  .secrets:hover,
  .verrouille:hover {
    background: var(--erreur-fond);
    color: var(--erreur-texte);
    filter: brightness(1.05);
  }
  .rotation {
    display: grid;
    color: var(--accent);
    animation: tourner 1.1s linear infinite;
  }
  @keyframes tourner {
    to {
      transform: rotate(360deg);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .rotation {
      animation: none;
    }
  }
</style>
