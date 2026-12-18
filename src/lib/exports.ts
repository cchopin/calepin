// Export de la note ouverte en page HTML autonome, en PDF ou en Markdown.

import * as api from "./api";
import { dossierParent, nomDeBase, titre } from "./chemins";
import { cheminImage } from "./editeur/liens";
import { rendre } from "./editeur/mermaid";
import { enregistrer, informer, ongletActif, pont, signaler } from "./etat.svelte";
import { markdownAutonome } from "./export";
import { corpsHtml, enBase64, pageHtml, STYLES, titreDocument, typeImage, type Ressources } from "./export";
import { tr } from "./langue";

let enCours = false;

function ressources(espace: string, chemin: string): Ressources {
  const dossier = dossierParent(chemin);
  return {
    async image(src) {
      const local = cheminImage(src, dossier);
      const type = local && typeImage(local);
      if (!local || !type) return null;
      return `data:${type};base64,${enBase64(new Uint8Array(await api.lireImage(espace, local)))}`;
    },
    // Thème clair imposé : le document est fait pour être lu sur fond blanc ou imprimé.
    diagramme: (code) => rendre(code, true),
  };
}

/** Imprime le corps de la note dans un PDF, par une zone que seule l'impression montre. */
async function enPdf(nom: string, corps: string): Promise<string | null> {
  const zone = document.createElement("div");
  zone.id = "impression";
  zone.className = "carnet-export";
  const styles = document.createElement("style");
  styles.textContent = STYLES;
  // Le corps vient de `corpsHtml`, qui ne laisse passer du HTML écrit dans la note que les blocs repliables, réécrits.
  zone.innerHTML = corps;
  // Sur le papier, rien ne se déplie : les blocs repliables sont imprimés ouverts.
  for (const bloc of zone.querySelectorAll("details")) bloc.open = true;
  zone.prepend(styles);
  document.body.append(zone);
  try {
    await Promise.all([...zone.querySelectorAll("img")].map((image) => image.decode().catch(() => {})));
    await new Promise((suite) => requestAnimationFrame(() => requestAnimationFrame(suite)));
    return await api.exporterPdf(`${nom}.pdf`);
  } finally {
    zone.remove();
  }
}

export async function exporterNote(format: "html" | "pdf" | "md") {
  const onglet = ongletActif();
  if (!onglet || enCours) return;
  enCours = true;
  try {
    await enregistrer(onglet.id);
    const texte = pont.texte(onglet.id) ?? onglet.contenu;
    const nom = titre(nomDeBase(onglet.chemin));
    const sources = ressources(onglet.espace, onglet.chemin);
    let chemin: string | null;
    if (format === "md") {
      chemin = await api.exporterFichier(`${nom}.md`, new TextEncoder().encode(await markdownAutonome(texte, sources)));
    } else {
      const corps = await corpsHtml(texte, sources);
      chemin =
        format === "pdf"
          ? await enPdf(nom, corps)
          : await api.exporterFichier(`${nom}.html`, new TextEncoder().encode(pageHtml(titreDocument(texte, nom), corps)));
    }
    if (chemin) informer(tr("Note exportée : {0}", chemin));
  } catch (e) {
    signaler(e);
  } finally {
    enCours = false;
  }
}
