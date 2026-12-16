// Liens internes `[[note]]` et tags `#tag` : repérage dans une ligne et résolution des cibles.
// Les règles sont les mêmes que côté Rust (`liens.rs`), qui calcule les rétroliens.

/** Forme de comparaison d'un titre ou d'un chemin : sans casse ni accents. */
export function cle(texte: string): string {
  return texte
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .trim();
}

const sansMd = (chemin: string) => (/\.md$/i.test(chemin) ? chemin.slice(0, -3) : chemin);
const dossierDe = (chemin: string) => (chemin.includes("/") ? chemin.slice(0, chemin.lastIndexOf("/")) : "");
export const titreDe = (chemin: string) => sansMd(chemin.slice(chemin.lastIndexOf("/") + 1));

export interface LienTrouve {
  /** Positions dans la ligne de `[[` et de la fin de `]]`. */
  debut: number;
  fin: number;
  /** Note visée, sans libellé ni ancre. */
  cible: string;
  /** Positions du texte à afficher : le libellé s'il y en a un, sinon la cible. */
  debutTexte: number;
  finTexte: number;
}

export function liensDeLigne(ligne: string): LienTrouve[] {
  const liens: LienTrouve[] = [];
  for (const trouve of ligne.matchAll(/\[\[([^\[\]|\n]+)(\|[^\[\]\n]*)?\]\]/g)) {
    const cible = trouve[1].split("#")[0].trim();
    if (cible === "") continue;
    const debut = trouve.index;
    const fin = debut + trouve[0].length;
    const libelle = trouve[2] !== undefined && trouve[2].length > 1;
    liens.push({ debut, fin, cible, debutTexte: libelle ? debut + 2 + trouve[1].length + 1 : debut + 2, finTexte: fin - 2 });
  }
  return liens;
}

export interface TagTrouve {
  /** Positions dans la ligne, dièse compris. */
  debut: number;
  fin: number;
  /** En minuscules, sans dièse. */
  tag: string;
}

export function tagsDeLigne(ligne: string): TagTrouve[] {
  const tags: TagTrouve[] = [];
  for (const trouve of ligne.matchAll(/(^|[\s(])#(\p{L}[\p{L}\d_/-]*)/gu)) {
    const nom = trouve[2].replace(/[/-]+$/, "");
    const debut = trouve.index + trouve[1].length;
    tags.push({ debut, fin: debut + 1 + nom.length, tag: nom.toLowerCase() });
  }
  return tags;
}

/**
 * Lien vers un autre espace : `[[espace:note]]`, l'espace étant désigné par son nom ou son
 * identifiant. `null` si la cible ne nomme aucun espace connu.
 */
export function separerEspace(
  cible: string,
  espaces: readonly { id: string; nom: string }[],
): { espace: string; cible: string } | null {
  const coupe = cible.indexOf(":");
  if (coupe <= 0) return null;
  const nom = cle(cible.slice(0, coupe));
  const reste = cible.slice(coupe + 1).trim();
  if (nom === "" || nom.includes("/") || reste === "") return null;
  const trouve = espaces.find((e) => cle(e.id) === nom) ?? espaces.find((e) => cle(e.nom) === nom);
  return trouve ? { espace: trouve.id, cible: reste } : null;
}

/** Les notes d'un espace, préparées pour résoudre vite les liens. */
export class Annuaire {
  readonly chemins: string[];
  private readonly parTitre = new Map<string, string[]>();
  private readonly cles: string[];

  constructor(chemins: string[]) {
    this.chemins = chemins;
    this.cles = chemins.map((c) => cle(sansMd(c)));
    for (const chemin of chemins) {
      const titre = cle(titreDe(chemin));
      const memes = this.parTitre.get(titre);
      if (memes) memes.push(chemin);
      else this.parTitre.set(titre, [chemin]);
    }
  }

  /** Vrai si plusieurs notes portent ce titre : le lien doit alors donner le chemin. */
  ambigu(chemin: string): boolean {
    return (this.parTitre.get(cle(titreDe(chemin)))?.length ?? 0) > 1;
  }

  /**
   * Note visée par `[[cible]]` écrit dans la note `depuis`. Un titre seul désigne la note de ce
   * titre ; s'il y en a plusieurs, celle du même dossier, puis la plus proche de la racine.
   * Avec un `/`, la cible est un chemin complet, sinon une fin de chemin.
   */
  resoudre(cible: string, depuis: string): string | null {
    const voulue = cle(sansMd(cible.trim().replace(/^\/+/, "")));
    if (voulue === "") return null;
    const candidats = voulue.includes("/")
      ? this.chemins.filter((_, i) => this.cles[i] === voulue || this.cles[i].endsWith("/" + voulue))
      : (this.parTitre.get(voulue) ?? []);
    if (candidats.length === 0) return null;
    const exact = voulue.includes("/") ? this.cles.indexOf(voulue) : -1;
    if (exact >= 0) return this.chemins[exact];
    const dossier = dossierDe(depuis);
    const rang = (c: string): [number, number, string] => [dossierDe(c) === dossier ? 0 : 1, c.split("/").length, c];
    return candidats.reduce((meilleur, c) => {
      const [a, b] = [rang(c), rang(meilleur)];
      const avant = a[0] !== b[0] ? a[0] < b[0] : a[1] !== b[1] ? a[1] < b[1] : a[2] < b[2];
      return avant ? c : meilleur;
    });
  }

  /** Texte à écrire entre crochets pour désigner une note sans ambiguïté. */
  ecrire(chemin: string): string {
    return this.ambigu(chemin) ? sansMd(chemin) : titreDe(chemin);
  }
}
