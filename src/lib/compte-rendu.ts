import { sansFermeture } from "./titres";
import { dateLisible } from "./actions";
import { tr } from "./langue";

/** Brouillon de compte rendu de réunion, tiré des sections « Décisions » et « Actions » d'une note. */
export interface CompteRendu {
  objet: string;
  corps: string;
}

const sansAccent = (texte: string) => texte.normalize("NFD").replace(/[̀-ͯ]/g, "").toLowerCase();

/** Sépare l'en-tête YAML du reste de la note. */
function decouper(texte: string): { entete: string; corps: string } {
  const m = /^---\r?\n([\s\S]*?)\r?\n(?:---|\.\.\.)[ \t]*(?:\r?\n|$)/.exec(texte);
  return m ? { entete: m[1], corps: texte.slice(m[0].length) } : { entete: "", corps: texte };
}

/** Lignes d'une section de niveau 2 ou plus, jusqu'au titre suivant de niveau égal ou supérieur. */
function section(lignes: string[], nom: RegExp): string[] {
  let niveau = 0;
  const contenu: string[] = [];
  for (const ligne of lignes) {
    const titre = /^(#{1,6})\s+(.*)$/.exec(ligne);
    if (niveau === 0) {
      if (titre && nom.test(sansAccent(sansFermeture(titre[2], true)))) niveau = titre[1].length;
    } else if (titre && titre[1].length <= niveau) {
      break;
    } else {
      contenu.push(ligne);
    }
  }
  return contenu;
}

const PUCE = /^\s*(?:[-*+]|\d+[.)])\s+/;
const CASE = /^\[( |x|X)\]\s*/;
const ECHEANCE = /\((\d{4}-\d{2}-\d{2})\)\s*$/;

function decisions(lignes: string[]): string[] {
  return lignes
    .map((l) => l.replace(PUCE, "").replace(CASE, "").trim())
    .filter((l) => l !== "" && !l.startsWith("#"))
    .map((l) => `- ${l}`);
}

function actions(lignes: string[]): string[] {
  const sortie: string[] = [];
  for (const ligne of lignes) {
    if (!PUCE.test(ligne)) continue;
    const reste = ligne.replace(PUCE, "");
    const coche = CASE.exec(reste);
    if (!coche) continue;
    let texte = reste.slice(coche[0].length).trim();
    const echeance = ECHEANCE.exec(texte);
    if (echeance) texte = texte.slice(0, echeance.index).trim();
    if (texte === "") continue;
    const precisions = [echeance ? tr("échéance : {0}", dateLisible(echeance[1])) : "", coche[1] === " " ? "" : tr("fait")].filter(Boolean);
    sortie.push(`- ${texte}${precisions.length > 0 ? ` (${precisions.join(", ")})` : ""}`);
  }
  return sortie;
}

/** Brouillon de mail pour la note `texte`, rangée dans le fichier `nomFichier`. */
export function compteRendu(texte: string, nomFichier: string): CompteRendu {
  const { entete, corps } = decouper(texte);
  const lignes = corps.split(/\r?\n/);
  const nom = nomFichier.replace(/\.md$/i, "");
  const dateDuNom = /^(\d{4}-\d{2}-\d{2}) - /.exec(nom);
  const date = /^date:\s*["']?(\d{4}-\d{2}-\d{2})/m.exec(entete)?.[1] ?? dateDuNom?.[1] ?? null;
  const titre =
    lignes.map((l) => sansFermeture(/^#\s+(.*)$/.exec(l)?.[1] ?? "", true)).find((t) => t) ?? (dateDuNom ? nom.slice(dateDuNom[0].length) : nom);

  const lesDecisions = decisions(section(lignes, /^decisions?$/));
  const lesActions = actions(section(lignes, /^actions?$/));
  return {
    objet: date ? tr("Compte rendu : {0} ({1})", titre, dateLisible(date)) : tr("Compte rendu : {0}", titre),
    corps: [
      tr("Bonjour,"),
      "",
      date
        ? tr("Voici le compte rendu de la réunion « {0} » du {1}.", titre, dateLisible(date))
        : tr("Voici le compte rendu de la réunion « {0} ».", titre),
      "",
      lesDecisions.length > 0 ? tr("Décisions :") : tr("Décisions : aucune."),
      ...lesDecisions,
      "",
      lesActions.length > 0 ? tr("Actions :") : tr("Actions : aucune."),
      ...lesActions,
      "",
      tr("Bonne journée"),
      "",
    ].join("\n"),
  };
}

/** Adresse `mailto:` qui ouvre un brouillon dans la messagerie par défaut. */
export function lienMailto({ objet, corps }: CompteRendu): string {
  const coder = (t: string) => encodeURIComponent(t.replace(/\r?\n/g, "\r\n"));
  return `mailto:?subject=${coder(objet)}&body=${coder(corps)}`;
}
