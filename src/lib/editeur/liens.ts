// Interprétation des cibles de liens et d'images Markdown.

export type Cible =
  | { genre: "externe"; url: string }
  | { genre: "note"; chemin: string }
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

/** Range une cible de lien : adresse à ouvrir dehors, note de l'espace, ou rien d'exploitable. */
export function classerLien(url: string, dossier: string): Cible {
  const cible = url.trim();
  if (SCHEMA.test(cible)) {
    return SCHEMAS_OUVRABLES.test(cible) ? { genre: "externe", url: cible } : { genre: "inconnue" };
  }
  const sansAncre = decoder(cible.split("#")[0]);
  if (!/\.md$/i.test(sansAncre)) return { genre: "inconnue" };
  const chemin = resoudreRelatif(dossier, sansAncre);
  return chemin ? { genre: "note", chemin } : { genre: "inconnue" };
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
