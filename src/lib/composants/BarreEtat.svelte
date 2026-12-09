<script lang="ts">
  import { etat, ongletActif } from "../etat.svelte";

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
