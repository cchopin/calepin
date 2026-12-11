<script lang="ts">
  import { touches, tr } from "../langue";
  import { etat } from "../etat.svelte";
  import { lisible } from "../raccourcis";

  const fermer = () => (etat.dialogueRaccourcis = false);

  const groupes = $derived([
    {
      titre: tr("Aller et venir"),
      lignes: [
        ["Cmd+K", tr("Palette : ouvrir une note, lancer une commande")],
        ["Cmd+Maj+O", tr("Plan de la note : aller à un titre")],
        ["Cmd+Option+R", tr("Replier ou déplier la section du curseur")],
        ["Cmd+Maj+F", tr("Rechercher dans toutes les notes")],
        ["Cmd+F", tr("Rechercher dans la note, Cmd+G pour la suite")],
        ["Cmd+Option+Gauche / Droite", tr("Note précédente / suivante")],
        ["Ctrl+Tab", tr("Onglet suivant, avec Maj le précédent")],
        ["Cmd+1 à Cmd+9", tr("Aller à un onglet, Cmd+9 au dernier")],
        ["Cmd+Option+S", tr("Afficher ou masquer la barre latérale")],
      ],
    },
    {
      titre: tr("Écrire"),
      lignes: [
        ["Cmd+B", tr("Gras")],
        ["Cmd+I", tr("Italique")],
        ["Cmd+E", tr("Code")],
        ["Cmd+Maj+X", tr("Barré")],
        ["Cmd+Entrée", tr("Cocher, décocher ou créer une case")],
        ["Cmd+Option+T", tr("Insérer un tableau")],
        ["[[", tr("Lien vers une note, avec suggestions")],
        ["#", tr("Tag, avec suggestions")],
      ],
    },
    {
      titre: tr("Notes"),
      lignes: [
        ["Cmd+N", tr("Nouvelle note")],
        ["Cmd+Maj+N", tr("Nouveau dossier")],
        ["Cmd+J", tr("Journal du jour")],
        ["Cmd+Maj+J", tr("Journal à une date, choisie dans un calendrier")],
        [etat.raccourciReunion ? touches(lisible(etat.raccourciReunion)) : tr("Aucun raccourci"), tr("Note de réunion, depuis n'importe quelle application")],
        ["F2", tr("Renommer la note ouverte ou l'élément sélectionné")],
        ["Cmd+W", tr("Fermer l'onglet")],
        ["Cmd+S", tr("Enregistrer tout de suite")],
      ],
    },
    {
      titre: tr("Vues et espace"),
      lignes: [
        ["Cmd+Maj+A", tr("Actions ouvertes")],
        ["Cmd+Maj+T", tr("Tags")],
        ["Cmd+Maj+B", tr("Rétroliens")],
        ["Cmd+Maj+H", tr("Historique de la note")],
        ["Cmd+Maj+S", tr("Synchroniser maintenant")],
        ["Cmd+Plus / Moins / 0", tr("Agrandir, réduire, taille normale")],
        ["Cmd+,", tr("Réglages")],
      ],
    },
  ]);
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape") fermer();
  }}
/>

<div class="voile" role="presentation" onclick={fermer}>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
  <div class="cadre" role="dialog" tabindex="-1" aria-modal="true" aria-labelledby="titre-raccourcis" onclick={(e) => e.stopPropagation()}>
    <header>
      <h2 id="titre-raccourcis">{tr("Raccourcis clavier")}</h2>
      <button onclick={fermer}>{tr("Fermer")}</button>
    </header>
    <div class="groupes">
      {#each groupes as groupe (groupe.titre)}
        <section>
          <h3>{groupe.titre}</h3>
          <dl>
            {#each groupe.lignes as [combinaison, effet] (effet)}
              <dt><kbd>{touches(combinaison)}</kbd></dt>
              <dd>{effet}</dd>
            {/each}
          </dl>
        </section>
      {/each}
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
    padding-top: 8vh;
    background: rgba(0, 0, 0, 0.3);
  }
  .cadre {
    width: min(860px, 92vw);
    max-height: 82vh;
    display: flex;
    flex-direction: column;
    background: var(--fond);
    border: 1px solid var(--bord);
    border-radius: 10px;
    box-shadow: 0 12px 40px rgba(0, 0, 0, 0.3);
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 14px 18px 10px;
  }
  h2 {
    margin: 0;
    font-size: 15px;
  }
  .groupes {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px 28px;
    padding: 4px 18px 18px;
    overflow-y: auto;
  }
  h3 {
    margin: 10px 0 6px;
    color: var(--texte-discret);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: 5px 12px;
    margin: 0;
    font-size: 12.5px;
  }
  dt {
    text-align: right;
  }
  dd {
    margin: 0;
    color: var(--texte-discret);
  }
  kbd {
    padding: 1px 6px;
    border: 1px solid var(--bord);
    border-radius: 5px;
    background: var(--fond-survol);
    font: inherit;
    font-size: 11.5px;
    white-space: nowrap;
  }
</style>
