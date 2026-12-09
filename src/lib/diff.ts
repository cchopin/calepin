/** Comparaison ligne à ligne de deux textes, pour les afficher côte à côte. */

export interface LigneDiff {
  texte: string;
  /** Vrai si la ligne n'a pas d'équivalent dans l'autre version. */
  change: boolean;
}

export interface Comparaison {
  gauche: LigneDiff[];
  droite: LigneDiff[];
}

/** Au-delà, les textes sont affichés sans mise en évidence plutôt que de figer l'interface. */
const CELLULES_MAX = 4_000_000;

function lignes(texte: string): string[] {
  if (texte === "") return [];
  return (texte.endsWith("\n") ? texte.slice(0, -1) : texte).split("\n");
}

export function comparer(a: string, b: string): Comparaison {
  const ga = lignes(a);
  const gb = lignes(b);
  const communA = new Array<boolean>(ga.length).fill(false);
  const communB = new Array<boolean>(gb.length).fill(false);

  // Début et fin identiques : inutile de les soumettre au calcul.
  let debut = 0;
  while (debut < ga.length && debut < gb.length && ga[debut] === gb[debut]) {
    communA[debut] = communB[debut] = true;
    debut++;
  }
  let finA = ga.length;
  let finB = gb.length;
  while (finA > debut && finB > debut && ga[finA - 1] === gb[finB - 1]) {
    finA--;
    finB--;
    communA[finA] = communB[finB] = true;
  }

  const n = finA - debut;
  const m = finB - debut;
  if (n > 0 && m > 0 && n * m <= CELLULES_MAX) {
    // Plus longue sous-suite commune, table remplie depuis la fin.
    const largeur = m + 1;
    const table = new Uint32Array((n + 1) * largeur);
    for (let i = n - 1; i >= 0; i--) {
      for (let j = m - 1; j >= 0; j--) {
        table[i * largeur + j] =
          ga[debut + i] === gb[debut + j]
            ? table[(i + 1) * largeur + j + 1] + 1
            : Math.max(table[(i + 1) * largeur + j], table[i * largeur + j + 1]);
      }
    }
    let i = 0;
    let j = 0;
    while (i < n && j < m) {
      if (ga[debut + i] === gb[debut + j]) {
        communA[debut + i] = communB[debut + j] = true;
        i++;
        j++;
      } else if (table[(i + 1) * largeur + j] >= table[i * largeur + j + 1]) {
        i++;
      } else {
        j++;
      }
    }
  } else if (n * m > CELLULES_MAX) {
    communA.fill(true);
    communB.fill(true);
  }

  return {
    gauche: ga.map((texte, k) => ({ texte, change: !communA[k] })),
    droite: gb.map((texte, k) => ({ texte, change: !communB[k] })),
  };
}
