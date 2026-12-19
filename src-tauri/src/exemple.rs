//! Espace d'exemple : un mode d'emploi fait de notes, fourni avec l'application et écrit à la
//! demande dans un dossier à part. Il n'a pas de dépôt distant et ne touche à aucun autre espace.

use std::fs;
use std::path::{Path, PathBuf};

use chrono::{Days, NaiveDate};

use crate::config::Config;
use crate::erreur::Resultat;
use crate::langue::Langue;
use crate::systeme::Systeme;

/// Nom de l'espace d'exemple.
pub fn nom(langue: Langue) -> &'static str {
    match langue {
        Langue::Fr => "Exemple",
        Langue::En => "Example",
    }
}

/// Note d'accueil de l'espace, mise en favori et ouverte à la création.
pub fn accueil(langue: Langue) -> &'static str {
    match langue {
        Langue::Fr => "Accueil.md",
        Langue::En => "Home.md",
    }
}

macro_rules! notes {
    ($dossier:literal; $($chemin:literal),* $(,)?) => {
        [$(($chemin, include_str!(concat!("../exemple/", $dossier, $chemin)))),*]
    };
}

/// Notes de l'espace, par chemin relatif. Les dossiers numérotés donnent l'ordre de lecture.
pub fn notes(langue: Langue) -> [(&'static str, &'static str); 28] {
    if langue == Langue::En {
        return notes![
            "en/";
            "Home.md",
            "Keyboard shortcuts.md",
            "1 - First steps/Writing a note.md",
            "1 - First steps/Organizing your notes.md",
            "1 - First steps/Finding a note.md",
            "2 - Linking notes/Links and backlinks.md",
            "2 - Linking notes/Tags.md",
            "3 - Everyday work/Open actions.md",
            "3 - Everyday work/Journal and quick capture.md",
            "3 - Everyday work/Templates.md",
            "3 - Everyday work/Meeting notes.md",
            "4 - Formatting/Tables.md",
            "4 - Formatting/Code blocks.md",
            "4 - Formatting/Diagrams.md",
            "4 - Formatting/Images and attachments.md",
            "5 - Syncing and protecting/Git sync.md",
            "5 - Syncing and protecting/SSH key or GitHub token.md",
            "5 - Syncing and protecting/Secret detection.md",
            "5 - Syncing and protecting/Encryption.md",
            "5 - Syncing and protecting/Note history.md",
            "6 - Sharing/Sharing by link.md",
            "6 - Sharing/Exports.md",
            "6 - Sharing/Email summary.md",
            "Example project/Project Atlas.md",
            "Example project/Decision - hosting Atlas.md",
            "Example project/Incident - failed backup.md",
            "Example project/Atlas check-in.md",
            "Example project/Camille Martin.md",
        ];
    }
    notes![
        "";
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
/// un dépôt synchronisé. Chaque langue a le sien : l'exemple d'une langue ne masque pas celui de
/// l'autre. `CARNET_EXEMPLE_ESSAI` le déplace (tests, essais).
pub fn dossier(domicile: &Path, langue: Langue) -> PathBuf {
    match std::env::var_os("CARNET_EXEMPLE_ESSAI") {
        Some(d) => PathBuf::from(d),
        None => domicile.join(match langue {
            Langue::Fr => "Carnet-exemple",
            Langue::En => "Carnet-example",
        }),
    }
}

/// Nom à donner à l'espace : « Exemple », ou « Exemple 2 » si un autre espace le porte déjà.
pub fn nom_libre(config: &Config, langue: Langue) -> String {
    let base = nom(langue);
    let pris = |nom: &str| config.espaces.iter().any(|e| e.nom.eq_ignore_ascii_case(nom));
    (1..).map(|n| if n == 1 { base.to_string() } else { format!("{base} {n}") }).find(|nom| !pris(nom)).expect("un nom libre")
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

/// Le même vocabulaire pour les notes en anglais.
const VOCABULARY: [(&str, &str); 9] = [
    ("macOS Keychain", "Windows Credential Manager"),
    ("Keychain", "Credential Manager"),
    ("macOS menu bar", "Windows notification area"),
    ("menu bar", "notification area"),
    ("this Mac", "this PC"),
    ("the Finder", "File Explorer"),
    ("macOS", "Windows"),
    ("Cmd+", "Ctrl+"),
    ("Option+", "Alt+"),
];

/// Sous Linux, le coffre des secrets s'appelle aussi un trousseau ; le reste se dit comme sous Windows.
const SOUS_LINUX: [(&str, &str); 14] = [
    ("Trousseau de macOS", "Trousseau du système"),
    ("barre de menus de macOS", "zone de notification"),
    ("barre de menus", "zone de notification"),
    ("ce Mac", "ce PC"),
    ("le Finder", "le gestionnaire de fichiers"),
    ("macOS Keychain", "system keyring"),
    ("Keychain", "keyring"),
    ("macOS menu bar", "notification area"),
    ("menu bar", "notification area"),
    ("this Mac", "this PC"),
    ("the Finder", "the file manager"),
    ("macOS", "Linux"),
    ("Cmd+", "Ctrl+"),
    ("Option+", "Alt+"),
];

/// Texte d'une note tel qu'il sera écrit : dates calculées, vocabulaire du système.
pub fn preparer(texte: &str, aujourdhui: NaiveDate, systeme: Systeme) -> String {
    let jour = |date: Option<NaiveDate>| date.unwrap_or(aujourdhui).format("%Y-%m-%d").to_string();
    let mut texte = texte
        .replace("{{aujourdhui}}", &jour(Some(aujourdhui)))
        .replace("{{hier}}", &jour(aujourdhui.checked_sub_days(Days::new(1))))
        .replace("{{demain}}", &jour(aujourdhui.checked_add_days(Days::new(1))))
        .replace("{{semaine}}", &jour(aujourdhui.checked_add_days(Days::new(7))));
    let vocabulaire: Vec<&(&str, &str)> = match systeme {
        Systeme::Mac => Vec::new(),
        Systeme::Windows => VOCABULAIRE.iter().chain(VOCABULARY.iter()).collect(),
        Systeme::Linux => SOUS_LINUX.iter().collect(),
    };
    for (mac, ici) in vocabulaire {
        texte = texte.replace(mac, ici);
    }
    texte
}

/// Vrai si le dossier contient déjà quelque chose : il est alors repris tel quel.
fn occupe(dossier: &Path) -> bool {
    fs::read_dir(dossier).map(|mut d| d.next().is_some()).unwrap_or(false)
}

/// Écrit l'espace d'exemple dans `dossier`, sauf s'il contient déjà quelque chose : un exemple
/// déjà modifié n'est jamais écrasé. Vrai si les notes ont été écrites.
pub fn ecrire(dossier: &Path, aujourdhui: NaiveDate, systeme: Systeme, langue: Langue) -> Resultat<bool> {
    if occupe(dossier) {
        return Ok(false);
    }
    for (chemin, texte) in notes(langue) {
        let fichier = chemin.split('/').fold(dossier.to_path_buf(), |d, partie| d.join(partie));
        if let Some(parent) = fichier.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(fichier, preparer(texte, aujourdhui, systeme))?;
    }
    fs::create_dir_all(dossier.join(".carnet"))?;
    let reglages = format!("{{\n  \"favoris\": [\n    \"{}\"\n  ]\n}}\n", accueil(langue));
    fs::write(dossier.join(".carnet").join("reglages.json"), reglages)?;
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
        let texte = preparer("({{hier}}) ({{aujourdhui}}) ({{demain}}) ({{semaine}}) {{date}}", jour(), Systeme::Mac);
        assert_eq!(texte, "(2026-12-30) (2026-12-31) (2027-01-01) (2027-01-07) {{date}}");
    }

    #[test]
    fn parle_comme_windows_sous_windows() {
        let texte = "Cmd+Option+S, le Trousseau de macOS, ce Mac, le Finder";
        assert_eq!(preparer(texte, jour(), Systeme::Mac), texte);
        assert_eq!(
            preparer(texte, jour(), Systeme::Windows),
            "Ctrl+Alt+S, le Gestionnaire d'identification de Windows, ce PC, l'Explorateur"
        );
    }

    #[test]
    fn parle_comme_linux_sous_linux() {
        let texte = "Cmd+Option+S, le Trousseau de macOS, le Trousseau, ce Mac, le Finder, la barre de menus de macOS";
        assert_eq!(
            preparer(texte, jour(), Systeme::Linux),
            "Ctrl+Alt+S, le Trousseau du système, le Trousseau, ce PC, le gestionnaire de fichiers, la zone de notification"
        );
        let text = "Cmd+Option+S, the macOS Keychain, this Mac, the Finder, the macOS menu bar";
        assert_eq!(
            preparer(text, jour(), Systeme::Linux),
            "Ctrl+Alt+S, the system keyring, this PC, the file manager, the notification area"
        );
    }

    #[test]
    fn ecrit_les_notes_une_seule_fois() {
        let d = tempfile::tempdir().unwrap();
        let racine = d.path().join("exemple");
        assert!(ecrire(&racine, jour(), Systeme::Mac, Langue::Fr).unwrap());
        assert!(racine.join("Accueil.md").is_file());
        assert!(racine.join("Exemple de projet").join("Projet Atlas.md").is_file());
        assert_eq!(crate::favoris::lister(&racine), ["Accueil.md"]);
        let actions = fs::read_to_string(racine.join("3 - Travailler au quotidien").join("Actions ouvertes.md")).unwrap();
        assert!(actions.contains("(2026-12-30)") && !actions.contains("{{hier}}"));
        // Un exemple déjà là, même modifié, est gardé.
        fs::write(racine.join("Accueil.md"), "à moi").unwrap();
        assert!(!ecrire(&racine, jour(), Systeme::Mac, Langue::Fr).unwrap());
        assert_eq!(fs::read_to_string(racine.join("Accueil.md")).unwrap(), "à moi");
    }

    const LANGUES: [Langue; 2] = [Langue::Fr, Langue::En];

    #[test]
    fn les_liens_menent_tous_a_une_note() {
        for langue in LANGUES {
            let chemins: Vec<&str> = notes(langue).iter().map(|(chemin, _)| *chemin).collect();
            for (chemin, texte) in notes(langue) {
                for lien in crate::liens::extraire(texte) {
                    // Seul lien volontairement sans note : il montre la création par un clic.
                    if lien.cible == "Ma première note" || lien.cible == "My first note" {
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
    }

    #[test]
    fn l_exemple_anglais_suit_l_exemple_francais() {
        let (francais, anglais) = (notes(Langue::Fr), notes(Langue::En));
        for ((chemin_fr, fr), (chemin_en, en)) in francais.iter().zip(anglais.iter()) {
            assert_eq!(chemin_fr.matches('/').count(), chemin_en.matches('/').count(), "{chemin_en}");
            let compter = |texte: &str, motif: &str| texte.matches(motif).count();
            for motif in ["{{", "- [ ]", "- [x]", "[[", "```", "\n## "] {
                assert_eq!(compter(fr, motif), compter(en, motif), "{chemin_en} : {motif}");
            }
            assert!(!en.chars().any(|c| "éèêàùçôî«»".contains(c)), "{chemin_en} : reste du français");
        }
        let d = tempfile::tempdir().unwrap();
        assert!(ecrire(d.path(), jour(), Systeme::Mac, Langue::En).unwrap());
        assert_eq!(crate::favoris::lister(d.path()), ["Home.md"]);
        assert!(d.path().join("Example project").join("Project Atlas.md").is_file());
    }

    #[test]
    fn l_anglais_parle_aussi_comme_windows() {
        let texte = "Cmd+Option+S, the macOS Keychain, this Mac, the Finder, the macOS menu bar";
        assert_eq!(
            preparer(texte, jour(), Systeme::Windows),
            "Ctrl+Alt+S, the Windows Credential Manager, this PC, File Explorer, the Windows notification area"
        );
    }

    #[test]
    fn aucune_note_ne_declenche_la_detection_de_secrets() {
        for (chemin, texte) in LANGUES.iter().flat_map(|langue| notes(*langue)) {
            for systeme in [Systeme::Mac, Systeme::Windows, Systeme::Linux] {
                let trouves = crate::secrets::analyser(chemin, &preparer(texte, jour(), systeme), &BTreeSet::new());
                assert!(trouves.is_empty(), "{chemin}, ligne {} : {}", trouves[0].ligne, trouves[0].regle);
            }
        }
    }

    #[test]
    fn respecte_les_regles_des_textes() {
        for (chemin, texte) in LANGUES.iter().flat_map(|langue| notes(*langue)) {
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
        assert_eq!(nom_libre(&config, Langue::Fr), "Exemple");
        assert_eq!(nom_libre(&config, Langue::En), "Example");
        let d = tempfile::tempdir().unwrap();
        crate::espaces::ajouter(&mut config, "exemple", &d.path().join("a").to_string_lossy(), d.path()).unwrap();
        assert_eq!(nom_libre(&config, Langue::Fr), "Exemple 2");
    }
}
