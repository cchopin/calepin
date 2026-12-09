// Coller intelligent : un contenu tabulaire du presse-papiers (Excel, Outlook, Teams,
// page web) devient un tableau Markdown. La première ligne sert d'en-tête.

import type { Tableau } from "./modele";

const nettoyer = (texte: string) => texte.replace(/[\s\u00a0]+/g, " ").trim();

function construire(rangs: string[][]): Tableau | null {
  const utiles = rangs.filter((r) => r.some((c) => c !== ""));
  const n = Math.max(0, ...utiles.map((r) => r.length));
  if (utiles.length === 0 || utiles.length * n < 2) return null;
  const [entetes, ...lignes] = utiles.map((r) => Array.from({ length: n }, (_, i) => r[i] ?? ""));
  return { entetes, alignements: Array(n).fill(null), lignes };
}

/** Lit du texte tabulé (TSV), avec les guillemets d'Excel pour les cellules multilignes. */
function lireTSV(texte: string): string[][] {
  const rangs: string[][] = [];
  let rang: string[] = [];
  let cellule = "";
  let i = 0;
  const finCellule = () => {
    rang.push(nettoyer(cellule));
    cellule = "";
  };
  while (i < texte.length) {
    const c = texte[i];
    if (c === '"' && cellule === "") {
      // Cellule entre guillemets : les guillemets doublés valent un guillemet.
      const debut = i;
      let j = i + 1;
      let contenu = "";
      let fermee = false;
      while (j < texte.length) {
        if (texte[j] === '"') {
          if (texte[j + 1] === '"') {
            contenu += '"';
            j += 2;
            continue;
          }
          fermee = true;
          break;
        }
        contenu += texte[j++];
      }
      const suivant = texte[j + 1];
      if (fermee && (suivant === undefined || suivant === "\t" || suivant === "\n" || suivant === "\r")) {
        cellule = contenu;
        i = j + 1;
      } else {
        cellule += texte[debut];
        i = debut + 1;
      }
    } else if (c === "\t") {
      finCellule();
      i++;
    } else if (c === "\n" || c === "\r") {
      finCellule();
      rangs.push(rang);
      rang = [];
      i += c === "\r" && texte[i + 1] === "\n" ? 2 : 1;
    } else {
      cellule += c;
      i++;
    }
  }
  if (cellule !== "" || rang.length > 0) {
    finCellule();
    rangs.push(rang);
  }
  return rangs;
}

/**
 * Tableau à partir de texte tabulé. `null` si le texte ne ressemble pas à un tableau :
 * il faut le même nombre de tabulations sur chaque ligne, et une première colonne qui
 * ne soit pas entièrement vide (sinon c'est du texte indenté par des tabulations).
 */
export function depuisTSV(texte: string): Tableau | null {
  if (!texte.includes("\t")) return null;
  const rangs = lireTSV(texte).filter((r) => r.length > 1 || r[0] !== "");
  if (rangs.length === 0) return null;
  const n = rangs[0].length;
  if (n < 2 || rangs.some((r) => r.length !== n)) return null;
  if (rangs.every((r) => r[0] === "")) return null;
  return construire(rangs);
}

/**
 * Tableau à partir d'un fragment HTML. `null` s'il ne contient pas de tableau, ou s'il
 * contient aussi du texte hors du tableau (un tableau de mise en page, un extrait de page).
 */
export function depuisHTML(html: string): Tableau | null {
  if (!/<table[\s>]/i.test(html)) return null;
  const document = new DOMParser().parseFromString(html, "text/html");
  document.querySelectorAll("style, script, title, meta, link").forEach((e) => e.remove());
  const table = document.querySelector("table");
  if (!table) return null;

  const rangs: string[][] = [];
  for (const tr of table.rows) {
    const rang: string[] = [];
    for (const cellule of tr.cells) {
      cellule.querySelectorAll("br").forEach((br) => br.replaceWith(" "));
      rang.push(nettoyer(cellule.textContent ?? ""));
      for (let k = 1; k < cellule.colSpan; k++) rang.push("");
    }
    rangs.push(rang);
  }

  table.remove();
  if (nettoyer(document.body.textContent ?? "") !== "") return null;
  return construire(rangs);
}

/** Tableau contenu dans le presse-papiers, en préférant le HTML au texte tabulé. */
export function tableauColle(donnees: DataTransfer | null): Tableau | null {
  if (!donnees) return null;
  return depuisHTML(donnees.getData("text/html")) ?? depuisTSV(donnees.getData("text/plain"));
}
