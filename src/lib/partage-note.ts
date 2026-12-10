import * as api from "./api";
import { dossierParent } from "./chemins";
import { cheminImage } from "./editeur/liens";
import { markdownPartage, type NotePartagee } from "./export";

/** Ce que le lien de partage doit montrer pour cette note : son texte, et les images de l'espace à joindre. */
export function preparerPartage(espace: string, chemin: string, brut: string): Promise<NotePartagee> {
  const dossier = dossierParent(chemin);
  return markdownPartage(brut, async (src) => {
    const local = cheminImage(src, dossier);
    return local && (await api.imagePartageable(espace, local)) ? local : null;
  });
}
