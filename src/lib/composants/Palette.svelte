<script lang="ts">
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { dossierParent, nomDeBase, titre } from "../chemins";
  import {
    changerEspace,
    commande,
    creerNoteNommee,
    deplacer,
    etat,
    ongletActif,
    ouvrirA,
    rafraichirArbre,
    signaler,
  } from "../etat.svelte";
  import { classer } from "../palette";

  interface Ligne {
    cle: string;
    genre: "Commande" | "Note" | "Espace" | "Dossier" | "Créer";
    libelle: string;
    detail?: string;
    raccourci?: string;
    /** Renvoie vrai pour garder la palette ouverte (changement de mode). */
    action: () => boolean | void;
  }

  const LIMITE = 40;

  let requete = $state("");
  let choisie = $state(0);
  /** Chemin de la note à déplacer : la palette liste alors les dossiers. */
  let aDeplacer = $state<string | null>(null);
  let notes = $state<api.NoteListee[]>([]);
  let champ: HTMLInputElement;
  let liste: HTMLDivElement;

  const fermer = () => (etat.palette = false);
  const nomEspace = (id: string) => etat.espaces.find((e) => e.id === id)?.nom ?? id;

  onMount(() => {
    champ.focus();
    api.listerNotes().then((n) => (notes = n), signaler);
  });

  function dossiers(noeuds: api.Noeud[]): string[] {
    return noeuds.flatMap((n) => (n.dossier ? [n.chemin, ...dossiers(n.enfants)] : []));
  }

  async function choisirDeplacement() {
    const onglet = ongletActif();
    if (!onglet) return;
    if (onglet.espace !== etat.espaceActif) await changerEspace(onglet.espace);
    else await rafraichirArbre();
    aDeplacer = onglet.chemin;
    requete = "";
    await tick();
    champ.focus();
  }

  function simple(libelle: string, identifiant: string, raccourci?: string): Ligne {
    return { cle: `c:${identifiant}`, genre: "Commande", libelle, raccourci, action: () => commande(identifiant) };
  }

  const commandes = $derived.by((): Ligne[] => {
    const ouverte = etat.actif !== null;
    return [
      simple("Nouvelle note", "nouvelle-note", "Cmd N"),
      simple("Journal du jour", "journal", "Cmd J"),
      simple("Note de réunion", "note-reunion", "Cmd Maj M"),
      simple("Rechercher dans les notes", "rechercher", "Cmd Maj F"),
      simple("Actions ouvertes", "actions-ouvertes", "Cmd Maj A"),
      { cle: "c:capture", genre: "Commande", libelle: "Capture rapide", action: () => void api.ouvrirCapture() },
      ...(ouverte
        ? [
            {
              cle: "c:deplacer",
              genre: "Commande" as const,
              libelle: "Déplacer la note vers...",
              action: () => {
                void choisirDeplacement();
                return true;
              },
            },
            simple("Compte rendu par mail", "compte-rendu"),
            simple("Insérer un tableau", "inserer-tableau", "Cmd Option T"),
            simple("Fermer l'onglet", "fermer-onglet", "Cmd W"),
          ]
        : []),
      simple("Nouveau dossier", "nouveau-dossier", "Cmd Maj N"),
      simple("Synchroniser maintenant", "synchroniser", "Cmd Maj S"),
      simple("Dépôt distant...", "depot-distant"),
      {
        cle: "c:espace",
        genre: "Commande",
        libelle: "Ajouter un espace...",
        action: () => void (etat.dialogueEspace = true),
      },
      ...etat.espaces
        .filter((e) => e.id !== etat.espaceActif)
        .map(
          (e): Ligne => ({
            cle: `e:${e.id}`,
            genre: "Espace",
            libelle: `Changer d'espace : ${e.nom}`,
            action: () => void changerEspace(e.id),
          }),
        ),
    ];
  });

  const lignes = $derived.by((): Ligne[] => {
    if (aDeplacer !== null) {
      const source = aDeplacer;
      const destinations = ["", ...dossiers(etat.arbre)].filter((d) => d !== dossierParent(source));
      return classer(
        destinations.map(
          (d): Ligne => ({
            cle: `d:${d}`,
            genre: "Dossier",
            libelle: d === "" ? "Racine de l'espace" : d,
            action: () => void deplacer(source, d),
          }),
        ),
        requete,
        LIMITE,
      );
    }
    const desNotes = notes.map(
      (n): Ligne => ({
        cle: `n:${n.espace}:${n.chemin}`,
        genre: "Note",
        libelle: titre(nomDeBase(n.chemin)),
        detail: [nomEspace(n.espace), dossierParent(n.chemin)].filter(Boolean).join(" / "),
        action: () => void ouvrirA(n.espace, n.chemin),
      }),
    );
    // Sans rien de tapé : les commandes d'abord. Dès qu'on tape : la meilleure correspondance.
    const trouvees = classer([...commandes, ...desNotes], requete, LIMITE);
    const nom = requete.trim();
    if (nom !== "" && etat.espaceActif) {
      trouvees.push({
        cle: "creer",
        genre: "Créer",
        libelle: `Créer la note « ${nom} »`,
        detail: [nomEspace(etat.espaceActif), etat.dossierCourant].filter(Boolean).join(" / "),
        action: () => void creerNoteNommee(nom),
      });
    }
    return trouvees;
  });

  $effect(() => {
    void requete;
    void aDeplacer;
    choisie = 0;
  });

  function executer(ligne: Ligne | undefined) {
    if (!ligne) return;
    const garder = ligne.action();
    if (garder !== true) fermer();
  }

  async function touche(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      if (aDeplacer !== null) aDeplacer = null;
      else fermer();
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const n = lignes.length;
      if (n === 0) return;
      choisie = (choisie + (e.key === "ArrowDown" ? 1 : n - 1)) % n;
      await tick();
      liste.querySelector(".choisie")?.scrollIntoView({ block: "nearest" });
    } else if (e.key === "Enter") {
      e.preventDefault();
      executer(lignes[choisie]);
    }
  }
</script>

<div class="voile" role="presentation" onclick={fermer}>
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="palette" role="dialog" aria-modal="true" aria-label="Palette de commandes" tabindex="-1" onclick={(e) => e.stopPropagation()}>
    <input
      bind:this={champ}
      bind:value={requete}
      onkeydown={touche}
      type="text"
      spellcheck="false"
      autocomplete="off"
      placeholder={aDeplacer !== null
        ? `Déplacer « ${titre(nomDeBase(aDeplacer))} » vers...`
        : "Ouvrir une note, lancer une commande, créer une note..."}
    />
    <div class="liste" bind:this={liste} role="listbox">
      {#each lignes as ligne, i (ligne.cle)}
        <button
          class:choisie={i === choisie}
          role="option"
          aria-selected={i === choisie}
          tabindex="-1"
          onmousemove={() => (choisie = i)}
          onclick={() => executer(ligne)}
        >
          <span class="genre">{ligne.genre}</span>
          <span class="libelle">{ligne.libelle}</span>
          {#if ligne.detail}<span class="detail">{ligne.detail}</span>{/if}
          {#if ligne.raccourci}<span class="raccourci">{ligne.raccourci}</span>{/if}
        </button>
      {:else}
        <p>Aucun résultat.</p>
      {/each}
    </div>
  </div>
</div>

<style>
  .voile {
    position: fixed;
    inset: 0;
    z-index: 20;
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding-top: 12vh;
    background: rgba(0, 0, 0, 0.3);
  }
  .palette {
    width: min(600px, 92vw);
    display: flex;
    flex-direction: column;
    background: var(--fond-flottant);
    border: 1px solid var(--bord);
    border-radius: 12px;
    box-shadow: 0 16px 48px rgba(0, 0, 0, 0.35);
    overflow: hidden;
    outline: none;
  }
  input[type="text"]:focus-visible {
    outline: none;
  }
  input[type="text"] {
    padding: 14px 16px;
    font-size: 15px;
    border: none;
    border-bottom: 1px solid var(--bord);
    border-radius: 0;
    background: transparent;
    color: var(--texte);
    outline: none;
    box-shadow: none;
  }
  .liste {
    max-height: min(420px, 60vh);
    overflow: auto;
    padding: 6px;
  }
  .liste button {
    width: 100%;
    display: flex;
    align-items: baseline;
    gap: 10px;
    padding: 7px 10px;
    border: none;
    border-radius: 7px;
    background: transparent;
    text-align: left;
    box-shadow: none;
  }
  .liste button.choisie {
    background: var(--fond-actif);
  }
  .genre {
    flex: none;
    width: 68px;
    font-size: 11px;
    color: var(--texte-discret);
  }
  .libelle {
    flex: none;
    max-width: 62%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .detail {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12px;
    color: var(--texte-discret);
  }
  .raccourci {
    margin-left: auto;
    flex: none;
    font-size: 11px;
    color: var(--texte-discret);
  }
  p {
    margin: 0;
    padding: 14px 10px;
    color: var(--texte-discret);
  }
</style>
