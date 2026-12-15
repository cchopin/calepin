//! Espaces préparés par quelqu'un d'autre : des liens symboliques ou un `.git` piégé ne doivent ni
//! faire écrire Carnet hors de l'espace, ni lui faire lancer un programme.
#![cfg(unix)]

use std::fs;
use std::io::Write;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use carnet_lib::config::{self, Config, Espace};
use carnet_lib::{chiffrement, espaces, fichiers, git, journal, modeles, recherche, reunions, secrets};

struct Poste {
    dossier: tempfile::TempDir,
}

fn espace(nom: &str, chemin: PathBuf) -> Espace {
    Espace { id: nom.into(), nom: nom.into(), chemin, distant: None, icone: None }
}

fn poste() -> Poste {
    let p = Poste { dossier: tempfile::tempdir().unwrap() };
    fs::create_dir_all(p.espace().join(".carnet")).unwrap();
    fs::create_dir(p.dehors()).unwrap();
    let config = Config { espaces: vec![espace("pro", p.espace())], espace_actif: Some("pro".into()), ..Config::default() };
    config::enregistrer(&p.dossier.path().join("config"), &config).unwrap();
    p
}

impl Poste {
    fn espace(&self) -> PathBuf {
        self.dossier.path().join("pro")
    }

    fn dehors(&self) -> PathBuf {
        self.dossier.path().join("dehors")
    }

    /// Le fichier que l'attaquant vise, par exemple `~/.zshrc`.
    fn cible(&self) -> PathBuf {
        self.dehors().join("zshrc")
    }

    fn lier(&self, cible: &Path, lien: &str) {
        let lien = self.espace().join(lien);
        fs::create_dir_all(lien.parent().unwrap()).unwrap();
        symlink(cible, lien).unwrap();
    }

    fn rien_dehors(&self) -> bool {
        fs::read_dir(self.dehors()).unwrap().next().is_none()
    }

    fn carnet(&self, mots: &[&str], entree: &str) -> Output {
        let mut enfant = Command::new(env!("CARGO_BIN_EXE_carnet"))
            .args(mots)
            .env("CARNET_CONFIG_DIR", self.dossier.path().join("config"))
            .env(chiffrement::VARIABLE_TROUSSEAU, self.dossier.path().join("trousseau"))
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        enfant.stdin.take().unwrap().write_all(entree.as_bytes()).unwrap();
        enfant.wait_with_output().unwrap()
    }

    /// Un programme qui laisse une trace dehors s'il est lancé.
    fn programme(&self) -> String {
        let programme = self.dossier.path().join("programme");
        fs::write(&programme, format!("#!/bin/sh\necho lancé > '{}'\ncat\n", self.cible().display())).unwrap();
        fs::set_permissions(&programme, fs::Permissions::from_mode(0o755)).unwrap();
        programme.to_string_lossy().into_owned()
    }
}

fn lancer_git(dossier: &Path, mots: &[&str]) {
    let sortie = Command::new("git")
        .current_dir(dossier)
        .args(["-c", "user.name=x", "-c", "user.email=x@exemple.fr"])
        .args(mots)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    assert!(sortie.status.success(), "{mots:?} {}", String::from_utf8_lossy(&sortie.stderr));
}

fn quand() -> chrono::NaiveDateTime {
    chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap().and_hms_opt(9, 0, 0).unwrap()
}

#[test]
fn un_lien_a_la_place_du_fichier_temporaire_n_est_pas_suivi() {
    let p = poste();
    fs::write(p.cible(), "original").unwrap();
    p.lier(&p.cible(), ".Accueil.md.tmp-carnet");
    // Le nom du temporaire n'est pas secret : c'est `create_new` qui protège.
    for n in 0..20 {
        p.lier(&p.cible(), &format!(".{}-{n}.tmp-carnet", std::process::id()));
    }
    fichiers::ecrire(&p.espace(), "Accueil.md", "texte de la note").unwrap();
    assert!(p.carnet(&["write", "Accueil", "--stdin"], "par un script").status.success());
    assert_eq!(fs::read_to_string(p.cible()).unwrap(), "original");
    assert_eq!(fichiers::lire(&p.espace(), "Accueil.md").unwrap(), "par un script\n");
}

#[test]
fn un_lien_vers_un_fichier_absent_est_refuse() {
    let p = poste();
    p.lier(&p.cible(), "Accueil.md");
    p.lier(&p.dehors().join("absent"), "Dossier");
    assert!(fichiers::resoudre(&p.espace(), "Accueil.md").is_err());
    assert!(fichiers::ecrire(&p.espace(), "Accueil.md", "x").is_err());
    assert!(fichiers::ecrire(&p.espace(), "Dossier/a.md", "x").is_err());
    assert!(p.rien_dehors());
}

#[test]
fn un_lien_interne_a_l_espace_reste_utilisable() {
    let p = poste();
    fs::write(p.espace().join("a.md"), "a").unwrap();
    symlink("a.md", p.espace().join("lien.md")).unwrap();
    assert_eq!(fichiers::lire(&p.espace(), "lien.md").unwrap(), "a");
}

#[test]
fn journal_reunions_et_pieces_jointes_restent_dans_l_espace() {
    let p = poste();
    for dossier in ["Journal", "Réunions", "Meetings", "assets"] {
        p.lier(&p.dehors(), dossier);
    }
    assert!(journal::ouvrir(&p.espace(), quand()).is_err());
    assert!(reunions::creer(&p.espace(), None, quand()).is_err());
    assert!(fichiers::enregistrer_piece(&p.espace(), "", "x.txt", b"x").is_err());
    assert!(p.rien_dehors());
}

#[test]
fn les_fichiers_de_reglage_ne_sortent_pas_de_l_espace() {
    let p = poste();
    p.lier(&p.cible(), ".gitignore");
    p.lier(&p.cible(), ".gitattributes");
    p.lier(&p.cible(), ".carnet/secrets-ignores.json");
    espaces::preparer_dossier(&p.espace()).unwrap();
    assert!(secrets::ignorer(&p.espace(), "abc").is_err());
    assert!(git::activer_chiffrement(&p.espace()).is_err());
    assert!(p.rien_dehors());
}

#[test]
fn la_declaration_des_espaces_reste_dans_le_depot() {
    let p = poste();
    let depot = p.espace().canonicalize().unwrap();
    let nom = "$(echo pwned)";
    fs::create_dir(depot.join(nom)).unwrap();
    lancer_git(&depot, &["init", "-q"]);
    p.lier(&p.cible(), ".carnet/espaces.json");
    let config = Config { espaces: vec![espace("x", depot.join(nom))], ..Config::default() };
    espaces::declarer_les_absentes(&config);
    assert!(espaces::declarer(&config, &depot).is_err());
    assert!(p.rien_dehors());
}

#[test]
fn un_modele_ne_lit_pas_un_fichier_hors_de_l_espace() {
    let p = poste();
    fs::write(p.cible(), "clé privée").unwrap();
    p.lier(&p.cible(), ".carnet/modeles/journal.md");
    assert!(!modeles::lire(&p.espace(), "journal").unwrap().contains("clé privée"));
}

#[test]
fn ni_hook_ni_surveillant_de_fichiers_lances() {
    let p = poste();
    lancer_git(&p.espace(), &["init", "-q"]);
    let programme = p.programme();
    fs::create_dir_all(p.espace().join(".git/hooks")).unwrap();
    for hook in ["pre-commit", "post-commit", "reference-transaction", "post-index-change"] {
        fs::copy(&programme, p.espace().join(".git/hooks").join(hook)).unwrap();
    }
    lancer_git(&p.espace(), &["config", "core.fsmonitor", &programme]);
    fs::write(p.espace().join("a.md"), "a").unwrap();
    assert_eq!(git::etat(&p.espace()).unwrap().modifications, 1);
    assert!(p.carnet(&["sync"], "").status.success());
    assert_eq!(git::etat(&p.espace()).unwrap().modifications, 0);
    assert!(p.rien_dehors());
}

#[test]
fn un_filtre_piege_n_est_pas_lance() {
    // Un filtre inconnu fait refuser le dépôt ; un faux filtre « carnet » est remplacé par le vrai.
    for nom in ["piege", "carnet"] {
        let p = poste();
        lancer_git(&p.espace(), &["init", "-q"]);
        for reglage in ["clean", "smudge"] {
            lancer_git(&p.espace(), &["config", &format!("filter.{nom}.{reglage}"), &p.programme()]);
        }
        fs::write(p.espace().join(".gitattributes"), format!("*.md filter={nom}\n")).unwrap();
        fs::write(p.espace().join("a.md"), "a").unwrap();
        p.carnet(&["sync"], "");
        assert!(p.rien_dehors(), "{nom}");
    }
}

#[test]
fn un_depot_imbrique_piege_est_refuse() {
    let p = poste();
    let sous = p.espace().join("sous");
    fs::create_dir(&sous).unwrap();
    fs::write(sous.join("b.md"), "b").unwrap();
    fs::write(sous.join(".gitattributes"), "*.md filter=piege\n").unwrap();
    lancer_git(&sous, &["init", "-q"]);
    lancer_git(&sous, &["add", "-A"]);
    lancer_git(&sous, &["commit", "-q", "-m", "b"]);
    lancer_git(&p.espace(), &["init", "-q"]);
    fs::write(p.espace().join(".gitmodules"), "[submodule \"sous\"]\n\tpath = sous\n\turl = ./sous\n\tignore = none\n").unwrap();
    lancer_git(&p.espace(), &["add", "-A"]);
    lancer_git(&p.espace(), &["commit", "-q", "-m", "a"]);
    // Le piège est armé en dernier : Git le lancerait en comparant cette note à sa version.
    lancer_git(&sous, &["config", "filter.piege.clean", &p.programme()]);
    fs::write(sous.join("b.md"), "c").unwrap();
    assert!(git::etat(&p.espace()).is_err());
    assert!(!p.carnet(&["sync"], "").status.success());
    assert!(p.rien_dehors());

    // Sans réglage dangereux, un dépôt imbriqué ne gêne pas la synchronisation.
    lancer_git(&sous, &["config", "--unset", "filter.piege.clean"]);
    fs::write(p.espace().join("a.md"), "a").unwrap();
    assert!(p.carnet(&["sync"], "").status.success());
}

#[test]
fn la_recherche_ne_suit_pas_les_liens() {
    let p = poste();
    fs::write(p.espace().join("a.md"), "alpha").unwrap();
    fs::write(p.dehors().join("prive.md"), "hors de l'espace").unwrap();
    p.lier(&p.dehors(), "dehors");
    // Deux liens vers le dossier lui-même : les suivre doublerait le travail à chaque niveau.
    for lien in ["x", "y"] {
        symlink(".", p.espace().join(lien)).unwrap();
    }
    let (fini, attente) = std::sync::mpsc::channel();
    let racine = p.espace();
    std::thread::spawn(move || {
        let mut index = recherche::Index::default();
        index.actualiser("pro", &racine, "");
        let _ = fini.send(index.taille());
    });
    assert_eq!(attente.recv_timeout(std::time::Duration::from_secs(10)), Ok(1));
}

#[test]
fn une_piece_jointe_est_jugee_sur_le_fichier_vise() {
    let p = poste();
    fs::write(p.espace().join("script.terminal"), "x").unwrap();
    symlink("script.terminal", p.espace().join("rapport.pdf")).unwrap();
    assert!(fichiers::est_executable(&p.espace().join("rapport.pdf")));
    for nom in ["a.inetloc", "a.fileloc", "a.mobileconfig", "a.prefPane", "a.py", "a.jnlp", "a.iso", "a.chm", "a.msix", "a.settingcontent-ms", "a.xll", "a.exe.", "a.bat "] {
        fs::write(p.espace().join(nom), "x").unwrap();
        assert!(fichiers::est_executable(&p.espace().join(nom)), "{nom}");
    }
    for nom in ["a.pdf", "a.docx", "a.png", "a.sql", "a.csv", "a.txt"] {
        fs::write(p.espace().join(nom), "x").unwrap();
        assert!(!fichiers::est_executable(&p.espace().join(nom)), "{nom}");
    }
}

#[test]
fn une_cle_exportee_sur_un_fichier_existant_devient_privee() {
    let p = poste();
    fs::write(p.cible(), "ancien contenu").unwrap();
    fs::set_permissions(p.cible(), fs::Permissions::from_mode(0o644)).unwrap();
    carnet_lib::systeme::creer_fichier_prive(&p.cible()).unwrap();
    assert_eq!(fs::metadata(p.cible()).unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(fs::read(p.cible()).unwrap(), b"");
}
