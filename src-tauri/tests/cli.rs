//! Commandes pour les scripts, de bout en bout : le vrai binaire, sa sortie standard, sa sortie
//! d'erreur (en anglais) et son code de sortie. La configuration et le Trousseau sont des dossiers d'essai.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use carnet_lib::chiffrement;
use carnet_lib::config::{self, Config, Espace};

struct Poste {
    dossier: tempfile::TempDir,
}

/// Un poste d'essai avec un espace « pro », affiché dans Carnet.
fn poste() -> Poste {
    let dossier = tempfile::tempdir().unwrap();
    let espace = dossier.path().join("pro");
    fs::create_dir_all(&espace).unwrap();
    let config = Config {
        espaces: vec![Espace { id: "pro".into(), nom: "pro".into(), chemin: espace, distant: None, icone: None }],
        espace_actif: Some("pro".into()),
        ..Config::default()
    };
    config::enregistrer(&dossier.path().join("config"), &config).unwrap();
    Poste { dossier }
}

impl Poste {
    fn espace(&self) -> PathBuf {
        self.dossier.path().join("pro")
    }

    fn carnet(&self, mots: &[&str], entree: &str) -> Output {
        let mut enfant = Command::new(env!("CARGO_BIN_EXE_carnet"))
            .args(mots)
            // Les essais ne touchent ni la vraie configuration ni le vrai Trousseau.
            .env("CARNET_CONFIG_DIR", self.dossier.path().join("config"))
            .env(chiffrement::VARIABLE_TROUSSEAU, self.dossier.path().join("trousseau"))
            .env("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" })
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        enfant.stdin.take().unwrap().write_all(entree.as_bytes()).unwrap();
        enfant.wait_with_output().unwrap()
    }
}

fn sortie(resultat: &Output) -> String {
    String::from_utf8_lossy(&resultat.stdout).into_owned()
}

fn erreur(resultat: &Output) -> String {
    String::from_utf8_lossy(&resultat.stderr).trim().to_string()
}

fn lire(dossier: &Path, chemin: &str) -> String {
    fs::read_to_string(dossier.join(chemin)).unwrap()
}

#[test]
fn ecrit_puis_relit_une_note_par_le_binaire() {
    let p = poste();
    let ecrite = p.carnet(&["write", "Projets/Atlas", "--stdin"], "# Atlas\n\nhébergement à choisir\n");
    assert!(ecrite.status.success(), "{}", erreur(&ecrite));
    let reponse: serde_json::Value = serde_json::from_str(&sortie(&ecrite)).unwrap();
    assert_eq!(reponse, serde_json::json!({ "space": "pro", "path": "Projets/Atlas.md" }));
    assert_eq!(lire(&p.espace(), "Projets/Atlas.md"), "# Atlas\n\nhébergement à choisir\n");

    let lue = p.carnet(&["read", "Projets/Atlas"], "");
    assert_eq!(sortie(&lue), "# Atlas\n\nhébergement à choisir\n");

    let trouvees: serde_json::Value = serde_json::from_str(&sortie(&p.carnet(&["search", "hebergement"], ""))).unwrap();
    assert_eq!(trouvees[0]["path"], "Projets/Atlas.md");
}

#[test]
fn un_echec_va_sur_la_sortie_d_erreur_avec_le_code_1() {
    let p = poste();
    let inconnue = p.carnet(&["lirre", "Note"], "");
    assert_eq!(inconnue.status.code(), Some(1));
    assert_eq!(sortie(&inconnue), "");
    assert_eq!(erreur(&inconnue), "carnet: unknown command: lirre (“carnet help” lists them)");

    let absente = p.carnet(&["read", "Absente"], "");
    assert_eq!(absente.status.code(), Some(1));
    assert_eq!(erreur(&absente), "carnet: note not found: Absente.md");
}

#[test]
fn un_espace_verrouille_n_est_ni_lu_ni_ecrit() {
    let p = poste();
    // L'espace est chiffré et sa clé n'est pas dans le Trousseau d'essai.
    let (_, destinataire) = chiffrement::generer();
    fs::create_dir_all(p.espace().join(".carnet")).unwrap();
    fs::write(p.espace().join(chiffrement::FICHIER), format!(r#"{{"version":1,"destinataire":"{destinataire}"}}"#)).unwrap();
    fs::write(p.espace().join("Note.md"), "contenu chiffré").unwrap();

    for mots in [&["read", "Note"][..], &["write", "Note", "--text", "en clair"], &["delete", "Note"]] {
        let refusee = p.carnet(mots, "");
        assert_eq!(refusee.status.code(), Some(1), "{mots:?}");
        assert!(erreur(&refusee).starts_with("carnet: locked space"), "{}", erreur(&refusee));
    }
    assert_eq!(lire(&p.espace(), "Note.md"), "contenu chiffré");
    // Une recherche dans tous les espaces passe à côté sans rien en montrer.
    assert_eq!(sortie(&p.carnet(&["search", "contenu"], "")).trim(), "[]");
}

#[test]
fn synchronise_avec_un_depot_distant() {
    let p = poste();
    let distant = p.dossier.path().join("distant.git");
    let git = |dossier: &Path, mots: &[&str]| {
        let resultat = Command::new("git").current_dir(dossier).args(mots).output().unwrap();
        assert!(resultat.status.success(), "git {mots:?} : {}", erreur(&resultat));
        sortie(&resultat).trim().to_string()
    };
    fs::create_dir_all(&distant).unwrap();
    git(&distant, &["init", "-q", "--bare", "-b", "main"]);
    carnet_lib::git::definir_distant(&p.espace(), Some(distant.to_str().unwrap())).unwrap();

    assert!(p.carnet(&["write", "Atlas", "--text", "# Atlas"], "").status.success());
    let synchronisee = p.carnet(&["sync"], "");
    assert!(synchronisee.status.success(), "{}", erreur(&synchronisee));
    let bilan: serde_json::Value = serde_json::from_str(&sortie(&synchronisee)).unwrap();
    assert_eq!(bilan["outcome"], "up-to-date");
    assert_eq!(bilan["status"]["to_push"], 0);
    // La note est arrivée sur le dépôt distant.
    assert_eq!(git(&distant, &["show", "main:Atlas.md"]), "# Atlas");

    let etat: serde_json::Value = serde_json::from_str(&sortie(&p.carnet(&["status"], ""))).unwrap();
    assert_eq!(etat["status"]["changes"], 0);
}

#[test]
fn deux_synchronisations_lancees_ensemble_attendent_leur_tour() {
    let p = poste();
    fs::write(p.espace().join("Note.md"), "une note\n").unwrap();
    // L'espace n'a pas encore de dépôt : sans verrou, chacune le créerait de son côté.
    let (une, autre) = std::thread::scope(|fils| {
        let une = fils.spawn(|| p.carnet(&["sync"], ""));
        let autre = fils.spawn(|| p.carnet(&["sync"], ""));
        (une.join().unwrap(), autre.join().unwrap())
    });
    for resultat in [&une, &autre] {
        assert!(resultat.status.success(), "{}", erreur(resultat));
    }
    let etat: serde_json::Value = serde_json::from_str(&sortie(&p.carnet(&["status"], ""))).unwrap();
    assert_eq!(etat["status"]["changes"], 0);
}
