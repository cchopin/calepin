// Secrets signalés pendant la frappe : la ligne est marquée dès qu'un mot de passe, une clé
// ou un token y est reconnu, sans attendre que la synchronisation refuse le commit.

import { StateEffect, StateField, type EditorState, type Extension } from "@codemirror/state";
import { Decoration, EditorView, ViewPlugin, type DecorationSet, type ViewUpdate } from "@codemirror/view";
import { tr, traduireErreur } from "../langue";

export interface SecretTrouve {
  /** Ligne du secret, numérotée à partir de 1. */
  ligne: number;
  regle: string;
}

/** Cherche les secrets du texte. L'état sert à savoir de quelle note il s'agit. */
export type Analyseur = (etat: EditorState, texte: string) => Promise<SecretTrouve[]>;

const DELAI = 700;

const definirSecrets = StateEffect.define<SecretTrouve[]>();

/** Décorations des lignes signalées ; les lignes hors du document sont ignorées. */
export function decorer(etat: EditorState, secrets: SecretTrouve[]): DecorationSet {
  const parLigne = new Map<number, string[]>();
  for (const { ligne, regle } of secrets) {
    if (ligne < 1 || ligne > etat.doc.lines) continue;
    parLigne.set(ligne, [...(parLigne.get(ligne) ?? []), regle]);
  }
  return Decoration.set(
    [...parLigne.entries()]
      .sort(([a], [b]) => a - b)
      .map(([ligne, regles]) =>
        Decoration.line({
          class: "cm-secret",
          attributes: {
            title: tr("Secret détecté ({0}). La synchronisation sera bloquée tant qu'il est là.", [...new Set(regles)].map((regle) => traduireErreur(regle)).join(", ")),
          },
        }).range(etat.doc.line(ligne).from),
      ),
  );
}

const champ = StateField.define<DecorationSet>({
  create: () => Decoration.none,
  update(valeur, transaction) {
    for (const effet of transaction.effects) {
      if (effet.is(definirSecrets)) return decorer(transaction.state, effet.value);
    }
    // En attendant la prochaine analyse, les marques suivent le texte.
    return transaction.docChanged ? valeur.map(transaction.changes) : valeur;
  },
  provide: (f) => EditorView.decorations.from(f),
});

const styles = EditorView.baseTheme({
  ".cm-secret": {
    backgroundColor: "color-mix(in srgb, var(--erreur-texte, #c0392b) 13%, transparent)",
    boxShadow: "inset 3px 0 0 var(--erreur-texte, #c0392b)",
  },
});

/** Extension qui analyse la note à l'ouverture, puis après chaque pause de frappe. */
export function secrets(analyser: Analyseur): Extension {
  const surveillance = ViewPlugin.fromClass(
    class {
      minuterie: ReturnType<typeof setTimeout> | undefined;
      detruit = false;

      constructor(readonly vue: EditorView) {
        this.planifier(0);
      }

      update(maj: ViewUpdate) {
        // Un changement d'état complet (autre onglet) ou de texte relance l'analyse.
        if (maj.docChanged || maj.startState.doc !== maj.state.doc) this.planifier(DELAI);
      }

      planifier(delai: number) {
        clearTimeout(this.minuterie);
        this.minuterie = setTimeout(() => void this.analyser(), delai);
      }

      async analyser() {
        const etat = this.vue.state;
        let trouves: SecretTrouve[];
        try {
          trouves = await analyser(etat, etat.doc.toString());
        } catch {
          return;
        }
        // Le texte a changé pendant l'analyse : une autre est déjà prévue.
        if (this.detruit || this.vue.state.doc !== etat.doc) return;
        this.vue.dispatch({ effects: definirSecrets.of(trouves) });
      }

      destroy() {
        this.detruit = true;
        clearTimeout(this.minuterie);
      }
    },
  );
  return [champ, surveillance, styles];
}
