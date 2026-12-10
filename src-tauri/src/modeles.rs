//! Modèles de notes : fichiers Markdown de `.carnet/modeles/` dans l'espace, complétés par les
//! modèles fournis. Un dossier peut avoir un modèle par défaut, noté dans `.carnet/reglages.json`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::erreur::{Erreur, Resultat};
use crate::liens::cle;

pub const DOSSIER: &str = ".carnet/modeles";
const REGLAGES: &str = ".carnet/reglages.json";

pub const NOTE_SIMPLE: &str = "# {{titre}}\n\n";
pub const INCIDENT: &str = "\
---
date: {{date}}
type: incident
tags: [incident]
---
# {{titre}}

## Contexte

## Chronologie

- {{heure}} : 

## Impact

## Cause

## Résolution

## Actions

- [ ] 
";

/// Modèles fournis d'office. Un fichier du même nom dans l'espace les remplace.
pub fn fournis() -> [(&'static str, &'static str); 4] {
    [
        ("note simple", NOTE_SIMPLE),
        ("réunion", crate::reunions::MODELE),
        ("incident", INCIDENT),
        ("journal", crate::journal::MODELE),
    ]
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Modele {
    pub nom: String,
    /// Fait partie des modèles fournis.
    pub fourni: bool,
    /// Un fichier de l'espace le définit (ou remplace le modèle fourni).
    pub personnalise: bool,
    /// Fichier du modèle dans l'espace, s'il en a un.
    pub chemin: Option<String>,
}

#[derive(Serialize, Deserialize, Default)]
struct Reglages {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    modeles_par_dossier: BTreeMap<String, String>,
    /// Réglages que cette version ne connaît pas : conservés tels quels.
    #[serde(flatten)]
    autres: serde_json::Map<String, serde_json::Value>,
}

fn lire_reglages(racine: &Path) -> Reglages {
    fs::read_to_string(racine.join(REGLAGES)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn ecrire_reglages(racine: &Path, reglages: &Reglages) -> Resultat<()> {
    fs::create_dir_all(racine.join(".carnet"))?;
    crate::fichiers::ecrire(racine, REGLAGES, &(serde_json::to_string_pretty(reglages)? + "\n"))
}

/// Fichiers de modèles de l'espace : (nom sans extension, chemin).
fn fichiers(racine: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entrees) = fs::read_dir(racine.join(DOSSIER)) else { return Vec::new() };
    let mut trouves: Vec<(String, PathBuf)> = entrees
        .filter_map(Result::ok)
        .filter_map(|e| {
            let nom = e.file_name().to_string_lossy().into_owned();
            let base = nom.strip_suffix(".md").filter(|b| !b.starts_with('.'))?;
            Some((base.to_string(), e.path()))
        })
        .collect();
    trouves.sort();
    trouves
}

fn fichier(racine: &Path, nom: &str) -> Option<(String, PathBuf)> {
    let voulu = cle(nom);
    fichiers(racine).into_iter().find(|(base, _)| cle(base) == voulu)
}

pub fn lister(racine: &Path) -> Vec<Modele> {
    let presents = fichiers(racine);
    let chemin = |base: &str| format!("{DOSSIER}/{base}.md");
    let mut modeles: Vec<Modele> = fournis()
        .iter()
        .map(|(nom, _)| {
            let fichier = presents.iter().find(|(base, _)| cle(base) == cle(nom));
            Modele {
                nom: nom.to_string(),
                fourni: true,
                personnalise: fichier.is_some(),
                chemin: fichier.map(|(base, _)| chemin(base)),
            }
        })
        .collect();
    for (base, _) in presents {
        if !fournis().iter().any(|(nom, _)| cle(nom) == cle(&base)) {
            modeles.push(Modele { chemin: Some(chemin(&base)), nom: base, fourni: false, personnalise: true });
        }
    }
    modeles
}

/// Texte d'un modèle : le fichier de l'espace, sinon le modèle fourni. Le nom se compare sans
/// casse ni accents (`reunion.md` vaut `réunion.md`).
pub fn lire(racine: &Path, nom: &str) -> Option<String> {
    if let Some((_, chemin)) = fichier(racine, nom) {
        if let Ok(texte) = fs::read_to_string(chemin) {
            return Some(texte);
        }
    }
    fournis().iter().find(|(n, _)| cle(n) == cle(nom)).map(|(_, texte)| texte.to_string())
}

pub fn associations(racine: &Path) -> BTreeMap<String, String> {
    lire_reglages(racine).modeles_par_dossier
}

/// Modèle par défaut d'un dossier : le sien, sinon celui du dossier parent le plus proche.
pub fn pour_dossier(racine: &Path, dossier: &str) -> Option<String> {
    let associations = associations(racine);
    let mut courant = dossier.trim_matches('/');
    loop {
        if let Some(nom) = associations.get(courant) {
            return Some(nom.clone());
        }
        if courant.is_empty() {
            return None;
        }
        courant = courant.rfind('/').map(|i| &courant[..i]).unwrap_or("");
    }
}

/// Associe un modèle à un dossier (`""` pour tout l'espace), ou retire l'association.
pub fn associer(racine: &Path, dossier: &str, modele: Option<&str>) -> Resultat<()> {
    // Des réglages illisibles ne sont pas écrasés.
    crate::favoris::reglages(racine)?;
    let mut reglages = lire_reglages(racine);
    let dossier = dossier.trim_matches('/').to_string();
    match modele {
        Some(nom) => {
            if lire(racine, nom).is_none() {
                return Err(Erreur::message(format!("modèle introuvable : {nom}")));
            }
            reglages.modeles_par_dossier.insert(dossier, nom.to_string());
        }
        None => {
            if reglages.modeles_par_dossier.remove(&dossier).is_none() {
                return Ok(());
            }
        }
    }
    ecrire_reglages(racine, &reglages)
}

/// Un dossier a été renommé ou déplacé : ses associations, et celles de ses sous-dossiers, suivent.
pub fn suivre(racine: &Path, ancien: &str, nouveau: &str) -> Resultat<()> {
    crate::favoris::reglages(racine)?;
    let mut reglages = lire_reglages(racine);
    let prefixe = format!("{ancien}/");
    let concernes: Vec<String> = reglages
        .modeles_par_dossier
        .keys()
        .filter(|d| d.as_str() == ancien || d.starts_with(&prefixe))
        .cloned()
        .collect();
    if concernes.is_empty() {
        return Ok(());
    }
    for dossier in concernes {
        if let Some(modele) = reglages.modeles_par_dossier.remove(&dossier) {
            reglages.modeles_par_dossier.insert(format!("{nouveau}{}", &dossier[ancien.len()..]), modele);
        }
    }
    ecrire_reglages(racine, &reglages)
}

/// Rend un modèle modifiable : crée son fichier dans l'espace s'il n'existe pas (copie du modèle
/// fourni, ou modèle neuf) et renvoie son chemin dans l'espace.
pub fn preparer(racine: &Path, nom: &str) -> Resultat<String> {
    if let Some((base, _)) = fichier(racine, nom) {
        return Ok(format!("{DOSSIER}/{base}.md"));
    }
    let nom = crate::fichiers::valider_nom(nom)?;
    let nom = nom.strip_suffix(".md").unwrap_or(nom);
    let contenu = fournis().iter().find(|(n, _)| cle(n) == cle(nom)).map(|(_, t)| *t).unwrap_or(NOTE_SIMPLE);
    fs::create_dir_all(racine.join(DOSSIER))?;
    let relatif = format!("{DOSSIER}/{nom}.md");
    crate::fichiers::ecrire(racine, &relatif, contenu)?;
    Ok(relatif)
}

/// Remplit un modèle pour une note ordinaire. Les variables propres aux réunions sont vides.
pub fn remplir(modele: &str, titre: &str, maintenant: NaiveDateTime) -> String {
    crate::reunions::appliquer_modele(
        modele,
        &[
            ("titre", titre.to_string()),
            ("date", maintenant.format("%Y-%m-%d").to_string()),
            ("heure", maintenant.format("%H:%M").to_string()),
            ("participants", "[]".to_string()),
            ("lien_teams", String::new()),
            ("precedente", String::new()),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quand() -> NaiveDateTime {
        NaiveDateTime::parse_from_str("2026-12-09T14:05", "%Y-%m-%dT%H:%M").unwrap()
    }

    fn noms(racine: &Path) -> Vec<(String, bool, bool)> {
        lister(racine).into_iter().map(|m| (m.nom, m.fourni, m.personnalise)).collect()
    }

    #[test]
    fn propose_les_modeles_fournis_puis_ceux_de_l_espace() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(lister(d.path()).iter().map(|m| m.nom.as_str()).collect::<Vec<_>>(), ["note simple", "réunion", "incident", "journal"]);
        fs::create_dir_all(d.path().join(DOSSIER)).unwrap();
        fs::write(d.path().join(DOSSIER).join("reunion.md"), "à moi").unwrap();
        fs::write(d.path().join(DOSSIER).join("Audit.md"), "# Audit {{titre}}").unwrap();
        fs::write(d.path().join(DOSSIER).join("notes.txt"), "").unwrap();
        assert_eq!(
            noms(d.path()),
            [
                ("note simple".into(), true, false),
                ("réunion".into(), true, true),
                ("incident".into(), true, false),
                ("journal".into(), true, false),
                ("Audit".into(), false, true)
            ]
        );
        assert_eq!(lire(d.path(), "Réunion").as_deref(), Some("à moi"));
        assert_eq!(lire(d.path(), "audit").as_deref(), Some("# Audit {{titre}}"));
        assert_eq!(lire(d.path(), "incident").as_deref(), Some(INCIDENT));
        assert_eq!(lire(d.path(), "absent"), None);
    }

    #[test]
    fn remplit_les_variables_d_une_note_ordinaire() {
        let texte = remplir(INCIDENT, "Panne SQL", quand());
        assert!(texte.starts_with("---\ndate: 2026-12-09\ntype: incident\n"));
        assert!(texte.contains("# Panne SQL\n"));
        assert!(texte.contains("- 14:05 : \n"));
        // Le modèle de réunion sert aussi sans réunion : les lignes sans objet disparaissent.
        let reunion = remplir(crate::reunions::MODELE, "Point", quand());
        assert!(reunion.contains("participants: []\n"));
        assert!(!reunion.contains("Teams") && !reunion.contains("précédente") && !reunion.contains("{{"));
    }

    #[test]
    fn le_modele_d_un_dossier_vaut_pour_ses_sous_dossiers() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(pour_dossier(d.path(), "Incidents"), None);
        associer(d.path(), "Incidents", Some("incident")).unwrap();
        assert_eq!(pour_dossier(d.path(), "Incidents").as_deref(), Some("incident"));
        assert_eq!(pour_dossier(d.path(), "Incidents/2026/Prod").as_deref(), Some("incident"));
        assert_eq!(pour_dossier(d.path(), "Incidentsbis"), None);
        associer(d.path(), "", Some("note simple")).unwrap();
        assert_eq!(pour_dossier(d.path(), "Ailleurs").as_deref(), Some("note simple"));
        assert_eq!(pour_dossier(d.path(), "Incidents/x").as_deref(), Some("incident"));
        associer(d.path(), "Incidents", None).unwrap();
        assert_eq!(pour_dossier(d.path(), "Incidents").as_deref(), Some("note simple"));
        assert!(associer(d.path(), "X", Some("absent")).is_err());
    }

    #[test]
    fn les_associations_suivent_un_dossier_renomme_et_gardent_les_autres_reglages() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join(".carnet")).unwrap();
        fs::write(d.path().join(REGLAGES), r#"{"autre": 3}"#).unwrap();
        associer(d.path(), "Incidents", Some("incident")).unwrap();
        associer(d.path(), "Incidents/Prod", Some("réunion")).unwrap();
        suivre(d.path(), "Incidents", "Archives/Pannes").unwrap();
        let attendu: BTreeMap<String, String> = [("Archives/Pannes", "incident"), ("Archives/Pannes/Prod", "réunion")]
            .into_iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect();
        assert_eq!(associations(d.path()), attendu);
        let brut: serde_json::Value = serde_json::from_str(&fs::read_to_string(d.path().join(REGLAGES)).unwrap()).unwrap();
        assert_eq!(brut["autre"], 3);
    }

    #[test]
    fn prepare_un_modele_pour_le_modifier() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(preparer(d.path(), "incident").unwrap(), ".carnet/modeles/incident.md");
        assert_eq!(fs::read_to_string(d.path().join(".carnet/modeles/incident.md")).unwrap(), INCIDENT);
        fs::write(d.path().join(".carnet/modeles/incident.md"), "modifié").unwrap();
        assert_eq!(preparer(d.path(), "Incident").unwrap(), ".carnet/modeles/incident.md");
        assert_eq!(lire(d.path(), "incident").as_deref(), Some("modifié"));
        assert_eq!(preparer(d.path(), "Audit").unwrap(), ".carnet/modeles/Audit.md");
        assert_eq!(lire(d.path(), "audit").as_deref(), Some(NOTE_SIMPLE));
        assert!(preparer(d.path(), "a/b").is_err());
    }
}
