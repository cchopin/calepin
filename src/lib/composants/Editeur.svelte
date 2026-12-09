<script lang="ts">
  import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
  import { markdown, markdownLanguage } from "@codemirror/lang-markdown";
  import { yamlFrontmatter } from "@codemirror/lang-yaml";
  import { Annotation, EditorState, Facet } from "@codemirror/state";
  import { drawSelection, EditorView, keymap } from "@codemirror/view";
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { onMount, untrack } from "svelte";
  import * as api from "../api";
  import { dossierParent } from "../chemins";
  import { apercu } from "../editeur/apercu";
  import { imageCollee, nomCapture, preparerImage } from "../editeur/images";
  import { langageDuBloc } from "../editeur/langages";
  import { cheminImage, classerLien, encoderCible } from "../editeur/liens";
  import { theme } from "../editeur/theme";
  import { etat, marquerModifie, ouvrirNote, pont, signaler } from "../etat.svelte";

  let hote: HTMLDivElement;
  let vue: EditorView | undefined;
  let courant: number | null = null;
  /** État CodeMirror (texte, sélection, historique) des onglets en arrière-plan. */
  const etats = new Map<number, EditorState>();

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
  }

  async function collerImage(fichier: File, id: number) {
    const onglet = etat.onglets.find((o) => o.id === id);
    if (!onglet) return;
    try {
      const { octets, extension } = await preparerImage(fichier);
      const nom = `${nomCapture(new Date())}.${extension}`;
      const chemin = await api.enregistrerImage(onglet.espace, dossierParent(onglet.chemin), nom, octets);
      if (!vue || courant !== id) return;
      vue.dispatch(vue.state.replaceSelection(`![](${encoderCible(chemin)})`), { scrollIntoView: true });
    } catch (e) {
      signaler(e);
    }
  }

  const extensions = [
    history(),
    drawSelection(),
    EditorView.lineWrapping,
    yamlFrontmatter({ content: markdown({ base: markdownLanguage, codeLanguages: langageDuBloc }) }),
    theme,
    apercu({ urlImage, ouvrirLien }),
    keymap.of([...defaultKeymap, ...historyKeymap, indentWithTab]),
    EditorView.domEventHandlers({
      paste(e) {
        const image = imageCollee(e.clipboardData);
        if (!image || courant === null) return false;
        e.preventDefault();
        void collerImage(image, courant);
        return true;
      },
    }),
    EditorView.updateListener.of((maj) => {
      if (!maj.docChanged || courant === null) return;
      if (maj.transactions.every((t) => t.annotation(externe))) return;
      marquerModifie(courant);
    }),
  ];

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
    pont.oublier = (id) => {
      etats.delete(id);
      if (courant === id) courant = null;
    };

    return () => vue?.destroy();
  });

  // Change de document quand l'onglet actif change.
  $effect(() => {
    const id = etat.actif;
    if (!vue || id === courant) return;
    if (courant !== null) etats.set(courant, vue.state);
    courant = id;
    if (id === null) return;
    const contenu = untrack(() => etat.onglets.find((o) => o.id === id)?.contenu ?? "");
    vue.setState(etats.get(id) ?? creerEtat(contenu, id));
    etats.delete(id);
    vue.focus();
  });
</script>

<div class="editeur" class:masque={etat.actif === null} bind:this={hote}></div>
{#if etat.actif === null}
  <div class="vide">
    <p>Aucune note ouverte</p>
    <p class="aide">Choisissez une note dans la barre latérale, ou créez-en une avec Cmd+N.</p>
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
    color: var(--texte-discret);
  }
  .vide p {
    margin: 2px 0;
  }
  .aide {
    font-size: 12px;
  }
</style>
