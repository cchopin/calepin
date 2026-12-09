<script lang="ts">
  import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
  import { markdown, markdownLanguage } from "@codemirror/lang-markdown";
  import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
  import { Annotation, EditorState } from "@codemirror/state";
  import { drawSelection, EditorView, keymap } from "@codemirror/view";
  import { tags } from "@lezer/highlight";
  import { onMount, untrack } from "svelte";
  import { etat, marquerModifie, pont } from "../etat.svelte";

  let hote: HTMLDivElement;
  let vue: EditorView | undefined;
  let courant: number | null = null;
  /** État CodeMirror (texte, sélection, historique) des onglets en arrière-plan. */
  const etats = new Map<number, EditorState>();

  /** Marque les remplacements venus du disque, qui ne doivent pas déclencher de sauvegarde. */
  const externe = Annotation.define<boolean>();

  const couleurs = HighlightStyle.define([
    { tag: tags.heading, fontWeight: "700" },
    { tag: tags.strong, fontWeight: "700" },
    { tag: tags.emphasis, fontStyle: "italic" },
    { tag: tags.strikethrough, textDecoration: "line-through" },
    { tag: [tags.link, tags.url], color: "var(--accent)" },
    { tag: tags.monospace, fontFamily: "var(--police-code)" },
    { tag: [tags.processingInstruction, tags.meta, tags.quote], color: "var(--texte-discret)" },
  ]);

  const theme = EditorView.theme({
    "&": { height: "100%", fontSize: "15px", backgroundColor: "var(--fond)", color: "var(--texte)" },
    "&.cm-focused": { outline: "none" },
    ".cm-scroller": { fontFamily: "inherit", lineHeight: "1.6", overflow: "auto" },
    ".cm-content": { maxWidth: "820px", margin: "0 auto", padding: "24px 32px 40vh", caretColor: "var(--texte)" },
    ".cm-cursor": { borderLeftColor: "var(--texte)" },
    "&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground": {
      backgroundColor: "var(--fond-actif)",
    },
  });

  const extensions = [
    history(),
    drawSelection(),
    EditorView.lineWrapping,
    markdown({ base: markdownLanguage }),
    syntaxHighlighting(couleurs),
    theme,
    keymap.of([...defaultKeymap, ...historyKeymap, indentWithTab]),
    EditorView.updateListener.of((maj) => {
      if (!maj.docChanged || courant === null) return;
      if (maj.transactions.every((t) => t.annotation(externe))) return;
      marquerModifie(courant);
    }),
  ];

  const creerEtat = (texte: string) => EditorState.create({ doc: texte, extensions });

  onMount(() => {
    vue = new EditorView({ parent: hote, state: creerEtat("") });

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
        etats.set(id, creerEtat(texte));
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
    vue.setState(etats.get(id) ?? creerEtat(contenu));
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
