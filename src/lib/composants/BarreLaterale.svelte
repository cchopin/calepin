<script lang="ts">
  import { tr } from "../langue";
  import { compterNotes, couleurEspace, iconeEspace, initiale } from "../espaces";
  import { LARGEUR_BARRE } from "../onglets";
  import { nomDeBase, titre } from "../chemins";
  import {
    commande,
    deplacer,
    etat,
    glisser,
    largeurBarre,
    basculerSectionFavoris,
    basculerSectionModeles,
    menuArbre,
    menuEspaces,
    menuFavori,
    menuModele,
    menuNouvelleNote,
    ouvrirPalette,
    renommerModele,
    supprimerModele,
    voirModele,
    nouveauDossier,
    nouvelleNote,
    ongletActif,
    ouvrirNote,
  } from "../etat.svelte";
  import Icone from "./Icone.svelte";
  import NoeudArbre from "./NoeudArbre.svelte";

  let survolRacine = $state(false);
  let annule = false;

  function preparerSaisie(champ: HTMLInputElement) {
    annule = false;
    champ.focus();
    champ.select();
  }

  const espace = $derived(etat.espaces.find((e) => e.id === etat.espaceActif));
  const total = $derived(compterNotes(etat.arbre));

  function surDepot(e: DragEvent) {
    e.preventDefault();
    survolRacine = false;
    if (glisser.chemin !== null) void deplacer(glisser.chemin, "");
    glisser.chemin = null;
  }

  // Poignée du bord droit : glisser change la largeur, double-clic revient à la largeur d'origine.
  let tire = $state(false);
  function tirer(e: PointerEvent) {
    if (e.button !== 0) return;
    e.preventDefault();
    tire = true;
    const bouger = (m: PointerEvent) => largeurBarre(m.clientX);
    const lacher = (m: PointerEvent) => {
      tire = false;
      largeurBarre(m.clientX, true);
      window.removeEventListener("pointermove", bouger);
      window.removeEventListener("pointerup", lacher);
    };
    window.addEventListener("pointermove", bouger);
    window.addEventListener("pointerup", lacher);
  }

  function ouvrirEspaces(e: MouseEvent) {
    e.stopPropagation();
    const cadre = (e.currentTarget as HTMLElement).getBoundingClientRect();
    menuEspaces(cadre.left, cadre.bottom + 4);
  }
</script>

<aside style:width="{etat.largeurBarre}px">
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    class="poignee"
    class:tire
    role="separator"
    aria-orientation="vertical"
    aria-label={tr("Largeur de la barre latérale")}
    title={tr("Glisser pour changer la largeur, double-clic pour la largeur d'origine")}
    onpointerdown={tirer}
    ondblclick={() => largeurBarre(LARGEUR_BARRE, true)}
  ></div>
  <!-- Zone de la barre de titre : laisse la place aux boutons de fenêtre et sert à la déplacer. -->
  <div class="titre" data-tauri-drag-region></div>

  {#if espace}
    <button class="espace" onclick={ouvrirEspaces} aria-haspopup="menu" title={tr("Changer d'espace")}>
      <span class="pastille" style:background={couleurEspace(espace.id)}>
        {#if iconeEspace(espace.icone)}<Icone nom={iconeEspace(espace.icone)!} taille={15} />{:else}{initiale(espace.nom)}{/if}
      </span>
      <span class="nom">{espace.nom}</span>
      <Icone nom="selecteur" taille={14} />
    </button>
  {/if}

  <button class="raccourci" title={tr("Recherche dans toutes les notes (Cmd+Maj+F)")} onclick={() => commande("rechercher")}>
    <Icone nom="loupe" taille={15} />
    {tr("Rechercher")}
  </button>
  <div class="rangee">
    <button class="raccourci" title={tr("Note du jour (Cmd+J)")} onclick={() => commande("journal")}>
      <Icone nom="jour" taille={15} />
      {tr("Journal du jour")}
    </button>
    <button
      class="outil"
      title={tr("Journal à une date, choisie dans un calendrier (Cmd+Maj+J)")}
      aria-label={tr("Journal à une date")}
      onclick={() => commande("journal-date")}
    >
      <Icone nom="calendrier" taille={14} />
    </button>
  </div>
  <button
    class="raccourci"
    class:actif={etat.vue === "actions"}
    title={tr("Toutes les cases non cochées (Cmd+Maj+A)")}
    onclick={() => (etat.vue = etat.vue === "actions" ? "notes" : "actions")}
  >
    <Icone nom="coche" taille={15} />
    {tr("Actions ouvertes")}
    {#if etat.actionsDues > 0}
      <span class="pousse"></span>
      <span class="dues" title={tr("À faire aujourd'hui ou en retard")}>{etat.actionsDues}</span>
    {/if}
  </button>

  <button
    class="raccourci"
    class:actif={etat.vue === "tags"}
    title={tr("Notes par tag (Cmd+Maj+T)")}
    onclick={() => (etat.vue = etat.vue === "tags" ? "notes" : "tags")}
  >
    <Icone nom="tag" taille={15} />
    {tr("Tags")}
  </button>

  {#if etat.favoris.length > 0}
    <div class="section">
      <button
        class="repli"
        aria-expanded={etat.sectionFavoris}
        title={etat.sectionFavoris ? tr("Replier les favoris") : tr("Déplier les favoris")}
        onclick={basculerSectionFavoris}
      >
        <Icone nom={etat.sectionFavoris ? "chevron-bas" : "chevron-droit"} taille={11} />
        <span class="libelle">{tr("Favoris")}</span>
      </button>
      <span class="compte">{etat.favoris.length}</span>
    </div>
    {#each etat.sectionFavoris ? etat.favoris : [] as chemin (chemin)}
      <button
        class="raccourci favori"
        class:actif={etat.vue === "notes" && ongletActif()?.chemin === chemin && ongletActif()?.espace === etat.espaceActif}
        title={chemin.replace(/\.md$/i, "")}
        onclick={() => etat.espaceActif && void ouvrirNote(etat.espaceActif, chemin)}
        oncontextmenu={(e) => {
          e.preventDefault();
          menuFavori(e.clientX, e.clientY, chemin);
        }}
      >
        <Icone nom="note" taille={15} />
        <span class="texte">{titre(nomDeBase(chemin))}</span>
      </button>
    {/each}
  {/if}

  <div class="section">
    <span class="libelle">{tr("Notes")}</span>
    <span class="compte">{total}</span>
    <span class="pousse"></span>
    <button class="outil" title={tr("Nouvelle note (Cmd+N)")} aria-label={tr("Nouvelle note")} onclick={() => void nouvelleNote("")}>
      <Icone nom="note-plus" />
    </button>
    <button
      class="outil etroit"
      title={tr("Nouvelle note depuis un modèle")}
      aria-label={tr("Nouvelle note depuis un modèle")}
      aria-haspopup="menu"
      onclick={(e) => {
        e.stopPropagation();
        const cadre = e.currentTarget.getBoundingClientRect();
        menuNouvelleNote(cadre.left, cadre.bottom + 4, "");
      }}
    >
      <Icone nom="chevron-bas" taille={12} />
    </button>
    <button class="outil" title={tr("Nouveau dossier (Cmd+Maj+N)")} aria-label={tr("Nouveau dossier")} onclick={() => void nouveauDossier("")}>
      <Icone nom="dossier-plus" />
    </button>
  </div>

  <div
    class="arbre"
    class:survol={survolRacine}
    role="tree"
    tabindex="-1"
    aria-label={tr("Notes de l'espace")}
    onclick={() => (etat.dossierCourant = "")}
    onkeydown={() => {}}
    oncontextmenu={(e) => {
      e.preventDefault();
      menuArbre(e.clientX, e.clientY, null);
    }}
    ondragover={(e) => {
      if (glisser.chemin === null) return;
      e.preventDefault();
      survolRacine = true;
    }}
    ondragleave={() => (survolRacine = false)}
    ondrop={surDepot}
  >
    {#each etat.arbre as noeud (noeud.chemin)}
      <NoeudArbre {noeud} niveau={0} />
    {:else}
      <div class="vide">
        <Icone nom="note" taille={28} />
        <p>{tr("Cet espace est vide.")}</p>
        <button onclick={() => void nouvelleNote("")}>{tr("Créer une note")}</button>
      </div>
    {/each}
  </div>

  {#if etat.miseAJour}
    <button class="version" title={tr("Voir et installer la nouvelle version")} onclick={() => (etat.dialogueMiseAJour = true)}>
      <span class="point"></span>
      {tr("Version {0} disponible", etat.miseAJour.version)}
    </button>
  {/if}

  {#if espace}
    <div class="modeles">
      <div class="section">
        <button
          class="repli"
          aria-expanded={etat.sectionModeles}
          title={etat.sectionModeles ? tr("Replier les modèles") : tr("Déplier les modèles")}
          onclick={basculerSectionModeles}
        >
          <Icone nom={etat.sectionModeles ? "chevron-bas" : "chevron-droit"} taille={11} />
          <span class="libelle">{tr("Modèles")}</span>
        </button>
        <span class="compte">{etat.modeles.length}</span>
        <span class="pousse"></span>
        <button class="outil" title={tr("Nouveau modèle")} aria-label={tr("Nouveau modèle")} onclick={() => ouvrirPalette({ genre: "modeles" })}>
          <Icone nom="plus" taille={14} />
        </button>
      </div>
      {#if etat.sectionModeles}
        <div class="liste-modeles">
          {#each etat.modeles as modele (modele.nom)}
            <div class="modele" class:actif={modele.chemin !== null && etat.vue === "notes" && ongletActif()?.chemin === modele.chemin}>
              {#if etat.modeleEdite === modele.nom}
                <span class="raccourci saisie">
                  <Icone nom="note" taille={15} />
                  <input
                    type="text"
                    aria-label={tr("Nouveau nom du modèle")}
                    value={modele.nom}
                    use:preparerSaisie
                    onkeydown={(e) => {
                      if (e.key === "Enter") e.currentTarget.blur();
                      if (e.key === "Escape") {
                        annule = true;
                        e.currentTarget.blur();
                      }
                    }}
                    onblur={(e) => {
                      if (annule) etat.modeleEdite = null;
                      else void renommerModele(modele, e.currentTarget.value);
                    }}
                  />
                </span>
              {:else}
                <button
                  class="raccourci"
                  title={tr("Ouvrir le modèle")}
                  onclick={() => void voirModele(modele)}
                  oncontextmenu={(e) => {
                    e.preventDefault();
                    menuModele(e.clientX, e.clientY, modele);
                  }}
                >
                  <Icone nom="note" taille={15} />
                  <span class="texte">{modele.nom}</span>
                </button>
                <span class="outils">
                  <button class="outil" title={tr("Nouvelle note depuis ce modèle")} aria-label={`Nouvelle note depuis le modèle ${modele.nom}`} onclick={() => void nouvelleNote(etat.dossierCourant, modele.nom)}>
                    <Icone nom="note-plus" taille={14} />
                  </button>
                  {#if modele.chemin && !modele.fourni}
                    <button class="outil" title={tr("Renommer le modèle")} aria-label={`Renommer le modèle ${modele.nom}`} onclick={() => (etat.modeleEdite = modele.nom)}>
                      <Icone nom="crayon" taille={13} />
                    </button>
                  {/if}
                  {#if modele.chemin}
                    <button
                      class="outil"
                      title={modele.fourni ? tr("Revenir au modèle fourni") : tr("Mettre le modèle à la corbeille")}
                      aria-label={tr("Mettre à la corbeille le modèle {0}", modele.nom)}
                      onclick={() => void supprimerModele(modele)}
                    >
                      <Icone nom="corbeille" taille={13} />
                    </button>
                  {/if}
                </span>
              {/if}
            </div>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</aside>

<style>
  aside {
    position: relative;
    width: 256px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    background: var(--fond-lateral);
    border-right: 1px solid var(--bord);
  }
  .poignee {
    position: absolute;
    top: 0;
    bottom: 0;
    right: -3px;
    width: 6px;
    z-index: 5;
    cursor: col-resize;
  }
  .poignee:hover,
  .poignee.tire {
    background: color-mix(in srgb, var(--accent) 45%, transparent);
  }
  .titre {
    height: var(--hauteur-titre);
    flex-shrink: 0;
  }
  :global(.titre-systeme) .titre {
    height: 8px;
  }
  .espace {
    display: flex;
    align-items: center;
    gap: 9px;
    margin: 2px 10px 0;
    padding: 6px 8px;
    border: 1px solid transparent;
    border-radius: 8px;
    background: transparent;
    color: var(--texte-discret);
    text-align: left;
  }
  .espace:hover {
    background: var(--fond-survol);
    border-color: var(--bord);
  }
  .raccourci {
    display: flex;
    align-items: center;
    gap: 9px;
    margin: 2px 10px 0;
    padding: 5px 12px;
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--texte-discret);
    text-align: left;
  }
  .raccourci:hover {
    background: var(--fond-survol);
    color: var(--texte);
  }
  .rangee {
    display: flex;
    align-items: center;
    gap: 2px;
    margin-right: 10px;
  }
  .rangee .raccourci {
    flex: 1;
    min-width: 0;
    margin-right: 0;
  }
  .rangee .outil {
    width: 24px;
    height: 24px;
    margin-top: 2px;
    color: var(--texte-discret);
  }
  .raccourci.actif {
    background: var(--fond-actif);
    color: var(--texte);
  }
  .dues {
    padding: 0 6px;
    border-radius: 8px;
    background: color-mix(in srgb, var(--erreur-texte) 18%, transparent);
    color: var(--erreur-texte);
    font-size: 11px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .version {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 6px 10px 2px;
    padding: 6px 12px;
    border: 1px solid color-mix(in srgb, var(--accent) 40%, transparent);
    border-radius: 7px;
    background: var(--accent-doux);
    color: var(--texte);
    font-size: 12px;
    text-align: left;
    flex-shrink: 0;
  }
  .version .point {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
  }
  .favori .texte {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .pastille {
    width: 24px;
    height: 24px;
    display: grid;
    place-items: center;
    border-radius: 6px;
    color: #fff;
    font-weight: 700;
    font-size: 12px;
    flex-shrink: 0;
  }
  .nom {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--texte);
    font-weight: 600;
    font-size: 14px;
  }
  .section {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 14px;
    padding: 0 10px 0 18px;
    height: 24px;
    color: var(--texte-discret);
  }
  .libelle {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }
  .compte {
    padding: 0 6px;
    border-radius: 8px;
    background: var(--fond-survol);
    font-size: 11px;
    font-variant-numeric: tabular-nums;
  }
  .pousse {
    flex: 1;
  }
  .outil {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    padding: 0;
    border: none;
    border-radius: 5px;
    background: transparent;
    color: var(--texte-discret);
  }
  .outil:hover {
    background: var(--fond-survol);
    color: var(--texte);
  }
  .outil.etroit {
    width: 16px;
    margin-left: -6px;
  }
  .modeles {
    flex-shrink: 0;
    max-height: 34%;
    display: flex;
    flex-direction: column;
    padding-bottom: 8px;
    border-top: 1px solid var(--bord);
  }
  .modeles .section {
    margin-top: 6px;
    padding-left: 10px;
  }
  .repli {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 2px 4px;
    border: none;
    border-radius: 5px;
    background: transparent;
    color: var(--texte-discret);
  }
  .repli:hover {
    color: var(--texte);
  }
  .liste-modeles {
    overflow-y: auto;
  }
  .modele {
    display: flex;
    align-items: center;
    margin-right: 10px;
  }
  .modele .raccourci {
    flex: 1;
    min-width: 0;
    margin-right: 0;
  }
  .modele .texte {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .modele .texte::first-letter {
    text-transform: uppercase;
  }
  .modele .outils {
    display: none;
    flex-shrink: 0;
  }
  .modele:hover .outils,
  .modele:focus-within .outils {
    display: flex;
  }
  .modele .outil {
    width: 22px;
    height: 22px;
  }
  .modele.actif .raccourci {
    background: var(--fond-actif);
    color: var(--texte);
  }
  .modele .saisie input {
    flex: 1;
    min-width: 0;
    height: 22px;
    padding: 0 4px;
  }
  .arbre {
    flex: 1;
    min-height: 80px;
    overflow-y: auto;
    margin-top: 4px;
    padding: 2px 0 24px;
    outline: none;
  }
  .arbre.survol {
    box-shadow: inset 0 0 0 2px var(--accent);
  }
  .vide {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    margin-top: 40px;
    color: var(--texte-discret);
  }
  .vide p {
    margin: 4px 0;
  }
</style>
