<script lang="ts">
  import { s } from "../plateforme";
  import { etat } from "../etat.svelte";
  import { lisible } from "../raccourcis";

  const fermer = () => (etat.dialogueRaccourcis = false);

  const groupes = $derived([
    {
      titre: "Aller et venir",
      lignes: [
        ["Cmd+K", "Palette : ouvrir une note, lancer une commande"],
        ["Cmd+Maj+O", "Plan de la note : aller à un titre"],
        ["Cmd+Maj+F", "Rechercher dans toutes les notes"],
        ["Cmd+F", "Rechercher dans la note, Cmd+G pour la suite"],
        ["Cmd+Option+Gauche / Droite", "Note précédente / suivante"],
        ["Ctrl+Tab", "Onglet suivant, avec Maj le précédent"],
        ["Cmd+1 à Cmd+9", "Aller à un onglet, Cmd+9 au dernier"],
        ["Cmd+Option+S", "Afficher ou masquer la barre latérale"],
      ],
    },
    {
      titre: "Écrire",
      lignes: [
        ["Cmd+B", "Gras"],
        ["Cmd+I", "Italique"],
        ["Cmd+E", "Code"],
        ["Cmd+Maj+X", "Barré"],
        ["Cmd+Entrée", "Cocher, décocher ou créer une case"],
        ["Cmd+Option+T", "Insérer un tableau"],
        ["[[", "Lien vers une note, avec suggestions"],
        ["#", "Tag, avec suggestions"],
      ],
    },
    {
      titre: "Notes",
      lignes: [
        ["Cmd+N", "Nouvelle note"],
        ["Cmd+Maj+N", "Nouveau dossier"],
        ["Cmd+J", "Journal du jour"],
        [etat.raccourciReunion ? lisible(etat.raccourciReunion) : "Aucun raccourci", "Note de réunion, depuis n'importe quelle application"],
        ["F2", "Renommer la note ouverte ou l'élément sélectionné"],
        ["Cmd+W", "Fermer l'onglet"],
        ["Cmd+S", "Enregistrer tout de suite"],
      ],
    },
    {
      titre: "Vues et espace",
      lignes: [
        ["Cmd+Maj+A", "Actions ouvertes"],
        ["Cmd+Maj+T", "Tags"],
        ["Cmd+Maj+B", "Rétroliens"],
        ["Cmd+Maj+H", "Historique de la note"],
        ["Cmd+Maj+S", "Synchroniser maintenant"],
        ["Cmd+Plus / Moins / 0", "Agrandir, réduire, taille normale"],
        ["Cmd+,", "Réglages"],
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
      <h2 id="titre-raccourcis">Raccourcis clavier</h2>
      <button onclick={fermer}>Fermer</button>
    </header>
    <div class="groupes">
      {#each groupes as groupe (groupe.titre)}
        <section>
          <h3>{groupe.titre}</h3>
          <dl>
            {#each groupe.lignes as [touches, effet] (effet)}
              <dt><kbd>{s(touches)}</kbd></dt>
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
