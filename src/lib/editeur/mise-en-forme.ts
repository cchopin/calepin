// Raccourcis de mise en forme : gras, italique, code, barré, et case à cocher de la ligne.

import { EditorSelection, type EditorState, type TransactionSpec } from "@codemirror/state";

export type Marque = "**" | "*" | "`" | "~~";

/** Nombre d'étoiles collées avant `position` (ou après, avec `sens` = 1). */
function etoiles(etat: EditorState, position: number, sens: -1 | 1): number {
  let n = 0;
  for (;;) {
    const p = sens === -1 ? position - n - 1 : position + n;
    if (p < 0 || p >= etat.doc.length || etat.sliceDoc(p, p + 1) !== "*") return n;
    n++;
  }
}

/** Vrai si le passage [de, a] est déjà entouré de la marque. */
function entoure(etat: EditorState, de: number, a: number, marque: Marque): boolean {
  if (marque === "*" || marque === "**") {
    // Une étoile seule est de l'italique, deux du gras, trois les deux à la fois.
    const n = Math.min(etoiles(etat, de, -1), etoiles(etat, a, 1));
    return marque === "*" ? n === 1 || n === 3 : n >= 2;
  }
  const n = marque.length;
  return etat.sliceDoc(Math.max(0, de - n), de) === marque && etat.sliceDoc(a, a + n) === marque;
}

/**
 * Pose la marque autour de la sélection, ou la retire si elle y est déjà. Sans sélection, le
 * mot sous le curseur est concerné ; hors d'un mot, la marque est ouverte et fermée, curseur
 * au milieu.
 */
export function basculerMarque(etat: EditorState, marque: Marque): TransactionSpec {
  const n = marque.length;
  return {
    ...etat.changeByRange((plage) => {
      let { from: de, to: a } = plage;
      if (plage.empty) {
        if (entoure(etat, de, de, marque) && etat.sliceDoc(de - n, de) === marque) {
          // Marque tout juste ouverte et encore vide : elle se referme.
          return { changes: { from: de - n, to: de + n }, range: EditorSelection.cursor(de - n) };
        }
        const mot = etat.wordAt(de);
        if (!mot) {
          return { changes: { from: de, insert: marque + marque }, range: EditorSelection.cursor(de + n) };
        }
        de = mot.from;
        a = mot.to;
      }
      const decale = (position: number, ecart: number) => Math.max(0, position + ecart);
      if (entoure(etat, de, a, marque)) {
        return {
          changes: [
            { from: de - n, to: de },
            { from: a, to: a + n },
          ],
          range: plage.empty
            ? EditorSelection.cursor(decale(plage.from, -n))
            : EditorSelection.range(de - n, a - n),
        };
      }
      const texte = etat.sliceDoc(de, a);
      const dedans =
        texte.length >= 2 * n + 1 &&
        texte.startsWith(marque) &&
        texte.endsWith(marque) &&
        // « **gras** » sélectionné en entier n'est pas de l'italique à retirer.
        !(marque === "*" && texte.startsWith("**") && !texte.startsWith("***"));
      if (dedans) {
        return {
          changes: [
            { from: de, to: de + n },
            { from: a - n, to: a },
          ],
          range: EditorSelection.range(de, a - 2 * n),
        };
      }
      return {
        changes: [
          { from: de, insert: marque },
          { from: a, insert: marque },
        ],
        range: plage.empty ? EditorSelection.cursor(plage.from + n) : EditorSelection.range(de + n, a + n),
      };
    }),
    scrollIntoView: true,
    userEvent: "input",
  };
}

const CASE = /^(\s*(?:>\s*)*(?:[-*+]|\d+[.)])\s+)\[([ xX])\]/;
const PUCE = /^(\s*(?:>\s*)*(?:[-*+]|\d+[.)])\s+)/;
const RETRAIT = /^(\s*(?:>\s*)*)/;

/** Ligne dont la case est cochée ou décochée ; une ligne sans case en reçoit une. */
export function caseBasculee(ligne: string): string {
  const coche = CASE.exec(ligne);
  if (coche) return ligne.replace(CASE, `$1[${coche[2] === " " ? "x" : " "}]`);
  if (PUCE.test(ligne)) return ligne.replace(PUCE, "$1[ ] ");
  return ligne.replace(RETRAIT, "$1- [ ] ");
}

/** Coche, décoche ou crée la case des lignes sélectionnées. */
export function basculerCase(etat: EditorState): TransactionSpec {
  const vues = new Set<number>();
  const changes: { from: number; to: number; insert: string }[] = [];
  for (const plage of etat.selection.ranges) {
    const derniere = etat.doc.lineAt(plage.to).number;
    for (let numero = etat.doc.lineAt(plage.from).number; numero <= derniere; numero++) {
      if (vues.has(numero)) continue;
      vues.add(numero);
      const ligne = etat.doc.line(numero);
      // Une sélection de plusieurs lignes ne crée pas de case sur les lignes vides.
      if (ligne.text.trim() === "" && !plage.empty) continue;
      // Seul le début de la ligne change : le curseur et la sélection restent en place.
      const nouvelle = caseBasculee(ligne.text);
      let debut = 0;
      while (debut < ligne.text.length && ligne.text[debut] === nouvelle[debut]) debut++;
      let fin = 0;
      while (
        fin < ligne.text.length - debut &&
        fin < nouvelle.length - debut &&
        ligne.text[ligne.text.length - 1 - fin] === nouvelle[nouvelle.length - 1 - fin]
      ) {
        fin++;
      }
      changes.push({
        from: ligne.from + debut,
        to: ligne.to - fin,
        insert: nouvelle.slice(debut, nouvelle.length - fin),
      });
    }
  }
  const lot = etat.changes(changes);
  return { changes: lot, selection: etat.selection.map(lot, 1), scrollIntoView: true, userEvent: "input" };
}
