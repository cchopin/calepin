// Interprétation des cibles de liens et d'images Markdown.

export type Cible =
  | { genre: "externe"; url: string }
  | { genre: "note"; chemin: string }
  | { genre: "fichier"; chemin: string }
  | { genre: "inconnue" };

const SCHEMA = /^[a-z][a-z0-9+.-]*:/i;
const SCHEMAS_OUVRABLES = /^(https?|mailto):/i;

function decoder(texte: string): string {
  try {
    return decodeURIComponent(texte);
  } catch {
    return texte;
  }
}

/**
 * Chemin relatif à la racine de l'espace d'une cible écrite depuis une note rangée dans `dossier`.
 * `null` si la cible sort de l'espace.
 */
export function resoudreRelatif(dossier: string, cible: string): string | null {
  const parties = cible.startsWith("/") ? [] : dossier.split("/").filter(Boolean);
  for (const partie of cible.split("/")) {
    if (partie === "" || partie === ".") continue;
    if (partie === "..") {
      if (parties.length === 0) return null;
      parties.pop();
    } else {
      parties.push(partie);
    }
  }
  return parties.join("/");
}

/** Range une cible de lien : adresse à ouvrir dehors, note ou pièce jointe de l'espace, ou rien d'exploitable. */
export function classerLien(url: string, dossier: string): Cible {
  const cible = url.trim();
  if (SCHEMA.test(cible)) {
    return SCHEMAS_OUVRABLES.test(cible) ? { genre: "externe", url: cible } : { genre: "inconnue" };
  }
  const sansAncre = decoder(cible.split("#")[0]);
  const chemin = sansAncre === "" ? null : resoudreRelatif(dossier, sansAncre);
  if (!chemin) return { genre: "inconnue" };
  return { genre: /\.md$/i.test(sansAncre) ? "note" : "fichier", chemin };
}

/** Chemin dans l'espace d'une image locale, ou `null` pour une image distante ou hors de l'espace. */
export function cheminImage(src: string, dossier: string): string | null {
  const cible = src.trim();
  if (cible === "" || SCHEMA.test(cible) || cible.startsWith("//")) return null;
  return resoudreRelatif(dossier, decoder(cible.split(/[?#]/)[0]));
}

/** Écrit un chemin comme cible de lien Markdown (espaces et parenthèses encodés). */
export function encoderCible(chemin: string): string {
  return chemin.replace(/[ ()<>]/g, (c) => "%" + c.charCodeAt(0).toString(16).toUpperCase());
}

/**
 * Adresse à lier si le texte collé n'est que cela (`https://...`, `mailto:...`), prête à écrire
 * comme cible de lien. `null` sinon.
 */
export function adresseCollee(texte: string): string | null {
  const adresse = texte.trim();
  if (!/^(https?:\/\/|mailto:)[^\s<>]+$/i.test(adresse)) return null;
  return adresse.replace(/[()]/g, (c) => (c === "(" ? "%28" : "%29"));
}

/**
 * Lien Markdown obtenu en collant `colle` sur la sélection `texte`. `null` si le collage doit
 * rester ordinaire : pas une adresse, sélection sur plusieurs lignes ou déjà une adresse.
 */
export function lienColle(texte: string, colle: string): string | null {
  const adresse = adresseCollee(colle);
  if (!adresse || texte.trim() === "" || texte.includes("\n") || adresseCollee(texte)) return null;
  // Un crochet déjà échappé reste tel quel ; une barre oblique inverse en fin de texte est doublée,
  // sinon elle échapperait le crochet fermant du lien.
  const libelle = texte.replace(/\\[^]|\\$|[\[\]]/g, (trouve) => (trouve.length === 2 ? trouve : "\\" + trouve));
  return `[${libelle}](${adresse})`;
}
