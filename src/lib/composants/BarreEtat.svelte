<script lang="ts">
  import { s } from "../plateforme";
  import { basculerRetroliens, etat, ongletActif } from "../etat.svelte";

  const onglet = $derived(ongletActif());
  const sauvegarde = $derived(
    etat.sauvegardeEnErreur
      ? { classe: "erreur", texte: "Erreur d'enregistrement" }
      : onglet?.modifie
        ? { classe: "attente", texte: "Modifications en attente" }
        : { classe: "ok", texte: "Enregistré" },
  );
  const pluriel = (n: number, mot: string) => `${n.toLocaleString("fr-FR")} ${mot}${n > 1 ? "s" : ""}`;
</script>

{#if onglet}
  <footer>
    <span>{pluriel(etat.stats.mots, "mot")}</span>
    <span>{pluriel(etat.stats.caracteres, "caractère")}</span>
    <button
      class="retroliens"
      class:actif={etat.panneauRetroliens}
      title={s("Notes qui citent celle-ci (Cmd+Maj+B)")}
      onclick={basculerRetroliens}
    >
      {pluriel(etat.retroliens.length, "rétrolien")}{#if etat.mentions.length > 0}, {pluriel(etat.mentions.length, "citation")} sans lien{/if}
    </button>
    <span class="pousse"></span>
    <span class="sauvegarde {sauvegarde.classe}"><span class="voyant"></span>{sauvegarde.texte}</span>
  </footer>
{/if}

<style>
  footer {
    display: flex;
    align-items: center;
    gap: 16px;
    height: 26px;
    flex-shrink: 0;
    padding: 0 14px;
    border-top: 1px solid var(--bord);
    background: var(--fond-lateral);
    color: var(--texte-discret);
    font-size: 11.5px;
    font-variant-numeric: tabular-nums;
  }
  .pousse {
    flex: 1;
  }
  .retroliens {
    padding: 1px 7px;
    border: none;
    border-radius: 5px;
    background: transparent;
    color: inherit;
    font: inherit;
  }
  .retroliens:hover,
  .retroliens.actif {
    background: var(--fond-survol);
    color: var(--texte);
  }
  .sauvegarde {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .voyant {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--succes);
  }
  .attente .voyant {
    background: var(--attente);
  }
  .erreur {
    color: var(--erreur-texte);
  }
  .erreur .voyant {
    background: var(--erreur-texte);
  }
</style>
