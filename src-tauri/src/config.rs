//! Configuration globale : liste des espaces et espace actif.
//! Stockée dans `~/Library/Application Support/Carnet/config.json` (`%APPDATA%\Carnet` sous Windows).

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::erreur::{Erreur, Resultat};
use crate::langue::Langue;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Espace {
    pub id: String,
    pub nom: String,
    pub chemin: PathBuf,
    #[serde(default)]
    pub distant: Option<String>,
    /// Icône affichée à la place de l'initiale, par son nom. Absente : l'initiale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icone: Option<String>,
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
    /// Raccourci global qui crée une note de réunion. Vide : pas de raccourci.
    #[serde(default = "raccourci_par_defaut")]
    pub raccourci_reunion: String,
    /// Espace qui reçoit les notes de réunion. Absent : l'espace « pro », sinon l'espace affiché.
    #[serde(default)]
    pub espace_reunions: Option<String>,
    /// Carnet se lance à l'ouverture de session et reste dans la barre de menus, fenêtre fermée.
    #[serde(default)]
    pub lancement_session: bool,
    /// Notification du matin : actions à faire aujourd'hui et en retard.
    #[serde(default = "oui")]
    pub rappel_actions: bool,
    /// Au lancement, Carnet demande à GitHub s'il existe une version plus récente.
    #[serde(default = "oui")]
    pub verifier_versions: bool,
    /// Langue de l'interface : « fr », « en » ou « systeme ». Absente d'une configuration écrite
    /// avant la 0.6 : voir `reglage_langue`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub langue: Option<String>,
}

fn oui() -> bool {
    true
}

fn raccourci_par_defaut() -> String {
    "CmdOrCtrl+Shift+M".to_string()
}

fn inactivite_par_defaut() -> u32 {
    5
}

impl Default for Config {
    fn default() -> Self {
        Config {
            espaces: Vec::new(),
            espace_actif: None,
            inactivite_minutes: inactivite_par_defaut(),
            raccourci_reunion: raccourci_par_defaut(),
            espace_reunions: None,
            lancement_session: false,
            rappel_actions: true,
            verifier_versions: true,
            langue: None,
        }
    }
}

impl Config {
    /// Réglage de langue en vigueur. Jusqu'à la 0.5, Carnet était publié en deux versions, une par
    /// langue, et la configuration ne disait pas laquelle était installée. Les espaces que chacune
    /// créait le disent : qui avait la version anglaise la garde, même sur un système en français.
    /// Sans indice, ou avec des indices contraires, la langue est celle du système.
    pub fn reglage_langue(&self) -> String {
        if let Some(reglage) = &self.langue {
            return reglage.clone();
        }
        let creee_en = |langue: Langue| {
            let noms = crate::espaces::par_defaut(langue);
            self.espaces.iter().any(|e| noms.contains(&e.nom.as_str()) || e.nom == crate::exemple::nom(langue))
        };
        match (creee_en(Langue::Fr), creee_en(Langue::En)) {
            (true, false) => Langue::Fr.code(),
            (false, true) => Langue::En.code(),
            _ => crate::langue::SYSTEME,
        }
        .to_string()
    }

    pub fn espace(&self, id: &str) -> Resultat<&Espace> {
        self.espaces
            .iter()
            .find(|e| e.id == id)
            .ok_or_else(|| Erreur::message(format!("espace inconnu : {id}")))
    }
}

pub fn domicile() -> Resultat<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| Erreur::message("dossier personnel introuvable"))
}

/// Dossier de configuration. `CARNET_CONFIG_DIR` permet de le déplacer (tests, essais).
pub fn dossier_config() -> Resultat<PathBuf> {
    if let Some(d) = std::env::var_os("CARNET_CONFIG_DIR") {
        return Ok(PathBuf::from(d));
    }
    if cfg!(windows) {
        // `%APPDATA%\Carnet`, à défaut le dossier habituel sous le dossier personnel.
        return Ok(match std::env::var_os("APPDATA").filter(|v| !v.is_empty()) {
            Some(donnees) => PathBuf::from(donnees).join("Carnet"),
            None => domicile()?.join("AppData").join("Roaming").join("Carnet"),
        });
    }
    if cfg!(target_os = "macos") {
        return Ok(domicile()?.join("Library/Application Support/Carnet"));
    }
    // Linux : `$XDG_CONFIG_HOME/carnet`, à défaut `~/.config/carnet`.
    Ok(dossier_xdg("XDG_CONFIG_HOME", ".config")?.join("carnet"))
}

/// Dossier de base d'un bureau Linux : la variable si elle donne un chemin absolu, sinon `defaut`
/// sous le dossier personnel.
pub fn dossier_xdg(variable: &str, defaut: &str) -> Resultat<PathBuf> {
    match std::env::var_os(variable).map(PathBuf::from).filter(|d| d.is_absolute()) {
        Some(dossier) => Ok(dossier),
        None => Ok(domicile()?.join(defaut)),
    }
}

pub fn charger(dossier: &Path) -> Resultat<Config> {
    let fichier = dossier.join("config.json");
    match fs::read_to_string(&fichier) {
        Ok(texte) => Ok(serde_json::from_str(&texte)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
        Err(e) => Err(e.into()),
    }
}

/// Charge la configuration. Un fichier illisible (coupure pendant une écriture, édition à la
/// main ratée) est mis de côté sous un autre nom, et Carnet repart d'une configuration vide
/// plutôt que de ne plus se lancer. Renvoie le fichier écarté, s'il y en a un.
pub fn charger_ou_ecarter(dossier: &Path) -> (Config, Option<PathBuf>) {
    match charger(dossier) {
        Ok(config) => (config, None),
        Err(_) => {
            let horodatage = chrono::Local::now().format("%Y%m%d-%H%M%S");
            let ecartee = dossier.join(format!("config-illisible-{horodatage}.json"));
            let deplacee = fs::rename(dossier.join("config.json"), &ecartee).is_ok();
            (Config::default(), deplacee.then_some(ecartee))
        }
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
                icone: Some("maison".into()),
            }],
            espace_actif: Some("pro".into()),
            inactivite_minutes: 10,
            raccourci_reunion: "CmdOrCtrl+Alt+R".into(),
            espace_reunions: Some("pro".into()),
            lancement_session: true,
            rappel_actions: false,
            verifier_versions: false,
            langue: Some("en".into()),
        };
        enregistrer(d.path(), &config).unwrap();
        assert_eq!(charger(d.path()).unwrap(), config);
    }

    #[test]
    fn une_config_sans_langue_garde_celle_de_la_version_d_avant() {
        let reglage = |langue: Option<&str>, noms: &[&str]| {
            let espaces = noms
                .iter()
                .map(|nom| Espace { id: nom.to_string(), nom: nom.to_string(), chemin: "/tmp".into(), distant: None, icone: None })
                .collect();
            Config { espaces, langue: langue.map(str::to_string), ..Config::default() }.reglage_langue()
        };
        assert_eq!(reglage(None, &["work", "personal", "other"]), "en");
        assert_eq!(reglage(None, &["pro", "Altair"]), "fr");
        assert_eq!(reglage(None, &["Example"]), "en");
        assert_eq!(reglage(None, &["Exemple"]), "fr");
        // Aucun indice, ou des indices contraires : la langue du système.
        assert_eq!(reglage(None, &[]), "systeme");
        assert_eq!(reglage(None, &["Notes"]), "systeme");
        assert_eq!(reglage(None, &["pro", "work"]), "systeme");
        // Un choix enregistré n'est jamais deviné.
        assert_eq!(reglage(Some("systeme"), &["pro"]), "systeme");
        assert_eq!(reglage(Some("en"), &["pro"]), "en");
    }

    #[test]
    fn une_config_ancienne_recoit_le_delai_par_defaut() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("config.json"), r#"{"espaces":[],"espace_actif":null}"#).unwrap();
        let config = charger(d.path()).unwrap();
        assert_eq!(config.inactivite_minutes, 5);
        assert_eq!(config.raccourci_reunion, "CmdOrCtrl+Shift+M");
    }

    #[test]
    fn json_invalide_est_une_erreur() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("config.json"), "{pas du json").unwrap();
        assert!(charger(d.path()).is_err());
    }
}
