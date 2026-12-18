<script lang="ts">
  import { touches, tr } from "../langue";
  import { ecrireLargeurs, lireLargeurs } from "../tableaux/largeurs";
  import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
  import { markdown, markdownLanguage } from "@codemirror/lang-markdown";
  import { yamlFrontmatter } from "@codemirror/lang-yaml";
  import { syntaxTree } from "@codemirror/language";
  import { openSearchPanel, search, searchKeymap } from "@codemirror/search";
  import { Annotation, EditorState, Facet, Prec } from "@codemirror/state";
  import { drawSelection, EditorView, keymap } from "@codemirror/view";
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { onMount, untrack } from "svelte";
  import * as api from "../api";
  import { dossierParent } from "../chemins";
  import { actualiserApercu, apercu } from "../editeur/apercu";
  import { completion } from "../editeur/completion";
  import { titreDe } from "../editeur/liens-internes";
  import { imageCollee, nomImage, nomPiece, preparerImage } from "../editeur/images";
  import { langageDuBloc } from "../editeur/langages";
  import { suivreTheme } from "../editeur/mermaid";
  import { basculerCase, basculerMarque, type Marque } from "../editeur/mise-en-forme";
  import { basculerSectionCourante, pliage, toutDeplier, toutReplier } from "../editeur/pliage";
  import { basculerRepliables, repliable } from "../editeur/repliable";
  import { secrets } from "../editeur/secrets";
  import { cheminImage, classerLien, encoderCible, lienColle } from "../editeur/liens";
  import { insertionBloc, reformaterTableaux } from "../editeur/tableau";
  import { theme } from "../editeur/theme";
  import { statistiques } from "../espaces";
  import {
    annuaire,
    etat,
    marquerModifie,
    nouvelleNote,
    ouvrirLienInterne,
    ouvrirMenu,
    ouvrirNote,
    ouvrirTag,
    pont,
    signaler,
    viser, garderOnglet } from "../etat.svelte";
  import Icone from "./Icone.svelte";
  import { tableauColle } from "../tableaux/coller";
  import { formater } from "../tableaux/modele";

  let hote: HTMLDivElement;
  let vue: EditorView | undefined;
  let courant: number | null = null;
  /** État CodeMirror (texte, sélection, historique) des onglets en arrière-plan. */
  const etats = new Map<number, EditorState>();
  /** Défilement de chaque onglet quitté, pour le retrouver au retour. */
  const defilements = new Map<number, ReturnType<EditorView["scrollSnapshot"]>>();

  /** Textes de la recherche dans la note. */
  const PHRASES = {
    Find: tr("Rechercher"),
    Replace: tr("Remplacer par"),
    next: tr("Suivant"),
    previous: tr("Précédent"),
    all: tr("Tout sélectionner"),
    "match case": tr("Respecter la casse"),
    "by word": tr("Mot entier"),
    regexp: tr("Expression régulière"),
    replace: tr("Remplacer"),
    "replace all": tr("Tout remplacer"),
    close: tr("Fermer"),
    "current match": tr("résultat courant"),
    "replaced $ matches": tr("$ remplacements faits"),
    "replaced match on line $": tr("remplacement fait ligne $"),
    "on line": "ligne",
    "Go to line": tr("Aller à la ligne"),
    go: tr("Aller"),
  };

  /** Marque les remplacements venus du disque, qui ne doivent pas déclencher de sauvegarde. */
  const externe = Annotation.define<boolean>();
  /** Onglet auquel appartient un état d'éditeur. */
  const idOnglet = Facet.define<number, number>({ combine: (valeurs) => valeurs[0] ?? -1 });

  const ongletDe = (etatEditeur: EditorState) =>
    etat.onglets.find((o) => o.id === etatEditeur.facet(idOnglet));

  function urlImage(etatEditeur: EditorState, src: string): string | null {
    const onglet = ongletDe(etatEditeur);
    const espace = etat.espaces.find((e) => e.id === onglet?.espace);
    if (!onglet || !espace) return null;
    const chemin = cheminImage(src, dossierParent(onglet.chemin));
    return chemin === null ? null : convertFileSrc(`${espace.chemin}/${chemin}`);
  }

  function ouvrirLien(etatEditeur: EditorState, url: string) {
    const onglet = ongletDe(etatEditeur);
    if (!onglet) return;
    const cible = classerLien(url, dossierParent(onglet.chemin));
    if (cible.genre === "externe") openUrl(cible.url).catch(signaler);
    else if (cible.genre === "note") void ouvrirNote(onglet.espace, cible.chemin);
    else if (cible.genre === "fichier") api.ouvrirPiece(onglet.espace, cible.chemin).catch(signaler);
  }

  /**
   * Enregistre des fichiers dans `assets/` et insère leurs liens à `position` (ou au curseur) :
   * une image s'affiche dans la note, toute autre pièce jointe devient un lien.
   */
  async function insererFichiers(fichiers: File[], id: number, position?: number) {
    const onglet = etat.onglets.find((o) => o.id === id);
    if (!onglet || fichiers.length === 0) return;
    try {
      const liens: string[] = [];
      for (const fichier of fichiers) {
        if (!fichier.type.startsWith("image/")) {
          let octets: Uint8Array;
          try {
            octets = new Uint8Array(await fichier.arrayBuffer());
          } catch {
            // Un dossier déposé depuis le Finder ne se lit pas comme un fichier.
            throw new Error(tr("« {0} » ne peut pas être joint : seuls les fichiers le sont, pas les dossiers.", fichier.name));
          }
          const nom = nomPiece(fichier.name, new Date());
          const chemin = await api.enregistrerPiece(onglet.espace, dossierParent(onglet.chemin), nom, octets);
          liens.push(`[${fichier.name.replace(/[\[\]]/g, "")}](${encoderCible(chemin)})`);
          continue;
        }
        const { octets, extension } = await preparerImage(fichier);
        const nom = `${nomImage(fichier.name, new Date())}.${extension}`;
        const chemin = await api.enregistrerImage(onglet.espace, dossierParent(onglet.chemin), nom, octets);
        liens.push(`![](${encoderCible(chemin)})`);
      }
      if (!vue || courant !== id) return;
      const texte = liens.join("\n\n");
      if (position === undefined) {
        vue.dispatch(vue.state.replaceSelection(texte), { scrollIntoView: true });
      } else {
        const ou = Math.min(position, vue.state.doc.length);
        vue.dispatch({
          changes: { from: ou, insert: texte },
          selection: { anchor: ou + texte.length },
          scrollIntoView: true,
        });
      }
      vue.focus();
    } catch (e) {
      signaler(e);
    }
  }

  function dansDuCode(etatEditeur: EditorState): boolean {
    let noeud = syntaxTree(etatEditeur).resolveInner(etatEditeur.selection.main.from, -1);
    for (;;) {
      if (/^(FencedCode|CodeBlock|InlineCode|Frontmatter)$/.test(noeud.name)) return true;
      if (!noeud.parent) return false;
      noeud = noeud.parent;
    }
  }

  const extensions = [
    history(),
    drawSelection(),
    EditorView.lineWrapping,
    yamlFrontmatter({ content: markdown({ base: markdownLanguage, codeLanguages: langageDuBloc }) }),
    theme,
    apercu({
      urlImage,
      ouvrirLien,
      menu: ouvrirMenu,
      exporter: async (nom, octets) => void (await api.exporterFichier(nom, octets)),
      signaler,
      lienInterne: {
        existe(etatEditeur, cible) {
          const onglet = ongletDe(etatEditeur);
          if (!onglet) return false;
          const visee = viser(onglet.espace, onglet.chemin, cible);
          return annuaire(visee.espace).resoudre(visee.cible, visee.depuis) !== null;
        },
        ouvrir(etatEditeur, cible) {
          const onglet = ongletDe(etatEditeur);
          if (onglet) void ouvrirLienInterne(onglet.espace, onglet.chemin, cible);
        },
      },
      ouvrirTag,
      largeurs: {
        lire(etatEditeur, entetes) {
          const onglet = ongletDe(etatEditeur);
          return onglet ? lireLargeurs(localStorage, `${onglet.espace}:${onglet.chemin}`, entetes) : null;
        },
        ecrire(etatEditeur, entetes, largeurs) {
          const onglet = ongletDe(etatEditeur);
          if (onglet) ecrireLargeurs(localStorage, `${onglet.espace}:${onglet.chemin}`, entetes, largeurs);
        },
      },
    }),
    completion({
      notes(etatEditeur) {
        const onglet = ongletDe(etatEditeur);
        if (!onglet) return [];
        const notes = annuaire(onglet.espace);
        const ici = notes.chemins
          .filter((chemin) => chemin !== onglet.chemin)
          .map((chemin) => ({ cible: notes.ecrire(chemin), titre: titreDe(chemin), dossier: dossierParent(chemin) }));
        // Les notes des autres espaces viennent ensuite, écrites `espace:note`.
        const ailleurs = etat.espaces
          .filter((espace) => espace.id !== onglet.espace)
          .flatMap((espace) => {
            const autres = annuaire(espace.id);
            return autres.chemins.map((chemin) => ({
              cible: `${espace.nom}:${autres.ecrire(chemin)}`,
              titre: titreDe(chemin),
              dossier: [espace.nom, dossierParent(chemin)].filter(Boolean).join(" / "),
            }));
          });
        return [...ici, ...ailleurs];
      },
      tags: () => etat.tags,
    }),
    secrets(async (etatEditeur, texte) => {
      const onglet = ongletDe(etatEditeur);
      return onglet ? await api.analyserSecrets(onglet.espace, onglet.chemin, texte) : [];
    }),
    pliage({ replier: tr("Replier la section"), deplier: tr("Déplier la section") }),
    repliable(),
    search({ top: true }),
    EditorState.phrases.of(PHRASES),
    Prec.high(
      keymap.of([
        {
          key: "Mod-Enter",
          run(vueCourante) {
            vueCourante.dispatch(basculerCase(vueCourante.state));
            return true;
          },
        },
        // L'éditeur reçoit ces touches avant le menu Format : elles sont liées ici aussi.
        ...Object.entries({ "Mod-b": "**", "Mod-i": "*", "Mod-e": "`", "Mod-Shift-x": "~~" } as const).map(
          ([key, marque]) => ({
            key,
            run(vueCourante: EditorView) {
              vueCourante.dispatch(basculerMarque(vueCourante.state, marque));
              return true;
            },
          }),
        ),
      ]),
    ),
    keymap.of([...searchKeymap, ...defaultKeymap, ...historyKeymap, indentWithTab]),
    EditorView.domEventHandlers({
      paste(e, vueCourante) {
        // Une adresse collée sur un texte sélectionné en fait un lien.
        const selection = vueCourante.state.selection;
        if (selection.ranges.length === 1 && !selection.main.empty && !dansDuCode(vueCourante.state)) {
          const { from, to } = selection.main;
          const lien = lienColle(vueCourante.state.sliceDoc(from, to), e.clipboardData?.getData("text/plain") ?? "");
          if (lien) {
            e.preventDefault();
            vueCourante.dispatch({
              changes: { from, to, insert: lien },
              selection: { anchor: from + lien.length },
              scrollIntoView: true,
              userEvent: "input.paste",
            });
            return true;
          }
        }
        // Dans du code, le texte est collé tel quel. Ailleurs, un contenu tabulaire devient un tableau.
        const tableau = dansDuCode(vueCourante.state) ? null : tableauColle(e.clipboardData);
        if (tableau) {
          e.preventDefault();
          vueCourante.dispatch({
            ...insertionBloc(vueCourante.state, formater(tableau)),
            scrollIntoView: true,
            userEvent: "input.paste",
          });
          return true;
        }
        const image = imageCollee(e.clipboardData);
        if (!image || courant === null) return false;
        e.preventDefault();
        void insererFichiers([image], courant);
        return true;
      },
      contextmenu(e, vueCourante) {
        // Un tableau ou un autre bloc a déjà ouvert son propre menu.
        if (e.defaultPrevented) return false;
        e.preventDefault();
        // Ce qui est inséré va là où l'on a cliqué, sauf si le clic est dans la sélection.
        const position = vueCourante.posAtCoords({ x: e.clientX, y: e.clientY });
        const { from, to, empty } = vueCourante.state.selection.main;
        if (position !== null && (empty || position < from || position > to)) {
          vueCourante.dispatch({ selection: { anchor: position } });
        }
        vueCourante.focus();
        api.menuEditeur().catch(signaler);
        return true;
      },
      dragover(e) {
        // Sans cela, le dépôt de fichiers n'est pas proposé à la page.
        if (e.dataTransfer?.types.includes("Files")) e.preventDefault();
        return false;
      },
      drop(e, vueCourante) {
        const fichiers = [...(e.dataTransfer?.files ?? [])];
        if (fichiers.length === 0 || courant === null) return false;
        e.preventDefault();
        const position = vueCourante.posAtCoords({ x: e.clientX, y: e.clientY }) ?? undefined;
        void insererFichiers(fichiers, courant, position);
        return true;
      },
    }),
    EditorView.updateListener.of((maj) => {
      if (maj.docChanged) etat.stats = statistiques(maj.state.doc.toString());
      if (!maj.docChanged || courant === null) return;
      if (maj.transactions.every((t) => t.annotation(externe))) return;
      marquerModifie(courant);
    }),
  ];

  const MARQUES: Record<string, Marque> = { gras: "**", italique: "*", code: "`", barre: "~~" };

  const creerEtat = (texte: string, id: number) =>
    EditorState.create({ doc: texte, extensions: [extensions, idOnglet.of(id)] });

  onMount(() => {
    vue = new EditorView({ parent: hote, state: creerEtat("", -1) });

    pont.texte = (id) => {
      if (id === courant && vue) return vue.state.doc.toString();
      return etats.get(id)?.doc.toString() ?? null;
    };
    pont.remplacer = (id, texte) => {
      if (id === courant && vue) {
        vue.dispatch({
          changes: { from: 0, to: vue.state.doc.length, insert: texte },
          annotations: externe.of(true),
        });
      } else {
        etats.set(id, creerEtat(texte, id));
      }
    };
    pont.normaliser = (id) => {
      if (id === courant && vue) {
        const changes = reformaterTableaux(vue.state);
        if (changes.length > 0) vue.dispatch({ changes, annotations: externe.of(true) });
      } else {
        const enAttente = etats.get(id);
        const changes = enAttente ? reformaterTableaux(enAttente) : [];
        if (enAttente && changes.length > 0) etats.set(id, enAttente.update({ changes }).state);
      }
    };
    pont.insererBloc = (bloc) => {
      if (!vue || courant === null) return;
      // Depuis un menu, le curseur est souvent au milieu d'une phrase : elle n'est pas coupée.
      vue.dispatch({ ...insertionBloc(vue.state, bloc, true), scrollIntoView: true, userEvent: "input" });
      vue.focus();
    };
    pont.allerALigne = (numero) => {
      if (!vue || courant === null) return;
      const ligne = vue.state.doc.line(Math.max(1, Math.min(numero, vue.state.doc.lines)));
      vue.dispatch({
        selection: { anchor: ligne.from },
        effects: EditorView.scrollIntoView(ligne.from, { y: "center" }),
      });
      vue.focus();
    };
    pont.chercher = () => {
      if (!vue || courant === null) return;
      openSearchPanel(vue);
      // Pas de correction ni de suggestion du système dans les champs de recherche.
      for (const champ of vue.dom.querySelectorAll<HTMLInputElement>(".cm-search input.cm-textfield")) {
        champ.spellcheck = false;
        champ.autocomplete = "off";
        champ.setAttribute("autocorrect", "off");
        champ.setAttribute("autocapitalize", "off");
      }
    };
    pont.formater = (genre) => {
      // Les raccourcis de menu valent pour toute l'application : seule la note au premier plan réagit.
      if (!vue || courant === null || !vue.hasFocus || !document.hasFocus()) return;
      if (genre === "case") vue.dispatch(basculerCase(vue.state));
      else if (MARQUES[genre]) vue.dispatch(basculerMarque(vue.state, MARQUES[genre]));
    };
    pont.plier = (genre) => {
      if (!vue || courant === null) return;
      if (genre === "tout") {
        toutReplier(vue);
        basculerRepliables(vue, false);
      } else if (genre === "rien") {
        toutDeplier(vue);
        basculerRepliables(vue, true);
      }
      else basculerSectionCourante(vue);
    };
    pont.oublier = (id) => {
      etats.delete(id);
      defilements.delete(id);
      if (courant === id) courant = null;
    };

    const arreterTheme = suivreTheme(vue);
    return () => {
      arreterTheme();
      vue?.destroy();
    };
  });

  // La liste des notes a changé : un lien vers une note absente peut être devenu valide.
  $effect(() => {
    void etat.revision;
    vue?.dispatch({ effects: actualiserApercu.of(null) });
  });

  // Change de document quand l'onglet actif change.
  $effect(() => {
    const id = etat.actif;
    if (!vue || id === courant) return;
    if (courant !== null) {
      etats.set(courant, vue.state);
      defilements.set(courant, vue.scrollSnapshot());
    }
    courant = id;
    if (id === null) return;
    const contenu = untrack(() => etat.onglets.find((o) => o.id === id)?.contenu ?? "");
    vue.setState(etats.get(id) ?? creerEtat(contenu, id));
    etats.delete(id);
    // Une note retrouve son défilement ; une note qu'on ouvre commence en haut.
    const defilement = defilements.get(id);
    defilements.delete(id);
    // La marge garde l'espace du haut de la page au-dessus de la première ligne.
    vue.dispatch({ effects: defilement ?? EditorView.scrollIntoView(0, { y: "start", yMargin: 200 }) });
    etat.stats = statistiques(vue.state.doc.toString());
    vue.focus();
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="editeur" class:masque={etat.actif === null} bind:this={hote} onmousedown={() => garderOnglet()}></div>
{#if etat.actif === null}
  <div class="vide">
    <span class="logo"><Icone nom="carnet" taille={30} /></span>
    <h2>{tr("Aucune note ouverte")}</h2>
    <p>{tr("Choisissez une note dans la barre latérale ou commencez-en une nouvelle.")}</p>
    <button class="principal" onclick={() => void nouvelleNote()}>{tr("Nouvelle note")}</button>
    <dl>
      <dt><kbd>{touches("Cmd")}</kbd> <kbd>K</kbd></dt>
      <dd>{tr("Palette de commandes")}</dd>
      <dt><kbd>{touches("Cmd")}</kbd> <kbd>N</kbd></dt>
      <dd>{tr("Nouvelle note")}</dd>
      <dt><kbd>{touches("Cmd")}</kbd> <kbd>{touches("Maj")}</kbd> <kbd>N</kbd></dt>
      <dd>{tr("Nouveau dossier")}</dd>
      <dt><kbd>{touches("Cmd")}</kbd> <kbd>{touches("Option")}</kbd> <kbd>T</kbd></dt>
      <dd>{tr("Insérer un tableau")}</dd>
      <dt><kbd>{touches("Cmd")}</kbd> <kbd>W</kbd></dt>
      <dd>{tr("Fermer l'onglet")}</dd>
    </dl>
  </div>
{/if}

<style>
  .editeur {
    flex: 1;
    min-height: 0;
    --police-code: ui-monospace, "SF Mono", Menlo, monospace;
    user-select: text;
    -webkit-user-select: text;
    cursor: text;
  }
  .editeur.masque {
    display: none;
  }
  .vide {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    color: var(--texte-discret);
  }
  .logo {
    display: grid;
    place-items: center;
    width: 60px;
    height: 60px;
    border-radius: 15px;
    background: var(--accent-doux);
    color: var(--accent);
  }
  h2 {
    margin: 8px 0 0;
    font-size: 16px;
    color: var(--texte);
  }
  p {
    margin: 0 0 8px;
  }
  dl {
    display: grid;
    grid-template-columns: auto auto;
    gap: 8px 14px;
    margin: 22px 0 0;
    padding: 14px 18px;
    border: 1px solid var(--bord);
    border-radius: 10px;
    font-size: 12px;
  }
  dt {
    text-align: right;
  }
  dd {
    margin: 0;
    align-self: center;
  }
</style>
