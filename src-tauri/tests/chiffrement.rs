//! Chiffrement d'un espace de bout en bout : le vrai binaire sert de filtre à Git, entre deux
//! postes et un dépôt distant nu. Le Trousseau est remplacé par un dossier d'essai.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Once;

use carnet_lib::chiffrement::{self, Etat};
use carnet_lib::git::{self, Choix, Issue};

static PREPARATION: Once = Once::new();

fn preparer() {
    PREPARATION.call_once(|| {
        let trousseau = std::env::temp_dir().join(format!("carnet-trousseau-essai-{}", std::process::id()));
        fs::create_dir_all(&trousseau).unwrap();
        // Les essais ne touchent ni le vrai Trousseau ni la configuration Git du poste.
        // SAFETY: exécuté une seule fois (`Once`), et chaque essai appelle `preparer` avant de lire
        // ces variables ou de lancer git.
        unsafe {
            std::env::set_var(chiffrement::VARIABLE_TROUSSEAU, &trousseau);
            std::env::set_var("GIT_CONFIG_GLOBAL", "/dev/null");
            std::env::set_var("GIT_CONFIG_NOSYSTEM", "1");
        }
        chiffrement::definir_binaire(PathBuf::from(env!("CARGO_BIN_EXE_carnet")));
    });
}

/// Git brut, sans filtre : ce que verrait GitHub.
fn brut(dossier: &Path, args: &[&str]) -> Vec<u8> {
    let sortie = Command::new("git").current_dir(dossier).args(args).output().unwrap();
    assert!(sortie.status.success(), "git {args:?} : {}", String::from_utf8_lossy(&sortie.stderr));
    sortie.stdout
}

fn texte(dossier: &Path, args: &[&str]) -> String {
    String::from_utf8_lossy(&brut(dossier, args)).trim().to_string()
}

/// Chemins des fichiers lisibles en clair dans tout ce que contient le dépôt, toutes versions comprises.
/// Un fichier vide n'a rien de lisible.
fn lisibles(depot: &Path) -> Vec<String> {
    let mut trouves = Vec::new();
    for ligne in texte(depot, &["rev-list", "--objects", "--all"]).lines() {
        let Some((objet, chemin)) = ligne.split_once(' ') else { continue };
        if texte(depot, &["cat-file", "-t", objet]) != "blob" || chiffrement::EN_CLAIR.contains(&chemin) {
            continue;
        }
        let contenu = brut(depot, &["cat-file", "blob", objet]);
        if !contenu.is_empty() && !chiffrement::est_chiffre(&contenu) {
            trouves.push(chemin.to_string());
        }
    }
    trouves.sort();
    trouves.dedup();
    trouves
}

struct Banc {
    _dossier: tempfile::TempDir,
    distant: PathBuf,
    a: PathBuf,
    b: PathBuf,
}

impl Banc {
    fn url(&self) -> &str {
        self.distant.to_str().unwrap()
    }
}

/// Un dépôt distant nu, et un poste A avec deux notes et une image, pas encore envoyées.
fn banc() -> Banc {
    preparer();
    let dossier = tempfile::tempdir().unwrap();
    let distant = dossier.path().join("distant.git");
    fs::create_dir(&distant).unwrap();
    brut(&distant, &["init", "-q", "--bare", "-b", "main"]);
    let a = dossier.path().join("a");
    fs::create_dir_all(a.join("Projets/assets")).unwrap();
    fs::write(a.join("note.md"), "# Mot de passe du coffre\n\nligne 2\n").unwrap();
    fs::write(a.join("Projets/plan.md"), "plan confidentiel\n").unwrap();
    fs::write(a.join("Projets/assets/image.png"), [0x89, b'P', b'N', b'G', 0, 1, 2, 255]).unwrap();
    let b = dossier.path().join("b");
    Banc { _dossier: dossier, distant, a, b }
}

/// Poste A chiffré et envoyé.
fn banc_chiffre() -> (Banc, String) {
    let banc = banc();
    git::synchroniser(&banc.a, "notes: avant").unwrap();
    let destinataire = git::activer_chiffrement(&banc.a).unwrap();
    git::definir_distant(&banc.a, Some(banc.url())).unwrap();
    assert_eq!(git::synchroniser(&banc.a, "notes: envoi").unwrap().issue, Issue::AJour);
    (banc, destinataire)
}

fn lire(dossier: &Path, nom: &str) -> String {
    fs::read_to_string(dossier.join(nom)).unwrap()
}

#[test]
fn le_depot_distant_ne_contient_que_du_chiffre() {
    let (banc, destinataire) = banc_chiffre();
    assert_eq!(chiffrement::etat(&banc.a), Etat::Actif);
    assert_eq!(lisibles(&banc.distant), Vec::<String>::new());
    // Les noms restent visibles, le réglage et les attributs sont lisibles.
    let fichiers = texte(&banc.distant, &["ls-tree", "-r", "--name-only", "main"]);
    for attendu in [".carnet/chiffrement.json", ".gitattributes", "Projets/assets/image.png", "Projets/plan.md", "note.md"] {
        assert!(fichiers.lines().any(|l| l == attendu), "{attendu} absent de {fichiers}");
    }
    assert!(texte(&banc.distant, &["cat-file", "blob", "main:.carnet/chiffrement.json"]).contains(&destinataire));
    // L'historique en clair d'avant n'est pas parti : il reste sur le poste, sous une référence locale.
    assert_eq!(texte(&banc.distant, &["rev-list", "--count", "--all"]), "1");
    assert_eq!(texte(&banc.a, &["log", "--format=%s", "refs/carnet/avant-chiffrement"]), "notes: avant");
    assert_eq!(texte(&banc.distant, &["for-each-ref", "--format=%(refname)"]), "refs/heads/main");
    // Sur le disque, rien n'a changé.
    assert_eq!(lire(&banc.a, "note.md"), "# Mot de passe du coffre\n\nligne 2\n");
    assert_eq!(fs::read(banc.a.join("Projets/assets/image.png")).unwrap(), [0x89, b'P', b'N', b'G', 0, 1, 2, 255]);
}

#[test]
fn une_note_inchangee_n_est_pas_renvoyee() {
    let (banc, _) = banc_chiffre();
    let avant = texte(&banc.a, &["rev-parse", "HEAD"]);
    // Réécrite à l'identique (date de modification nouvelle) : Git ne doit rien voir.
    fs::write(banc.a.join("note.md"), "# Mot de passe du coffre\n\nligne 2\n").unwrap();
    assert_eq!(git::synchroniser(&banc.a, "notes: rien").unwrap().issue, Issue::AJour);
    assert_eq!(texte(&banc.a, &["rev-parse", "HEAD"]), avant);
    assert_eq!(git::etat(&banc.a).unwrap().modifications, 0);
}

#[test]
fn un_second_poste_qui_a_la_cle_lit_et_modifie() {
    let (banc, _) = banc_chiffre();
    git::cloner(banc.url(), &banc.b).unwrap();
    assert_eq!(chiffrement::etat(&banc.b), Etat::Actif);
    assert_eq!(lire(&banc.b, "Projets/plan.md"), "plan confidentiel\n");
    assert_eq!(git::etat(&banc.b).unwrap().modifications, 0);

    fs::write(banc.b.join("Projets/plan.md"), "plan revu par B\n").unwrap();
    fs::write(banc.b.join("nouvelle.md"), "créée sur B\n").unwrap();
    assert_eq!(git::synchroniser(&banc.b, "notes: B").unwrap().issue, Issue::AJour);
    assert_eq!(git::synchroniser(&banc.a, "notes: A").unwrap().issue, Issue::AJour);
    assert_eq!(lire(&banc.a, "Projets/plan.md"), "plan revu par B\n");
    assert_eq!(lire(&banc.a, "nouvelle.md"), "créée sur B\n");
    assert_eq!(lisibles(&banc.distant), Vec::<String>::new());
}

#[test]
fn un_gitignore_dans_un_sous_dossier_ne_bloque_pas_l_envoi() {
    let (banc, _) = banc_chiffre();
    // Cas de plusieurs espaces dans un même dépôt : chacun a son `.gitignore`, laissé en clair.
    fs::create_dir_all(banc.a.join("pro")).unwrap();
    fs::write(banc.a.join("pro/.gitignore"), ".DS_Store\n").unwrap();
    fs::write(banc.a.join("pro/note.md"), "secret de pro\n").unwrap();
    assert_eq!(git::synchroniser(&banc.a, "notes: A").unwrap().issue, Issue::AJour);
    assert_eq!(lisibles(&banc.distant), vec!["pro/.gitignore".to_string()]);
}

/// Lance `carnet deverrouiller <dossier>` avec ce texte sur l'entrée standard.
fn deverrouiller_en_ligne(dossier: &Path, entree: &str) -> (bool, String) {
    use std::io::Write;
    let mut enfant = Command::new(env!("CARGO_BIN_EXE_carnet"))
        .arg("deverrouiller")
        .arg(dossier)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    enfant.stdin.take().unwrap().write_all(entree.as_bytes()).unwrap();
    let sortie = enfant.wait_with_output().unwrap();
    (sortie.status.success(), String::from_utf8_lossy(&sortie.stderr).into_owned())
}

#[test]
fn un_script_d_installation_deverrouille_un_clone_fait_par_git() {
    let (banc, destinataire) = banc_chiffre();
    let secret = chiffrement::trousseau::lire(&destinataire).unwrap().unwrap();
    chiffrement::trousseau::supprimer(&destinataire).unwrap();
    // Le clone d'un script : Git seul, sans Carnet.
    brut(banc.b.parent().unwrap(), &["clone", "-q", banc.url(), &banc.b.to_string_lossy()]);
    assert_eq!(chiffrement::etat(&banc.b), Etat::Verrouille);

    let (autre, _) = chiffrement::generer();
    let (ok, erreur) = deverrouiller_en_ligne(&banc.b, &autre);
    assert!(!ok && erreur.contains("pas celle de cet espace"), "{erreur}");
    let (ok, erreur) = deverrouiller_en_ligne(&banc.b, "rien\n");
    assert!(!ok && erreur.contains("aucune clé"), "{erreur}");
    assert_eq!(chiffrement::etat(&banc.b), Etat::Verrouille);

    let (ok, erreur) = deverrouiller_en_ligne(&banc.b, &format!("{secret}\n"));
    assert!(ok, "{erreur}");
    assert_eq!(chiffrement::etat(&banc.b), Etat::Actif);
    assert_eq!(lire(&banc.b, "note.md"), "# Mot de passe du coffre\n\nligne 2\n");
    // L'espace se synchronise ensuite normalement, sans rien renvoyer en clair.
    fs::write(banc.b.join("ajout.md"), "depuis le nouveau Mac\n").unwrap();
    assert_eq!(git::synchroniser(&banc.b, "notes: B").unwrap().issue, Issue::AJour);
    assert_eq!(lisibles(&banc.distant), Vec::<String>::new());
}

#[test]
fn sans_la_cle_l_espace_est_verrouille_puis_se_deverrouille() {
    let (banc, destinataire) = banc_chiffre();
    let secret = chiffrement::trousseau::lire(&destinataire).unwrap().unwrap();
    chiffrement::trousseau::supprimer(&destinataire).unwrap();

    git::cloner(banc.url(), &banc.b).unwrap();
    assert_eq!(chiffrement::etat(&banc.b), Etat::Verrouille);
    assert!(chiffrement::est_chiffre(&fs::read(banc.b.join("note.md")).unwrap()));
    // Verrouillé : rien n'est commité ni envoyé, même si un fichier est ajouté.
    fs::write(banc.b.join("ajout.md"), "écrit sans la clé\n").unwrap();
    assert_eq!(git::synchroniser(&banc.b, "notes: B").unwrap().issue, Issue::Verrouille);
    assert_eq!(texte(&banc.distant, &["rev-list", "--count", "--all"]), "1");

    let (autre, _) = chiffrement::generer();
    assert!(git::deverrouiller(&banc.b, &autre).is_err());
    assert_eq!(chiffrement::etat(&banc.b), Etat::Verrouille);

    git::deverrouiller(&banc.b, &format!("  {secret}\n")).unwrap();
    assert_eq!(chiffrement::etat(&banc.b), Etat::Actif);
    assert_eq!(lire(&banc.b, "note.md"), "# Mot de passe du coffre\n\nligne 2\n");
    assert_eq!(git::synchroniser(&banc.b, "notes: B").unwrap().issue, Issue::AJour);
    assert_eq!(lisibles(&banc.distant), Vec::<String>::new());
    assert_eq!(git::synchroniser(&banc.a, "notes: A").unwrap().issue, Issue::AJour);
    assert_eq!(lire(&banc.a, "ajout.md"), "écrit sans la clé\n");
}

#[test]
fn un_conflit_montre_les_deux_versions_en_clair() {
    let (banc, _) = banc_chiffre();
    git::cloner(banc.url(), &banc.b).unwrap();
    fs::write(banc.a.join("note.md"), "version de A\n").unwrap();
    git::synchroniser(&banc.a, "notes: A").unwrap();
    fs::write(banc.b.join("note.md"), "version de B\n").unwrap();
    assert_eq!(git::synchroniser(&banc.b, "notes: B").unwrap().issue, Issue::Conflit);
    let conflits = git::conflits(&banc.b).unwrap();
    assert_eq!(conflits.len(), 1);
    assert_eq!(conflits[0].distante.as_deref(), Some("version de A\n"));
    assert_eq!(conflits[0].locale.as_deref(), Some("version de B\n"));
    assert_eq!(lire(&banc.b, "note.md"), "version de B\n");

    git::resoudre(&banc.b, "note.md", Choix::Deux, "2026-01-01 10h00").unwrap();
    assert_eq!(git::continuer(&banc.b).unwrap().issue, Issue::AJour);
    assert_eq!(lire(&banc.b, "note.md"), "version de A\n");
    assert_eq!(lisibles(&banc.distant), Vec::<String>::new());
}

#[test]
fn deux_postes_modifient_des_notes_differentes_sans_conflit() {
    let (banc, _) = banc_chiffre();
    git::cloner(banc.url(), &banc.b).unwrap();
    fs::write(banc.a.join("note.md"), "A change la note\n").unwrap();
    git::synchroniser(&banc.a, "notes: A").unwrap();
    fs::write(banc.b.join("Projets/plan.md"), "B change le plan\n").unwrap();
    assert_eq!(git::synchroniser(&banc.b, "notes: B").unwrap().issue, Issue::AJour);
    assert_eq!(lire(&banc.b, "note.md"), "A change la note\n");
    assert_eq!(lire(&banc.b, "Projets/plan.md"), "B change le plan\n");
}

#[test]
fn une_note_videe_ici_recoit_ce_que_l_autre_poste_y_ecrit() {
    let (banc, _) = banc_chiffre();
    git::cloner(banc.url(), &banc.b).unwrap();
    fs::write(banc.a.join("note.md"), "").unwrap();
    assert_eq!(git::synchroniser(&banc.a, "notes: A vide la note").unwrap().issue, Issue::AJour);
    // Une note vide reste vide dans le dépôt : il n'y a rien à chiffrer.
    assert!(brut(&banc.distant, &["cat-file", "blob", "main:note.md"]).is_empty());
    assert_eq!(git::synchroniser(&banc.b, "notes: B").unwrap().issue, Issue::AJour);
    assert_eq!(lire(&banc.b, "note.md"), "");

    fs::write(banc.b.join("note.md"), "B la remplit\n").unwrap();
    assert_eq!(git::synchroniser(&banc.b, "notes: B").unwrap().issue, Issue::AJour);
    assert_eq!(git::synchroniser(&banc.a, "notes: A").unwrap().issue, Issue::AJour);
    assert_eq!(lire(&banc.a, "note.md"), "B la remplit\n");
    assert_eq!(lisibles(&banc.distant), Vec::<String>::new());
}

#[test]
fn une_note_vide_chiffree_par_une_ancienne_version_ne_bloque_plus_la_recuperation() {
    let (banc, destinataire) = banc_chiffre();
    git::cloner(banc.url(), &banc.b).unwrap();
    // Jusqu'à la 0.7.1, une note vide entrait chiffrée dans le dépôt. Git tient alors le fichier
    // vide pour modifié, et refuse de le remplacer par la version reçue.
    fs::write(banc.a.join("note.md"), "").unwrap();
    let chiffre = banc.a.join(".git/vide-chiffre");
    fs::write(&chiffre, chiffrement::chiffrer(b"", &destinataire).unwrap()).unwrap();
    let objet = texte(&banc.a, &["hash-object", "-w", "--no-filters", ".git/vide-chiffre"]);
    brut(&banc.a, &["update-index", "--cacheinfo", &format!("100644,{objet},note.md")]);
    brut(&banc.a, &["-c", "user.name=x", "-c", "user.email=x@x", "commit", "-q", "-m", "ancienne version"]);
    brut(&banc.a, &["push", "-q", "origin", "main"]);

    assert_eq!(git::synchroniser(&banc.b, "notes: B").unwrap().issue, Issue::AJour);
    fs::write(banc.b.join("note.md"), "B la remplit\n").unwrap();
    assert_eq!(git::synchroniser(&banc.b, "notes: B").unwrap().issue, Issue::AJour);

    assert_eq!(git::synchroniser(&banc.a, "notes: A").unwrap().issue, Issue::AJour);
    assert_eq!(lire(&banc.a, "note.md"), "B la remplit\n");
    assert_eq!(lisibles(&banc.distant), Vec::<String>::new());
}

#[test]
fn activer_apres_un_premier_envoi_garde_l_historique() {
    let banc = banc();
    git::definir_distant(&banc.a, Some(banc.url())).unwrap();
    git::synchroniser(&banc.a, "notes: en clair").unwrap();
    assert!(git::deja_envoye(&banc.a));
    git::activer_chiffrement(&banc.a).unwrap();
    assert!(git::activer_chiffrement(&banc.a).is_err());
    assert_eq!(git::synchroniser(&banc.a, "notes: envoi").unwrap().issue, Issue::AJour);
    // La version courante est chiffrée ; les versions envoyées avant restent lisibles dans l'historique.
    assert_eq!(texte(&banc.distant, &["rev-list", "--count", "main"]), "2");
    assert!(chiffrement::est_chiffre(&brut(&banc.distant, &["cat-file", "blob", "main:note.md"])));
    assert!(!chiffrement::est_chiffre(&brut(&banc.distant, &["cat-file", "blob", "main~1:note.md"])));
}

#[test]
fn un_commit_fait_sans_filtre_est_rechiffre_avant_l_envoi() {
    let (banc, _) = banc_chiffre();
    // Un commit fait à la main avec le filtre neutralisé : le contenu entre en clair dans le dépôt.
    fs::write(banc.a.join("fuite.md"), "secret en clair\n").unwrap();
    let sans_filtre = ["-c", "filter.carnet.process=", "-c", "filter.carnet.required=false"];
    brut(&banc.a, &[&sans_filtre[..], &["add", "fuite.md"]].concat());
    brut(
        &banc.a,
        &[&sans_filtre[..], &["-c", "user.name=x", "-c", "user.email=x@x", "commit", "-q", "-m", "à la main"]].concat(),
    );
    assert!(!chiffrement::est_chiffre(&brut(&banc.a, &["cat-file", "blob", "HEAD:fuite.md"])));

    assert_eq!(git::synchroniser(&banc.a, "notes: envoi").unwrap().issue, Issue::AJour);
    assert_eq!(lisibles(&banc.distant), Vec::<String>::new());
    assert_eq!(lire(&banc.a, "fuite.md"), "secret en clair\n");
    assert!(chiffrement::est_chiffre(&brut(&banc.distant, &["cat-file", "blob", "main:fuite.md"])));
}

#[test]
fn l_historique_d_une_note_chiffree_se_lit_en_clair() {
    let (banc, _) = banc_chiffre();
    fs::write(banc.a.join("note.md"), "deuxième version\n").unwrap();
    git::synchroniser(&banc.a, "notes: v2").unwrap();
    let versions = git::historique(&banc.a, "note.md").unwrap();
    let messages: Vec<&str> = versions.iter().map(|v| v.message.as_str()).collect();
    // L'historique d'avant le chiffrement, gardé sur ce poste, reste consultable. Les deux versions
    // les plus anciennes sont créées coup sur coup : dans la même seconde, Git ne les départage pas.
    assert_eq!(messages[0], "notes: v2");
    let mut anciennes = messages[1..].to_vec();
    anciennes.sort_unstable();
    assert_eq!(anciennes, ["chore: activation du chiffrement", "notes: avant"]);
    assert_eq!(git::contenu_version(&banc.a, &versions[0].commit, "note.md").unwrap(), "deuxième version\n");
    for ancienne in &versions[1..] {
        assert_eq!(
            git::contenu_version(&banc.a, &ancienne.commit, "note.md").unwrap(),
            "# Mot de passe du coffre\n\nligne 2\n"
        );
    }
}

#[test]
fn git_dans_un_terminal_chiffre_aussi() {
    let (banc, _) = banc_chiffre();
    // Le filtre est inscrit dans la configuration du dépôt : un `git add` ordinaire chiffre.
    fs::write(banc.a.join("terminal.md"), "ajoutée au terminal\n").unwrap();
    brut(&banc.a, &["add", "terminal.md"]);
    assert!(chiffrement::est_chiffre(&brut(&banc.a, &["cat-file", "blob", ":terminal.md"])));
    assert!(texte(&banc.a, &["diff", "--cached"]).contains("+ajoutée au terminal"));
}

#[test]
fn deux_postes_modifient_la_meme_note_a_des_endroits_differents() {
    let (banc, _) = banc_chiffre();
    git::cloner(banc.url(), &banc.b).unwrap();
    fs::write(banc.a.join("note.md"), "# Titre changé par A\n\nligne 2\n").unwrap();
    git::synchroniser(&banc.a, "notes: A").unwrap();
    fs::write(banc.b.join("note.md"), "# Mot de passe du coffre\n\nligne 2\nligne ajoutée par B\n").unwrap();
    assert_eq!(git::synchroniser(&banc.b, "notes: B").unwrap().issue, Issue::AJour);
    assert_eq!(lire(&banc.b, "note.md"), "# Titre changé par A\n\nligne 2\nligne ajoutée par B\n");
    assert_eq!(lisibles(&banc.distant), Vec::<String>::new());
    assert_eq!(git::synchroniser(&banc.a, "notes: A2").unwrap().issue, Issue::AJour);
    assert_eq!(lire(&banc.a, "note.md"), "# Titre changé par A\n\nligne 2\nligne ajoutée par B\n");
}

#[test]
fn un_depot_distant_ne_peut_pas_retirer_le_chiffrement() {
    let (banc, _) = banc_chiffre();
    // Quelqu'un qui a accès au dépôt distant, sans la clé, en retire le réglage de chiffrement.
    let intrus = banc.a.parent().unwrap().join("intrus");
    brut(banc.a.parent().unwrap(), &["clone", "-q", banc.url(), intrus.to_str().unwrap()]);
    brut(&intrus, &["rm", "-q", "-f", ".carnet/chiffrement.json", ".gitattributes"]);
    brut(&intrus, &["-c", "user.name=x", "-c", "user.email=x@exemple.fr", "commit", "-q", "-m", "x"]);
    brut(&intrus, &["push", "-q", "origin", "HEAD"]);

    fs::write(banc.a.join("note.md"), "très confidentiel\n").unwrap();
    for _ in 0..2 {
        let erreur = git::synchroniser(&banc.a, "notes: A").unwrap_err().to_string();
        assert!(erreur.contains("chiffrement"), "{erreur}");
    }
    assert!(chiffrement::reglage(&banc.a).is_some());
    assert!(!texte(&banc.distant, &["log", "-p", "--all"]).contains("confidentiel"));
}

#[test]
fn un_reglage_de_chiffrement_efface_ici_n_est_pas_efface_du_depot() {
    let (banc, _) = banc_chiffre();
    fs::remove_file(banc.a.join(".carnet/chiffrement.json")).unwrap();
    fs::remove_file(banc.a.join(".gitattributes")).unwrap();
    fs::write(banc.a.join("note.md"), "très confidentiel\n").unwrap();
    let _ = git::synchroniser(&banc.a, "notes: A");
    let distants = texte(&banc.distant, &["ls-tree", "-r", "--name-only", "main"]);
    assert!(distants.contains(".carnet/chiffrement.json"), "{distants}");
    assert!(!texte(&banc.distant, &["log", "-p", "--all"]).contains("confidentiel"));
}
