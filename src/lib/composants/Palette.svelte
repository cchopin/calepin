<script lang="ts">
  import { touches, tr } from "../langue";
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { dossierParent, nomDeBase, titre } from "../chemins";
  import {
    associerModele,
    basculerRetroliens,
    changerEspace,
    commande,
    creerNoteNommee,
    deplacer,
    etat,
    nouvelleNote,
    ongletActif,
    ouvrirA,
    ouvrirModele,
    rafraichirArbre,
    pont,
    signaler,
    type ModePalette,
  } from "../etat.svelte";
  import { classer, noter, plier } from "../palette";
  import { titresDe } from "../plan";

  interface Ligne {
    cle: string;
    genre: "Commande" | "Note" | "Récente" | "Titre" | "Espace" | "Dossier" | "Modèle" | "Créer";
    libelle: string;
    detail?: string;
    raccourci?: string;
    /** Renvoie vrai pour garder la palette ouverte (changement de mode). */
    action: () => boolean | void;
  }

  type Mode = ModePalette | { genre: "deplacer"; chemin: string };

  const LIMITE = 40;
  /** Notes récentes proposées en tête quand rien n'est tapé. */
  const RECENTES = 7;

  let requete = $state("");
  let choisie = $state(0);
  let mode = $state<Mode>(etat.modePalette);
  let notes = $state<api.NoteListee[]>([]);
  let modeles = $state<api.ModelesEspace>({ modeles: [], par_dossier: {} });
  let champ: HTMLInputElement;
  let liste: HTMLDivElement;

  const fermer = () => (etat.palette = false);
  const nomEspace = (id: string) => etat.espaces.find((e) => e.id === id)?.nom ?? id;

  onMount(() => {
    champ.focus();
    api.listerNotes().then((n) => (notes = n), signaler);
    if (etat.espaceActif) api.listerModeles(etat.espaceActif).then((m) => (modeles = m), signaler);
  });

  function dossiers(noeuds: api.Noeud[]): string[] {
    return noeuds.flatMap((n) => (n.dossier ? [n.chemin, ...dossiers(n.enfants)] : []));
  }

  /** Passe la palette dans un autre mode, champ vidé. */
  function passer(nouveau: Mode): true {
    mode = nouveau;
    requete = "";
    void tick().then(() => champ.focus());
    return true;
  }

  async function choisirDeplacement() {
    const onglet = ongletActif();
    if (!onglet) return;
    if (onglet.espace !== etat.espaceActif) await changerEspace(onglet.espace);
    else await rafraichirArbre();
    passer({ genre: "deplacer", chemin: onglet.chemin });
  }

  function simple(libelle: string, identifiant: string, raccourci?: string): Ligne {
    return { cle: `c:${identifiant}`, genre: "Commande", libelle, raccourci, action: () => commande(identifiant) };
  }

  const commandes = $derived.by((): Ligne[] => {
    const ouverte = etat.actif !== null;
    return [
      simple(tr("Nouvelle note"), "nouvelle-note", "Cmd N"),
      {
        cle: "c:depuis-modele",
        genre: "Commande",
        libelle: tr("Nouvelle note depuis un modèle..."),
        action: () => passer({ genre: "depuis-modele" }),
      },
      simple(tr("Journal du jour"), "journal", "Cmd J"),
      simple(tr("Journal à une date..."), "journal-date", "Cmd Maj J"),
      simple(tr("Note de réunion"), "note-reunion", "Cmd Maj M"),
      simple(tr("Rechercher dans les notes"), "rechercher", "Cmd Maj F"),
      simple(tr("Actions ouvertes"), "actions-ouvertes", "Cmd Maj A"),
      simple(tr("Tags"), "tags", "Cmd Maj T"),
      { cle: "c:capture", genre: "Commande", libelle: tr("Capture rapide"), action: () => void api.ouvrirCapture() },
      ...(ouverte
        ? [
            {
              cle: "c:deplacer",
              genre: "Commande" as const,
              libelle: tr("Déplacer la note vers..."),
              action: () => {
                void choisirDeplacement();
                return true;
              },
            },
            {
              cle: "c:retroliens",
              genre: "Commande" as const,
              libelle: etat.panneauRetroliens ? tr("Masquer les rétroliens") : tr("Afficher les rétroliens"),
              raccourci: "Cmd Maj B",
              action: basculerRetroliens,
            },
            simple(tr("Compte rendu par mail"), "compte-rendu"),
            simple(tr("Note précédente"), "note-precedente", "Cmd Option Gauche"),
            simple(tr("Note suivante"), "note-suivante", "Cmd Option Droite"),
            {
              cle: "c:plan",
              genre: "Commande" as const,
              libelle: tr("Plan de la note"),
              raccourci: "Cmd Maj O",
              action: () => passer({ genre: "plan" }),
            },
            simple(tr("Replier ou déplier la section"), "pli-section", "Cmd Option R"),
            simple(tr("Replier toutes les sections"), "pli-tout"),
            simple(tr("Déplier toutes les sections"), "pli-rien"),
            simple(tr("Rechercher dans la note"), "chercher-note", "Cmd F"),
            simple(tr("Renommer la note"), "renommer-note", "F2"),
            simple(
              etat.favoris.includes(ongletActif()?.chemin ?? "") && ongletActif()?.espace === etat.espaceActif
                ? tr("Retirer la note des favoris")
                : tr("Ajouter la note aux favoris"),
              "favori",
            ),
            simple(tr("Historique de la note"), "historique", "Cmd Maj H"),
            simple(tr("Exporter la note en HTML"), "exporter-html"),
            simple(tr("Exporter la note en PDF"), "exporter-pdf"),
            simple(tr("Exporter la note en Markdown"), "exporter-md"),
            simple(tr("Partager la note par un lien"), "partager"),
            simple(tr("Insérer un tableau"), "inserer-tableau", "Cmd Option T"),
            simple(tr("Insérer un bloc repliable"), "inserer-repliable"),
            simple(tr("Fermer l'onglet"), "fermer-onglet", "Cmd W"),
          ]
        : []),
      simple(tr("Nouveau dossier"), "nouveau-dossier", "Cmd Maj N"),
      { cle: "c:modeles", genre: "Commande", libelle: tr("Modifier un modèle..."), action: () => passer({ genre: "modeles" }) },
      {
        cle: "c:modele-espace",
        genre: "Commande",
        libelle: tr("Modèle par défaut de l'espace..."),
        action: () => passer({ genre: "modele-dossier", dossier: "" }),
      },
      simple(tr("Synchroniser maintenant"), "synchroniser", "Cmd Maj S"),
      simple(tr("Afficher ou masquer la barre latérale"), "volet-lateral", "Cmd Option S"),
      simple(tr("Raccourcis clavier"), "raccourcis"),
      simple(tr("Ouvrir l'espace d'exemple"), "espace-exemple"),
      simple(tr("Chercher une nouvelle version"), "mise-a-jour"),
      simple(tr("Réglages"), "reglages", "Cmd ,"),
      simple(tr("Dépôt distant..."), "depot-distant"),
      simple(tr("Chiffrement de l'espace..."), "chiffrement"),
      {
        cle: "c:espace",
        genre: "Commande",
        libelle: tr("Ajouter un espace..."),
        action: () => void (etat.dialogueEspace = true),
      },
      {
        cle: "c:obsidian",
        genre: "Commande",
        libelle: tr("Importer un coffre Obsidian..."),
        action: () => void (etat.dialogueObsidian = true),
      },
      ...etat.espaces
        .filter((e) => e.id !== etat.espaceActif)
        .map(
          (e): Ligne => ({
            cle: `e:${e.id}`,
            genre: "Espace",
            libelle: tr("Changer d'espace : {0}", e.nom),
            action: () => void changerEspace(e.id),
          }),
        ),
    ];
  });

  const origine = (m: api.Modele) => (!m.fourni ? tr("personnel") : m.personnalise ? tr("fourni, modifié") : tr("fourni"));

  const lignes = $derived.by((): Ligne[] => {
    const courant = mode;
    if (courant.genre === "deplacer") {
      const source = courant.chemin;
      const destinations = ["", ...dossiers(etat.arbre)].filter((d) => d !== dossierParent(source));
      return classer(
        destinations.map(
          (d): Ligne => ({
            cle: `d:${d}`,
            genre: "Dossier",
            libelle: d === "" ? tr("Racine de l'espace") : d,
            action: () => void deplacer(source, d),
          }),
        ),
        requete,
        LIMITE,
      );
    }
    if (courant.genre === "plan") {
      const onglet = ongletActif();
      const texte = onglet ? (pont.texte(onglet.id) ?? onglet.contenu) : "";
      // Le plan garde l'ordre de la note, même filtré.
      return titresDe(texte)
        .map(
          (t): Ligne => ({
            cle: `t:${t.ligne}`,
            genre: "Titre",
            libelle: "\u00a0\u00a0\u00a0".repeat(t.niveau - 1) + t.texte,
            detail: `ligne ${t.ligne}`,
            action: () => void setTimeout(() => pont.allerALigne(t.ligne)),
          }),
        )
        .filter((ligne) => noter(requete, ligne) !== null)
        .slice(0, 300);
    }
    if (courant.genre === "depuis-modele") {
      return classer(
        modeles.modeles.map(
          (m): Ligne => ({
            cle: `m:${m.nom}`,
            genre: "Modèle",
            libelle: m.nom,
            detail: origine(m),
            action: () => void nouvelleNote(etat.dossierCourant, m.nom),
          }),
        ),
        requete,
        LIMITE,
      );
    }
    if (courant.genre === "modeles") {
      const trouves = classer(
        modeles.modeles.map(
          (m): Ligne => ({
            cle: `m:${m.nom}`,
            genre: "Modèle",
            libelle: m.nom,
            detail: origine(m),
            action: () => void ouvrirModele(m.nom),
          }),
        ),
        requete,
        LIMITE,
      );
      const nom = requete.trim();
      if (nom !== "" && !modeles.modeles.some((m) => plier(m.nom) === plier(nom))) {
        trouves.push({ cle: "creer", genre: "Créer", libelle: tr("Créer le modèle « {0} »", nom), action: () => void ouvrirModele(nom) });
      }
      return trouves;
    }
    if (courant.genre === "modele-dossier") {
      const dossier = courant.dossier;
      const actuel = modeles.par_dossier[dossier] ?? null;
      return classer(
        [
          {
            cle: "aucun",
            genre: "Modèle" as const,
            libelle: tr("Aucun modèle"),
            detail: actuel === null ? tr("choix actuel") : undefined,
            action: () => void associerModele(dossier, null),
          },
          ...modeles.modeles.map(
            (m): Ligne => ({
              cle: `m:${m.nom}`,
              genre: "Modèle",
              libelle: m.nom,
              detail: actuel !== null && plier(actuel) === plier(m.nom) ? tr("choix actuel") : origine(m),
              action: () => void associerModele(dossier, m.nom),
            }),
          ),
        ],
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
    const nom = requete.trim();
    // Sans rien de tapé : les notes récentes (sauf celle affichée), puis les commandes.
    // Dès qu'on tape : la meilleure correspondance.
    let recentes: Ligne[] = [];
    if (nom === "") {
      const actif = ongletActif();
      const parCle = new Map(desNotes.map((ligne) => [ligne.cle, ligne]));
      recentes = etat.recents
        .filter((r) => !(actif && r.espace === actif.espace && r.chemin === actif.chemin))
        .map((r) => parCle.get(`n:${r.espace}:${r.chemin}`))
        .filter((ligne): ligne is Ligne => ligne !== undefined)
        .slice(0, RECENTES)
        .map((ligne) => ({ ...ligne, genre: "Récente" }));
    }
    const vues = new Set(recentes.map((ligne) => ligne.cle));
    const trouvees = [
      ...recentes,
      ...classer([...commandes, ...desNotes.filter((ligne) => !vues.has(ligne.cle))], requete, LIMITE - recentes.length),
    ];
    if (nom !== "" && etat.espaceActif) {
      trouvees.push({
        cle: "creer",
        genre: "Créer",
        libelle: tr("Créer la note « {0} »", nom),
        detail: [nomEspace(etat.espaceActif), etat.dossierCourant].filter(Boolean).join(" / "),
        action: () => void creerNoteNommee(nom),
      });
    }
    return trouvees;
  });

  const invite = $derived.by(() => {
    switch (mode.genre) {
      case "deplacer":
        return tr("Déplacer « {0} » vers...", titre(nomDeBase(mode.chemin)));
      case "plan":
        return tr("Aller à un titre de la note...");
      case "depuis-modele":
        return tr("Nouvelle note depuis le modèle...");
      case "modeles":
        return tr("Modèle à modifier, ou nom d'un nouveau modèle...");
      case "modele-dossier":
        return mode.dossier === ""
          ? tr("Modèle des nouvelles notes de l'espace...")
          : tr("Modèle des nouvelles notes de « {0} »...", mode.dossier);
      default:
        return tr("Ouvrir une note, lancer une commande, créer une note...");
    }
  });

  $effect(() => {
    void requete;
    void mode;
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
      // Un mode ouvert depuis la liste générale y revient ; ouvert directement, il se ferme.
      if (mode.genre !== "tout" && etat.modePalette.genre === "tout") passer({ genre: "tout" });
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
  <div class="palette" role="dialog" aria-modal="true" aria-label={tr("Palette de commandes")} tabindex="-1" onclick={(e) => e.stopPropagation()}>
    <input
      bind:this={champ}
      bind:value={requete}
      onkeydown={touche}
      type="text"
      spellcheck="false"
      autocomplete="off"
      placeholder={invite}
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
          <span class="genre">{tr(ligne.genre)}</span>
          <span class="libelle">{ligne.libelle}</span>
          {#if ligne.detail}<span class="detail">{ligne.detail}</span>{/if}
          {#if ligne.raccourci}<span class="raccourci">{touches(ligne.raccourci)}</span>{/if}
        </button>
      {:else}
        <p>{tr("Aucun résultat.")}</p>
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
