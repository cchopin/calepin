//! Ordre choisi à la main dans l'arborescence. Pour chaque dossier rangé, la liste des noms de
//! ses éléments est dans `.carnet/reglages.json` : l'ordre suit l'espace d'un Mac à l'autre.
//! Un élément absent de la liste vient après, dans l'ordre habituel.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Map, Value};

use crate::erreur::{Erreur, Resultat};
use crate::fichiers::Noeud;

const REGLAGES: &str = ".carnet/reglages.json";
const CLE: &str = "ordre";

/// Dossier (chemin dans l'espace, vide pour la racine) vers les noms de ses éléments.
type Ordres = BTreeMap<String, Vec<String>>;

fn inscrits(reglages: &Map<String, Value>) -> Ordres {
    reglages.get(CLE).cloned().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default()
}

fn ecrire(racine: &Path, mut reglages: Map<String, Value>, mut ordres: Ordres) -> Resultat<()> {
    ordres.retain(|_, noms| !noms.is_empty());
    if ordres.is_empty() {
        reglages.remove(CLE);
    } else {
        reglages.insert(CLE.to_string(), serde_json::to_value(ordres)?);
    }
    crate::fichiers::creer_dossiers(racine, ".carnet")?;
    crate::fichiers::ecrire(racine, REGLAGES, &(serde_json::to_string_pretty(&Value::Object(reglages))? + "\n"))
}

fn parent_et_nom(chemin: &str) -> (&str, &str) {
    chemin.rsplit_once('/').unwrap_or(("", chemin))
}

fn ranger(ordres: &Ordres, dossier: &str, noeuds: &mut [Noeud]) {
    if let Some(noms) = ordres.get(dossier) {
        // Tri stable : les éléments hors liste gardent entre eux l'ordre habituel.
        noeuds.sort_by_key(|n| noms.iter().position(|nom| *nom == n.nom).unwrap_or(usize::MAX));
    }
    for noeud in noeuds.iter_mut().filter(|n| n.dossier) {
        let chemin = noeud.chemin.clone();
        ranger(ordres, &chemin, &mut noeud.enfants);
    }
}

/// Remet l'arborescence dans l'ordre choisi. Des réglages illisibles laissent l'ordre habituel.
pub fn appliquer(racine: &Path, noeuds: &mut [Noeud]) {
    let ordres = inscrits(&crate::favoris::reglages(racine).unwrap_or_default());
    if !ordres.is_empty() {
        ranger(&ordres, "", noeuds);
    }
}

fn enfants<'a>(noeuds: &'a [Noeud], dossier: &str) -> Option<&'a [Noeud]> {
    if dossier.is_empty() {
        return Some(noeuds);
    }
    let prefixe = format!("{dossier}/");
    noeuds.iter().filter(|n| n.dossier).find_map(|n| {
        if n.chemin == dossier {
            Some(n.enfants.as_slice())
        } else if dossier.starts_with(&format!("{}/", n.chemin)) || prefixe.starts_with(&format!("{}/", n.chemin)) {
            enfants(&n.enfants, dossier)
        } else {
            None
        }
    })
}

/// Place `chemin` juste avant ou juste après `cible`, son voisin dans le même dossier.
pub fn placer(racine: &Path, chemin: &str, cible: &str, apres: bool) -> Resultat<()> {
    let (dossier, nom) = parent_et_nom(chemin);
    let (dossier_cible, nom_cible) = parent_et_nom(cible);
    if dossier != dossier_cible || nom == nom_cible {
        return Err(Erreur::message("ces deux éléments ne se rangent pas l'un à côté de l'autre"));
    }
    let reglages = crate::favoris::reglages(racine)?;
    let mut ordres = inscrits(&reglages);
    let mut arbre = crate::fichiers::lister(racine)?;
    ranger(&ordres, "", &mut arbre);
    let voisins = enfants(&arbre, dossier).ok_or_else(|| Erreur::message("dossier introuvable"))?;
    let mut noms: Vec<String> = voisins.iter().map(|n| n.nom.clone()).filter(|n| n != nom).collect();
    let place = noms.iter().position(|n| n == nom_cible).ok_or_else(|| Erreur::message("élément introuvable"))?;
    if voisins.len() == noms.len() {
        return Err(Erreur::message("élément introuvable"));
    }
    noms.insert(place + usize::from(apres), nom.to_string());
    ordres.insert(dossier.to_string(), noms);
    ecrire(racine, reglages, ordres)
}

/// Inscrit un élément tout juste créé dans la liste de son dossier, devant le premier nom qui le
/// suit dans l'ordre habituel. Sans liste pour ce dossier, rien à faire : l'ordre habituel vaut déjà.
pub fn inserer_a_sa_place(racine: &Path, chemin: &str) -> Resultat<()> {
    let (dossier, nom) = parent_et_nom(chemin);
    let reglages = crate::favoris::reglages(racine)?;
    let mut ordres = inscrits(&reglages);
    let Some(noms) = ordres.get_mut(dossier) else { return Ok(()) };
    if noms.iter().any(|n| n == nom) {
        return Ok(());
    }
    let cle = nom.to_lowercase();
    let place = noms.iter().position(|n| n.to_lowercase() > cle).unwrap_or(noms.len());
    noms.insert(place, nom.to_string());
    ecrire(racine, reglages, ordres)
}

/// Rend au dossier son ordre habituel. Ses sous-dossiers gardent le leur.
pub fn oublier(racine: &Path, dossier: &str) -> Resultat<()> {
    let reglages = crate::favoris::reglages(racine)?;
    let mut ordres = inscrits(&reglages);
    if ordres.remove(dossier).is_none() {
        return Ok(());
    }
    ecrire(racine, reglages, ordres)
}

/// Suit une note ou un dossier renommé ou déplacé (`ancien` vers `nouveau`). Renommé, l'élément
/// garde sa place ; déplacé, il quitte la liste de son ancien dossier.
pub fn suivre(racine: &Path, ancien: &str, nouveau: &str) -> Resultat<()> {
    let reglages = crate::favoris::reglages(racine)?;
    let avant = inscrits(&reglages);
    let prefixe = format!("{ancien}/");
    let mut apres: Ordres = avant
        .iter()
        .map(|(dossier, noms)| {
            let cle = match dossier.strip_prefix(&prefixe) {
                _ if dossier == ancien => nouveau.to_string(),
                Some(reste) => format!("{nouveau}/{reste}"),
                None => dossier.clone(),
            };
            (cle, noms.clone())
        })
        .collect();
    let (dossier, nom) = parent_et_nom(ancien);
    let (dossier_apres, nom_apres) = parent_et_nom(nouveau);
    if let Some(noms) = apres.get_mut(dossier) {
        if dossier == dossier_apres {
            for n in noms.iter_mut().filter(|n| *n == nom) {
                *n = nom_apres.to_string();
            }
        } else {
            noms.retain(|n| n != nom);
        }
    }
    if apres == avant {
        return Ok(());
    }
    ecrire(racine, reglages, apres)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn espace() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("Projets/Lot")).unwrap();
        for note in ["a.md", "b.md", "c.md", "Projets/x.md", "Projets/y.md", "Projets/Lot/z.md"] {
            fs::write(d.path().join(note), "x").unwrap();
        }
        d
    }

    fn noms(racine: &Path, dossier: &str) -> Vec<String> {
        let mut arbre = crate::fichiers::lister(racine).unwrap();
        appliquer(racine, &mut arbre);
        enfants(&arbre, dossier).unwrap().iter().map(|n| n.nom.clone()).collect()
    }

    #[test]
    fn place_avant_et_apres_sans_toucher_aux_autres_reglages() {
        let d = espace();
        fs::create_dir_all(d.path().join(".carnet")).unwrap();
        fs::write(d.path().join(REGLAGES), r#"{"favoris": ["a.md"]}"#).unwrap();
        assert_eq!(noms(d.path(), ""), ["Projets", "a.md", "b.md", "c.md"]);
        placer(d.path(), "c.md", "a.md", false).unwrap();
        assert_eq!(noms(d.path(), ""), ["Projets", "c.md", "a.md", "b.md"]);
        // Un dossier se range comme une note, y compris après elle.
        placer(d.path(), "Projets", "b.md", true).unwrap();
        assert_eq!(noms(d.path(), ""), ["c.md", "a.md", "b.md", "Projets"]);
        placer(d.path(), "Projets/y.md", "Projets/Lot", false).unwrap();
        assert_eq!(noms(d.path(), "Projets"), ["y.md", "Lot", "x.md"]);
        assert_eq!(crate::favoris::lister(d.path()), ["a.md"]);
        assert!(placer(d.path(), "a.md", "Projets/x.md", true).is_err());
        assert!(placer(d.path(), "a.md", "a.md", true).is_err());
        assert!(placer(d.path(), "absent.md", "a.md", true).is_err());
    }

    #[test]
    fn un_nouvel_element_vient_apres_les_elements_ranges() {
        let d = espace();
        placer(d.path(), "c.md", "a.md", false).unwrap();
        fs::write(d.path().join("0.md"), "x").unwrap();
        assert_eq!(noms(d.path(), ""), ["Projets", "c.md", "a.md", "b.md", "0.md"]);
    }

    #[test]
    fn suit_les_renommages_et_les_deplacements() {
        let d = espace();
        placer(d.path(), "c.md", "a.md", false).unwrap();
        placer(d.path(), "Projets/y.md", "Projets/x.md", false).unwrap();
        fs::rename(d.path().join("c.md"), d.path().join("zoo.md")).unwrap();
        suivre(d.path(), "c.md", "zoo.md").unwrap();
        assert_eq!(noms(d.path(), ""), ["Projets", "zoo.md", "a.md", "b.md"]);
        fs::rename(d.path().join("Projets"), d.path().join("Chantiers")).unwrap();
        suivre(d.path(), "Projets", "Chantiers").unwrap();
        assert_eq!(noms(d.path(), ""), ["Chantiers", "zoo.md", "a.md", "b.md"]);
        assert_eq!(noms(d.path(), "Chantiers"), ["Lot", "y.md", "x.md"]);
        // Déplacée, la note quitte la liste de son ancien dossier.
        fs::rename(d.path().join("Chantiers/y.md"), d.path().join("y.md")).unwrap();
        suivre(d.path(), "Chantiers/y.md", "y.md").unwrap();
        fs::write(d.path().join("Chantiers/y.md"), "x").unwrap();
        assert_eq!(noms(d.path(), "Chantiers"), ["Lot", "x.md", "y.md"]);
    }

    #[test]
    fn oublier_rend_l_ordre_habituel() {
        let d = espace();
        placer(d.path(), "c.md", "a.md", false).unwrap();
        placer(d.path(), "Projets/y.md", "Projets/x.md", false).unwrap();
        oublier(d.path(), "").unwrap();
        assert_eq!(noms(d.path(), ""), ["Projets", "a.md", "b.md", "c.md"]);
        assert_eq!(noms(d.path(), "Projets"), ["Lot", "y.md", "x.md"]);
        oublier(d.path(), "Projets").unwrap();
        let brut: Value = serde_json::from_str(&fs::read_to_string(d.path().join(REGLAGES)).unwrap()).unwrap();
        assert!(brut.get(CLE).is_none());
    }
}
