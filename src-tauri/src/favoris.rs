//! Notes favorites d'un espace, épinglées en haut de la barre latérale.
//! La liste est dans `.carnet/reglages.json` : elle suit l'espace d'un Mac à l'autre.

use std::fs;
use std::path::Path;

use serde_json::{Map, Value};

use crate::erreur::Resultat;

const REGLAGES: &str = ".carnet/reglages.json";
const CLE: &str = "favoris";

fn reglages(racine: &Path) -> Map<String, Value> {
    fs::read_to_string(racine.join(REGLAGES))
        .ok()
        .and_then(|texte| serde_json::from_str::<Value>(&texte).ok())
        .and_then(|valeur| valeur.as_object().cloned())
        .unwrap_or_default()
}

fn inscrits(reglages: &Map<String, Value>) -> Vec<String> {
    reglages
        .get(CLE)
        .and_then(Value::as_array)
        .map(|liste| liste.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn ecrire(racine: &Path, mut reglages: Map<String, Value>, favoris: Vec<String>) -> Resultat<()> {
    if favoris.is_empty() {
        reglages.remove(CLE);
    } else {
        reglages.insert(CLE.to_string(), Value::from(favoris));
    }
    fs::create_dir_all(racine.join(".carnet"))?;
    crate::fichiers::ecrire(racine, REGLAGES, &(serde_json::to_string_pretty(&Value::Object(reglages))? + "\n"))
}

/// Favoris de l'espace, dans l'ordre où ils ont été ajoutés. Les notes disparues sont passées.
pub fn lister(racine: &Path) -> Vec<String> {
    inscrits(&reglages(racine))
        .into_iter()
        .filter(|chemin| crate::fichiers::resoudre(racine, chemin).is_ok_and(|fichier| fichier.is_file()))
        .collect()
}

/// Ajoute la note aux favoris, ou l'en retire si elle y est. Renvoie la nouvelle liste.
pub fn basculer(racine: &Path, chemin: &str) -> Resultat<Vec<String>> {
    crate::fichiers::resoudre(racine, chemin)?;
    let reglages = reglages(racine);
    let mut favoris = inscrits(&reglages);
    match favoris.iter().position(|f| f == chemin) {
        Some(i) => {
            favoris.remove(i);
        }
        None => favoris.push(chemin.to_string()),
    }
    ecrire(racine, reglages, favoris)?;
    Ok(lister(racine))
}

/// Suit une note ou un dossier renommé ou déplacé (`ancien` vers `nouveau`).
pub fn suivre(racine: &Path, ancien: &str, nouveau: &str) -> Resultat<()> {
    let reglages = reglages(racine);
    let avant = inscrits(&reglages);
    let prefixe = format!("{ancien}/");
    let apres: Vec<String> = avant
        .iter()
        .map(|f| match f.strip_prefix(&prefixe) {
            _ if f == ancien => nouveau.to_string(),
            Some(reste) => format!("{nouveau}/{reste}"),
            None => f.clone(),
        })
        .collect();
    if apres == avant {
        return Ok(());
    }
    ecrire(racine, reglages, apres)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn espace() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("Projets")).unwrap();
        for note in ["a.md", "b.md", "Projets/plan.md"] {
            fs::write(d.path().join(note), "x").unwrap();
        }
        d
    }

    #[test]
    fn ajoute_retire_et_garde_les_autres_reglages() {
        let d = espace();
        fs::create_dir_all(d.path().join(".carnet")).unwrap();
        fs::write(d.path().join(REGLAGES), r#"{"modeles_par_dossier": {"Projets": "incident"}}"#).unwrap();
        assert_eq!(lister(d.path()), Vec::<String>::new());
        assert_eq!(basculer(d.path(), "b.md").unwrap(), ["b.md"]);
        assert_eq!(basculer(d.path(), "Projets/plan.md").unwrap(), ["b.md", "Projets/plan.md"]);
        assert_eq!(basculer(d.path(), "b.md").unwrap(), ["Projets/plan.md"]);
        let brut: Value = serde_json::from_str(&fs::read_to_string(d.path().join(REGLAGES)).unwrap()).unwrap();
        assert_eq!(brut["modeles_par_dossier"]["Projets"], "incident");
        // Le dernier favori retiré, la clé disparaît.
        basculer(d.path(), "Projets/plan.md").unwrap();
        let brut: Value = serde_json::from_str(&fs::read_to_string(d.path().join(REGLAGES)).unwrap()).unwrap();
        assert!(brut.get(CLE).is_none());
        assert!(basculer(d.path(), "../dehors.md").is_err());
    }

    #[test]
    fn suit_les_renommages_et_passe_les_notes_disparues() {
        let d = espace();
        basculer(d.path(), "a.md").unwrap();
        basculer(d.path(), "Projets/plan.md").unwrap();
        fs::rename(d.path().join("Projets"), d.path().join("Chantiers")).unwrap();
        suivre(d.path(), "Projets", "Chantiers").unwrap();
        assert_eq!(lister(d.path()), ["a.md", "Chantiers/plan.md"]);
        fs::rename(d.path().join("a.md"), d.path().join("alpha.md")).unwrap();
        suivre(d.path(), "a.md", "alpha.md").unwrap();
        assert_eq!(lister(d.path()), ["alpha.md", "Chantiers/plan.md"]);
        fs::remove_file(d.path().join("alpha.md")).unwrap();
        assert_eq!(lister(d.path()), ["Chantiers/plan.md"]);
    }
}
