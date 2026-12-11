// Tableaux Markdown (GFM) : analyse, mise en forme alignée et opérations d'édition.
// Toutes les opérations renvoient un nouveau tableau sans modifier celui reçu.

export type Alignement = "gauche" | "centre" | "droite" | null;

export interface Tableau {
  entetes: string[];
  alignements: Alignement[];
  lignes: string[][];
}

/** Découpe une ligne de tableau en cellules, en respectant les barres échappées `\|`. */
function decouper(ligne: string): string[] {
  let texte = ligne.trim();
  if (texte.startsWith("|")) texte = texte.slice(1);
  if (/(^|[^\\])(\\\\)*\|$/.test(texte)) texte = texte.slice(0, -1);
  const cellules: string[] = [];
  let courante = "";
  for (let i = 0; i < texte.length; i++) {
    const c = texte[i];
    if (c === "\\" && i + 1 < texte.length) {
      courante += texte[i + 1] === "|" ? "|" : c + texte[i + 1];
      i++;
    } else if (c === "|") {
      cellules.push(courante.trim());
      courante = "";
    } else {
      courante += c;
    }
  }
  cellules.push(courante.trim());
  return cellules;
}

function alignementDe(cellule: string): Alignement | undefined {
  if (!/^:?-+:?$/.test(cellule)) return undefined;
  const gauche = cellule.startsWith(":");
  const droite = cellule.endsWith(":");
  return gauche && droite ? "centre" : droite ? "droite" : gauche ? "gauche" : null;
}

const ajuster = (cellules: string[], n: number) =>
  Array.from({ length: n }, (_, i) => cellules[i] ?? "");

/** Lit le source d'un tableau. `null` si ce n'est pas un tableau valide. */
export function analyser(source: string): Tableau | null {
  const lignes = source.split("\n").filter((l) => l.trim() !== "");
  if (lignes.length < 2) return null;
  const entetes = decouper(lignes[0]);
  const alignements = decouper(lignes[1]).map(alignementDe);
  if (alignements.length === 0 || alignements.includes(undefined)) return null;
  if (entetes.length !== alignements.length) return null;
  return {
    entetes,
    alignements: alignements as Alignement[],
    lignes: lignes.slice(2).map((l) => ajuster(decouper(l), entetes.length)),
  };
}

// Une barre déjà précédée d'une barre oblique inverse reste telle quelle : en ajouter une
// formerait `\\|`, que `decouper` lit comme la fin de la cellule.
const echapper = (cellule: string) =>
  cellule
    .replace(/\s*\n\s*/g, " ")
    .replace(/\\[^]|\|/g, (trouve) => (trouve === "|" ? "\\|" : trouve))
    .trim();

const largeur = (texte: string) => [...texte].length;

function remplir(texte: string, taille: number, alignement: Alignement): string {
  const manque = taille - largeur(texte);
  if (alignement === "droite") return " ".repeat(manque) + texte;
  if (alignement === "centre") {
    const avant = Math.floor(manque / 2);
    return " ".repeat(avant) + texte + " ".repeat(manque - avant);
  }
  return texte + " ".repeat(manque);
}

function separateur(taille: number, alignement: Alignement): string {
  if (alignement === "centre") return ":" + "-".repeat(taille - 2) + ":";
  if (alignement === "droite") return "-".repeat(taille - 1) + ":";
  if (alignement === "gauche") return ":" + "-".repeat(taille - 1);
  return "-".repeat(taille);
}

/** Écrit le tableau en Markdown, colonnes alignées. */
export function formater(tableau: Tableau): string {
  const n = tableau.entetes.length;
  const rangs = [tableau.entetes, ...tableau.lignes].map((r) => ajuster(r, n).map(echapper));
  const tailles = Array.from({ length: n }, (_, c) => Math.max(3, ...rangs.map((r) => largeur(r[c]))));
  const ecrire = (cellules: string[]) => "| " + cellules.join(" | ") + " |";
  return [
    ecrire(rangs[0].map((cellule, c) => remplir(cellule, tailles[c], tableau.alignements[c] ?? null))),
    ecrire(tailles.map((taille, c) => separateur(taille, tableau.alignements[c] ?? null))),
    ...rangs.slice(1).map((r) => ecrire(r.map((cellule, c) => remplir(cellule, tailles[c], tableau.alignements[c] ?? null)))),
  ].join("\n");
}

export function creer(lignes: number, colonnes: number): Tableau {
  const n = Math.max(1, colonnes);
  return {
    entetes: Array<string>(n).fill(""),
    alignements: Array<Alignement>(n).fill(null),
    lignes: Array.from({ length: Math.max(0, lignes) }, () => Array<string>(n).fill("")),
  };
}

function deplacerElement<T>(liste: T[], de: number, vers: number): T[] {
  if (de < 0 || de >= liste.length || vers < 0 || vers >= liste.length) return liste;
  const copie = [...liste];
  copie.splice(vers, 0, ...copie.splice(de, 1));
  return copie;
}

/** Insère une ligne vide à la position `index` du corps (0 = juste sous l'en-tête). */
export function insererLigne(t: Tableau, index: number): Tableau {
  const lignes = [...t.lignes];
  lignes.splice(Math.max(0, Math.min(index, lignes.length)), 0, Array<string>(t.entetes.length).fill(""));
  return { ...t, lignes };
}

export function supprimerLigne(t: Tableau, index: number): Tableau {
  return { ...t, lignes: t.lignes.filter((_, i) => i !== index) };
}

export function deplacerLigne(t: Tableau, de: number, vers: number): Tableau {
  return { ...t, lignes: deplacerElement(t.lignes, de, vers) };
}

export function insererColonne(t: Tableau, index: number): Tableau {
  const i = Math.max(0, Math.min(index, t.entetes.length));
  const inserer = <T>(liste: T[], valeur: T) => [...liste.slice(0, i), valeur, ...liste.slice(i)];
  return {
    entetes: inserer(t.entetes, ""),
    alignements: inserer(t.alignements, null),
    lignes: t.lignes.map((l) => inserer(l, "")),
  };
}

/** Supprime une colonne. La dernière colonne restante ne peut pas être supprimée. */
export function supprimerColonne(t: Tableau, index: number): Tableau {
  if (t.entetes.length <= 1 || index < 0 || index >= t.entetes.length) return t;
  const retirer = <T>(liste: T[]) => liste.filter((_, i) => i !== index);
  return { entetes: retirer(t.entetes), alignements: retirer(t.alignements), lignes: t.lignes.map(retirer) };
}

export function deplacerColonne(t: Tableau, de: number, vers: number): Tableau {
  return {
    entetes: deplacerElement(t.entetes, de, vers),
    alignements: deplacerElement(t.alignements, de, vers),
    lignes: t.lignes.map((l) => deplacerElement(l, de, vers)),
  };
}

export function aligner(t: Tableau, colonne: number, alignement: Alignement): Tableau {
  return { ...t, alignements: t.alignements.map((a, i) => (i === colonne ? alignement : a)) };
}

/** Valeur numérique d'une cellule (« 1 234,5 », « -3.2 », « 12 % ») ou `null`. */
function nombre(cellule: string): number | null {
  const texte = cellule.replace(/[\s\u00a0\u202f]/g, "").replace(/%$/, "");
  if (!/^[-+]?\d+([.,]\d+)?$/.test(texte)) return null;
  return Number.parseFloat(texte.replace(",", "."));
}

const comparateur = new Intl.Collator("fr", { numeric: true, sensitivity: "base" });

/**
 * Trie le corps selon une colonne. Tri numérique si toutes les cellules remplies sont des nombres,
 * alphabétique sinon. Les cellules vides restent en bas ; le tri est stable.
 */
export function trier(t: Tableau, colonne: number, sens: 1 | -1): Tableau {
  const remplies = t.lignes.map((l) => l[colonne] ?? "").filter((c) => c.trim() !== "");
  const numerique = remplies.length > 0 && remplies.every((c) => nombre(c) !== null);
  const lignes = t.lignes
    .map((ligne, rang) => ({ ligne, rang }))
    .sort((a, b) => {
      const x = (a.ligne[colonne] ?? "").trim();
      const y = (b.ligne[colonne] ?? "").trim();
      if (x === "" || y === "") return x === y ? a.rang - b.rang : x === "" ? 1 : -1;
      const ordre = numerique ? nombre(x)! - nombre(y)! : comparateur.compare(x, y);
      return ordre !== 0 ? ordre * sens : a.rang - b.rang;
    })
    .map((e) => e.ligne);
  return { ...t, lignes };
}
