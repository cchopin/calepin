<script lang="ts">
  import { compterNotes, couleurEspace, initiale } from "../espaces";
  import { nomDeBase, titre } from "../chemins";
  import {
    commande,
    deplacer,
    etat,
    glisser,
    basculerSectionModeles,
    menuArbre,
    menuEspaces,
    menuFavori,
    menuModele,
    menuNouvelleNote,
    ouvrirModele,
    ouvrirPalette,
    nouveauDossier,
    nouvelleNote,
    ongletActif,
    ouvrirNote,
  } from "../etat.svelte";
  import Icone from "./Icone.svelte";
  import NoeudArbre from "./NoeudArbre.svelte";

  let survolRacine = $state(false);

  const espace = $derived(etat.espaces.find((e) => e.id === etat.espaceActif));
  const total = $derived(compterNotes(etat.arbre));

  function surDepot(e: DragEvent) {
    e.preventDefault();
    survolRacine = false;
    if (glisser.chemin !== null) void deplacer(glisser.chemin, "");
    glisser.chemin = null;
  }

  function ouvrirEspaces(e: MouseEvent) {
    e.stopPropagation();
    const cadre = (e.currentTarget as HTMLElement).getBoundingClientRect();
    menuEspaces(cadre.left, cadre.bottom + 4);
  }
</script>

<aside>
  <!-- Zone de la barre de titre : laisse la place aux boutons de fenêtre et sert à la déplacer. -->
  <div class="titre" data-tauri-drag-region></div>

  {#if espace}
    <button class="espace" onclick={ouvrirEspaces} aria-haspopup="menu" title="Changer d'espace">
      <span class="pastille" style:background={couleurEspace(espace.id)}>{initiale(espace.nom)}</span>
      <span class="nom">{espace.nom}</span>
      <Icone nom="selecteur" taille={14} />
    </button>
  {/if}

  <button class="raccourci" title="Recherche dans toutes les notes (Cmd+Maj+F)" onclick={() => commande("rechercher")}>
    <Icone nom="loupe" taille={15} />
    Rechercher
  </button>
  <button class="raccourci" title="Note du jour (Cmd+J)" onclick={() => commande("journal")}>
    <Icone nom="jour" taille={15} />
    Journal du jour
  </button>
  <button
    class="raccourci"
    class:actif={etat.vue === "actions"}
    title="Toutes les cases non cochées (Cmd+Maj+A)"
    onclick={() => (etat.vue = etat.vue === "actions" ? "notes" : "actions")}
  >
    <Icone nom="coche" taille={15} />
    Actions ouvertes
    {#if etat.actionsDues > 0}
      <span class="pousse"></span>
      <span class="dues" title="À faire aujourd'hui ou en retard">{etat.actionsDues}</span>
    {/if}
  </button>

  <button
    class="raccourci"
    class:actif={etat.vue === "tags"}
    title="Notes par tag (Cmd+Maj+T)"
    onclick={() => (etat.vue = etat.vue === "tags" ? "notes" : "tags")}
  >
    <Icone nom="tag" taille={15} />
    Tags
  </button>

  {#if etat.favoris.length > 0}
    <div class="section">
      <span class="libelle">Favoris</span>
    </div>
    {#each etat.favoris as chemin (chemin)}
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
        <Icone nom="etoile" taille={15} />
        <span class="texte">{titre(nomDeBase(chemin))}</span>
      </button>
    {/each}
  {/if}

  <div class="section">
    <span class="libelle">Notes</span>
    <span class="compte">{total}</span>
    <span class="pousse"></span>
    <button class="outil" title="Nouvelle note (Cmd+N)" aria-label="Nouvelle note" onclick={() => void nouvelleNote("")}>
      <Icone nom="note-plus" />
    </button>
    <button
      class="outil etroit"
      title="Nouvelle note depuis un modèle"
      aria-label="Nouvelle note depuis un modèle"
      aria-haspopup="menu"
      onclick={(e) => {
        e.stopPropagation();
        const cadre = e.currentTarget.getBoundingClientRect();
        menuNouvelleNote(cadre.left, cadre.bottom + 4, "");
      }}
    >
      <Icone nom="chevron-bas" taille={12} />
    </button>
    <button class="outil" title="Nouveau dossier (Cmd+Maj+N)" aria-label="Nouveau dossier" onclick={() => void nouveauDossier("")}>
      <Icone nom="dossier-plus" />
    </button>
  </div>

  <div
    class="arbre"
    class:survol={survolRacine}
    role="tree"
    tabindex="-1"
    aria-label="Notes de l'espace"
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
        <p>Cet espace est vide.</p>
        <button onclick={() => void nouvelleNote("")}>Créer une note</button>
      </div>
    {/each}
  </div>

  {#if espace}
    <div class="modeles">
      <div class="section">
        <button
          class="repli"
          aria-expanded={etat.sectionModeles}
          title={etat.sectionModeles ? "Replier les modèles" : "Déplier les modèles"}
          onclick={basculerSectionModeles}
        >
          <Icone nom={etat.sectionModeles ? "chevron-bas" : "chevron-droit"} taille={11} />
          <span class="libelle">Modèles</span>
        </button>
        <span class="compte">{etat.modeles.length}</span>
        <span class="pousse"></span>
        <button class="outil" title="Nouveau modèle" aria-label="Nouveau modèle" onclick={() => ouvrirPalette({ genre: "modeles" })}>
          <Icone nom="plus" taille={14} />
        </button>
      </div>
      {#if etat.sectionModeles}
        <div class="liste-modeles">
          {#each etat.modeles as modele (modele.nom)}
            <div class="modele">
              <button
                class="raccourci"
                title="Nouvelle note depuis ce modèle"
                onclick={() => void nouvelleNote(etat.dossierCourant, modele.nom)}
                oncontextmenu={(e) => {
                  e.preventDefault();
                  menuModele(e.clientX, e.clientY, modele);
                }}
              >
                <Icone nom="note-plus" taille={15} />
                <span class="texte">{modele.nom}</span>
              </button>
              <button class="outil modifier" title="Modifier le modèle" aria-label={`Modifier le modèle ${modele.nom}`} onclick={() => void ouvrirModele(modele.nom)}>
                <Icone nom="crayon" taille={13} />
              </button>
            </div>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</aside>

<style>
  aside {
    width: 256px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    background: var(--fond-lateral);
    border-right: 1px solid var(--bord);
  }
  .titre {
    height: var(--hauteur-titre);
    flex-shrink: 0;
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
  .modele .modifier {
    visibility: hidden;
    flex-shrink: 0;
  }
  .modele:hover .modifier,
  .modele .modifier:focus-visible {
    visibility: visible;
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
