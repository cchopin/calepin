//! Espace d'exemple : un mode d'emploi fait de notes, fourni avec l'application et écrit à la
//! demande dans un dossier à part. Il n'a pas de dépôt distant et ne touche à aucun autre espace.

use std::fs;
use std::path::{Path, PathBuf};

use chrono::{Days, NaiveDate};

use crate::config::Config;
use crate::erreur::Resultat;

pub const NOM: &str = "Exemple";
const DOSSIER: &str = "Carnet-exemple";

macro_rules! notes {
    ($($chemin:literal),* $(,)?) => {
        [$(($chemin, include_str!(concat!("../exemple/", $chemin)))),*]
    };
}

/// Notes de l'espace, par chemin relatif. Les dossiers numérotés donnent l'ordre de lecture.
pub fn notes() -> [(&'static str, &'static str); 28] {
    notes![
        "Accueil.md",
        "Raccourcis clavier.md",
        "1 - Premiers pas/Écrire une note.md",
        "1 - Premiers pas/Ranger ses notes.md",
        "1 - Premiers pas/Trouver une note.md",
        "2 - Relier les notes/Liens et rétroliens.md",
        "2 - Relier les notes/Tags.md",
        "3 - Travailler au quotidien/Actions ouvertes.md",
        "3 - Travailler au quotidien/Journal et capture rapide.md",
        "3 - Travailler au quotidien/Modèles.md",
        "3 - Travailler au quotidien/Notes de réunion.md",
        "4 - Mettre en forme/Tableaux.md",
        "4 - Mettre en forme/Blocs de code.md",
        "4 - Mettre en forme/Diagrammes.md",
        "4 - Mettre en forme/Images et pièces jointes.md",
        "5 - Synchroniser et protéger/Synchronisation Git.md",
        "5 - Synchroniser et protéger/Clé SSH ou token GitHub.md",
        "5 - Synchroniser et protéger/Détection de secrets.md",
        "5 - Synchroniser et protéger/Chiffrement.md",
        "5 - Synchroniser et protéger/Historique d'une note.md",
        "6 - Partager/Partage par un lien.md",
        "6 - Partager/Exports.md",
        "6 - Partager/Compte rendu par mail.md",
        "Exemple de projet/Projet Atlas.md",
        "Exemple de projet/Décision - hébergement d'Atlas.md",
        "Exemple de projet/Incident - sauvegarde en échec.md",
        "Exemple de projet/Point Atlas.md",
        "Exemple de projet/Camille Martin.md",
    ]
}

/// Dossier de l'espace d'exemple : à côté de `~/Carnet`, jamais dedans, pour ne pas entrer dans
/// un dépôt synchronisé. `CARNET_EXEMPLE_ESSAI` le déplace (tests, essais).
pub fn dossier(domicile: &Path) -> PathBuf {
    match std::env::var_os("CARNET_EXEMPLE_ESSAI") {
        Some(d) => PathBuf::from(d),
        None => domicile.join(DOSSIER),
    }
}

/// Nom à donner à l'espace : « Exemple », ou « Exemple 2 » si un autre espace le porte déjà.
pub fn nom_libre(config: &Config) -> String {
    let pris = |nom: &str| config.espaces.iter().any(|e| e.nom.eq_ignore_ascii_case(nom));
    (1..).map(|n| if n == 1 { NOM.to_string() } else { format!("{NOM} {n}") }).find(|nom| !pris(nom)).expect("un nom libre")
}

/// Les notes sont écrites pour macOS ; voici ce qui se dit autrement sous Windows.
const VOCABULAIRE: [(&str, &str); 9] = [
    ("Trousseau de macOS", "Gestionnaire d'identification de Windows"),
    ("Trousseau", "Gestionnaire d'identification"),
    ("barre de menus de macOS", "zone de notification de Windows"),
    ("barre de menus", "zone de notification"),
    ("ce Mac", "ce PC"),
    ("le Finder", "l'Explorateur"),
    ("macOS", "Windows"),
    ("Cmd+", "Ctrl+"),
    ("Option+", "Alt+"),
];

/// Texte d'une note tel qu'il sera écrit : dates calculées, vocabulaire du système.
pub fn preparer(texte: &str, aujourdhui: NaiveDate, windows: bool) -> String {
    let jour = |date: Option<NaiveDate>| date.unwrap_or(aujourdhui).format("%Y-%m-%d").to_string();
    let mut texte = texte
        .replace("{{aujourdhui}}", &jour(Some(aujourdhui)))
        .replace("{{hier}}", &jour(aujourdhui.checked_sub_days(Days::new(1))))
        .replace("{{demain}}", &jour(aujourdhui.checked_add_days(Days::new(1))))
        .replace("{{semaine}}", &jour(aujourdhui.checked_add_days(Days::new(7))));
    if windows {
        for (mac, pc) in VOCABULAIRE {
            texte = texte.replace(mac, pc);
        }
    }
    texte
}

/// Vrai si le dossier contient déjà quelque chose : il est alors repris tel quel.
fn occupe(dossier: &Path) -> bool {
    fs::read_dir(dossier).map(|mut d| d.next().is_some()).unwrap_or(false)
}

/// Écrit l'espace d'exemple dans `dossier`, sauf s'il contient déjà quelque chose : un exemple
/// déjà modifié n'est jamais écrasé. Vrai si les notes ont été écrites.
pub fn ecrire(dossier: &Path, aujourdhui: NaiveDate, windows: bool) -> Resultat<bool> {
    if occupe(dossier) {
        return Ok(false);
    }
    for (chemin, texte) in notes() {
        let fichier = chemin.split('/').fold(dossier.to_path_buf(), |d, partie| d.join(partie));
        if let Some(parent) = fichier.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(fichier, preparer(texte, aujourdhui, windows))?;
    }
    fs::create_dir_all(dossier.join(".carnet"))?;
    fs::write(dossier.join(".carnet").join("reglages.json"), "{\n  \"favoris\": [\n    \"Accueil.md\"\n  ]\n}\n")?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn jour() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 31).unwrap()
    }

    #[test]
    fn calcule_les_dates_et_garde_les_variables_des_modeles() {
        let texte = preparer("({{hier}}) ({{aujourdhui}}) ({{demain}}) ({{semaine}}) {{date}}", jour(), false);
        assert_eq!(texte, "(2026-12-30) (2026-12-31) (2027-01-01) (2027-01-07) {{date}}");
    }

    #[test]
    fn parle_comme_windows_sous_windows() {
        let texte = "Cmd+Option+S, le Trousseau de macOS, ce Mac, le Finder";
        assert_eq!(preparer(texte, jour(), false), texte);
        assert_eq!(
            preparer(texte, jour(), true),
            "Ctrl+Alt+S, le Gestionnaire d'identification de Windows, ce PC, l'Explorateur"
        );
    }

    #[test]
    fn ecrit_les_notes_une_seule_fois() {
        let d = tempfile::tempdir().unwrap();
        let racine = d.path().join("exemple");
        assert!(ecrire(&racine, jour(), false).unwrap());
        assert!(racine.join("Accueil.md").is_file());
        assert!(racine.join("Exemple de projet").join("Projet Atlas.md").is_file());
        assert_eq!(crate::favoris::lister(&racine), ["Accueil.md"]);
        let actions = fs::read_to_string(racine.join("3 - Travailler au quotidien").join("Actions ouvertes.md")).unwrap();
        assert!(actions.contains("(2026-12-30)") && !actions.contains("{{hier}}"));
        // Un exemple déjà là, même modifié, est gardé.
        fs::write(racine.join("Accueil.md"), "à moi").unwrap();
        assert!(!ecrire(&racine, jour(), false).unwrap());
        assert_eq!(fs::read_to_string(racine.join("Accueil.md")).unwrap(), "à moi");
    }

    #[test]
    fn les_liens_menent_tous_a_une_note() {
        let chemins: Vec<&str> = notes().iter().map(|(chemin, _)| *chemin).collect();
        for (chemin, texte) in notes() {
            for lien in crate::liens::extraire(texte) {
                // Seul lien volontairement sans note : il montre la création par un clic.
                if lien.cible == "Ma première note" {
                    continue;
                }
                assert!(
                    crate::liens::resoudre(&lien.cible, chemin, chemins.iter().copied()).is_some(),
                    "{chemin}, ligne {} : [[{}]] ne mène nulle part",
                    lien.ligne,
                    lien.cible
                );
            }
        }
    }

    #[test]
    fn aucune_note_ne_declenche_la_detection_de_secrets() {
        for (chemin, texte) in notes() {
            for windows in [false, true] {
                let trouves = crate::secrets::analyser(chemin, &preparer(texte, jour(), windows), &BTreeSet::new());
                assert!(trouves.is_empty(), "{chemin}, ligne {} : {}", trouves[0].ligne, trouves[0].regle);
            }
        }
    }

    #[test]
    fn respecte_les_regles_des_textes() {
        for (chemin, texte) in notes() {
            assert!(!texte.contains('—') && !texte.contains('–'), "{chemin} : tiret long");
            assert!(texte.starts_with("# ") || texte.starts_with("---\n"), "{chemin} : pas de titre");
            for partie in chemin.split('/') {
                assert!(crate::fichiers::nom_valide_sous_windows(partie).is_ok(), "{chemin}");
            }
        }
    }

    #[test]
    fn propose_un_nom_libre() {
        let mut config: Config = serde_json::from_str("{}").unwrap();
        assert_eq!(nom_libre(&config), "Exemple");
        let d = tempfile::tempdir().unwrap();
        crate::espaces::ajouter(&mut config, "exemple", &d.path().join("a").to_string_lossy(), d.path()).unwrap();
        assert_eq!(nom_libre(&config), "Exemple 2");
    }
}
