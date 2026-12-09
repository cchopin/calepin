//! Configuration globale : liste des espaces et espace actif.
//! Stockée dans `~/Library/Application Support/Carnet/config.json`.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::erreur::{Erreur, Resultat};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Espace {
    pub id: String,
    pub nom: String,
    pub chemin: PathBuf,
    #[serde(default)]
    pub distant: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Config {
    #[serde(default)]
    pub espaces: Vec<Espace>,
    #[serde(default)]
    pub espace_actif: Option<String>,
    /// Minutes sans modification avant le commit et l'envoi automatiques.
    #[serde(default = "inactivite_par_defaut")]
    pub inactivite_minutes: u32,
}

fn inactivite_par_defaut() -> u32 {
    5
}

impl Default for Config {
    fn default() -> Self {
        Config { espaces: Vec::new(), espace_actif: None, inactivite_minutes: inactivite_par_defaut() }
    }
}

impl Config {
    pub fn espace(&self, id: &str) -> Resultat<&Espace> {
        self.espaces
            .iter()
            .find(|e| e.id == id)
            .ok_or_else(|| Erreur::message(format!("espace inconnu : {id}")))
    }
}

pub fn domicile() -> Resultat<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| Erreur::message("dossier personnel introuvable"))
}

/// Dossier de configuration. `CARNET_CONFIG_DIR` permet de le déplacer (tests, essais).
pub fn dossier_config() -> Resultat<PathBuf> {
    if let Some(d) = std::env::var_os("CARNET_CONFIG_DIR") {
        return Ok(PathBuf::from(d));
    }
    Ok(domicile()?.join("Library/Application Support/Carnet"))
}

pub fn charger(dossier: &Path) -> Resultat<Config> {
    let fichier = dossier.join("config.json");
    match fs::read_to_string(&fichier) {
        Ok(texte) => Ok(serde_json::from_str(&texte)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
        Err(e) => Err(e.into()),
    }
}

pub fn enregistrer(dossier: &Path, config: &Config) -> Resultat<()> {
    fs::create_dir_all(dossier)?;
    let temporaire = dossier.join("config.json.tmp");
    fs::write(&temporaire, serde_json::to_string_pretty(config)?)?;
    fs::rename(&temporaire, dossier.join("config.json"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absente_donne_config_vide() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(charger(d.path()).unwrap(), Config::default());
    }

    #[test]
    fn aller_retour() {
        let d = tempfile::tempdir().unwrap();
        let config = Config {
            espaces: vec![Espace {
                id: "pro".into(),
                nom: "pro".into(),
                chemin: "/tmp/pro".into(),
                distant: None,
            }],
            espace_actif: Some("pro".into()),
            inactivite_minutes: 10,
        };
        enregistrer(d.path(), &config).unwrap();
        assert_eq!(charger(d.path()).unwrap(), config);
    }

    #[test]
    fn une_config_ancienne_recoit_le_delai_par_defaut() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("config.json"), r#"{"espaces":[],"espace_actif":null}"#).unwrap();
        assert_eq!(charger(d.path()).unwrap().inactivite_minutes, 5);
    }

    #[test]
    fn json_invalide_est_une_erreur() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("config.json"), "{pas du json").unwrap();
        assert!(charger(d.path()).is_err());
    }
}
