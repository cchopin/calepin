//! Cas hors des sentiers battus : noms inhabituels, fichiers illisibles, réglages abîmés,
//! dépôt Git laissé dans un état inattendu. Rien ne doit paniquer ni écraser des données.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use carnet_lib::{
    actions, config, espaces, favoris, fichiers, git, journal, liens, modeles, recherche, secrets,
};

fn espace() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir_all(d.path().join("Projets")).unwrap();
    fs::write(d.path().join("Plan.md"), "# Plan\n").unwrap();
    d
}

// --- Fichiers ---

#[test]
fn une_note_illisible_est_une_erreur_claire_et_reste_intacte() {
    let d = espace();
    let octets = [b'a', 0xff, 0xfe, b'\n'];
    fs::write(d.path().join("binaire.md"), octets).unwrap();
    let erreur = fichiers::lire(d.path(), "binaire.md")
        .unwrap_err()
        .to_string();
    assert!(erreur.contains("UTF-8"), "{erreur}");
    assert!(!erreur.contains("stream"), "{erreur}");
    assert_eq!(fs::read(d.path().join("binaire.md")).unwrap(), octets);
    // L'index et les actions passent la note sans s'arrêter.
    let mut index = recherche::Index::default();
    index.indexer_espace("e", d.path());
    assert!(actions::lister(d.path()).is_ok());
}

#[test]
fn les_fins_de_ligne_et_la_marque_d_ordre_sont_gardees() {
    let d = espace();
    let texte = "\u{feff}# Titre\r\n\r\n- [ ] action (2026-12-09)\r\n";
    fichiers::ecrire(d.path(), "win.md", texte).unwrap();
    assert_eq!(fichiers::lire(d.path(), "win.md").unwrap(), texte);
    let trouvees = actions::extraire("win.md", texte);
    assert_eq!(trouvees.len(), 1);
    assert_eq!(trouvees[0].texte, "action");
    assert_eq!(trouvees[0].echeance.as_deref(), Some("2026-12-09"));
}

#[test]
fn les_noms_inhabituels_sont_acceptes_ou_refuses_proprement() {
    let d = espace();
    assert_eq!(
        fichiers::creer_note(d.path(), "", "Réunion 🚀 & co (v2)").unwrap(),
        "Réunion 🚀 & co (v2).md"
    );
    for refuse in ["", "   ", "a/b", "..", ".cache", "a:b", "a\0b"] {
        assert!(
            fichiers::creer_note(d.path(), "", refuse).is_err(),
            "{refuse:?}"
        );
        assert!(
            fichiers::renommer(d.path(), "Plan.md", refuse).is_err(),
            "{refuse:?}"
        );
    }
    // Un nom trop long pour le système : une erreur, pas un fichier tronqué.
    let long = "x".repeat(300);
    let erreur = fichiers::creer_note(d.path(), "", &long)
        .unwrap_err()
        .to_string();
    assert!(erreur.contains("trop long"), "{erreur}");
    assert!(fichiers::renommer(d.path(), "Plan.md", &long)
        .unwrap_err()
        .to_string()
        .contains("trop long"));
}

#[test]
fn deux_ecritures_du_meme_nom_accentue_ne_s_ecrasent_pas() {
    let d = espace();
    let compose = fichiers::creer_note(d.path(), "", "Café").unwrap();
    fichiers::ecrire(d.path(), &compose, "première").unwrap();
    // « é » décomposé : le même nom pour macOS.
    let decompose = fichiers::creer_note(d.path(), "", "Cafe\u{301}").unwrap();
    assert_ne!(compose, decompose);
    assert_eq!(fichiers::lire(d.path(), &compose).unwrap(), "première");
    assert!(fichiers::renommer(d.path(), &decompose, "Café").is_err());
}

#[test]
fn renommer_avec_l_extension_tapee_ne_la_double_pas() {
    let d = espace();
    assert_eq!(
        fichiers::renommer(d.path(), "Plan.md", "Projet.md").unwrap(),
        "Projet.md"
    );
    assert_eq!(
        fichiers::renommer(d.path(), "Projet.md", "Projet.MD").unwrap(),
        "Projet.MD"
    );
    assert!(fichiers::renommer(d.path(), "absente.md", "x").is_err());
    assert!(fichiers::supprimer(d.path(), "absente.md").is_err());
}

#[test]
fn un_dossier_ne_se_deplace_pas_dans_lui_meme_ni_sur_un_homonyme() {
    let d = espace();
    fs::create_dir_all(d.path().join("Projets/Sous")).unwrap();
    fs::create_dir_all(d.path().join("Archives/Projets")).unwrap();
    fs::write(d.path().join("Archives/Projets/garde.md"), "x").unwrap();
    assert!(fichiers::deplacer(d.path(), "Projets", "Projets/Sous").is_err());
    assert!(fichiers::deplacer(d.path(), "Projets", "Projets").is_err());
    assert!(fichiers::deplacer(d.path(), "Projets", "Archives").is_err());
    assert_eq!(
        fs::read_to_string(d.path().join("Archives/Projets/garde.md")).unwrap(),
        "x"
    );
    assert!(fichiers::deplacer(d.path(), "", "Archives").is_err());
}

#[cfg(unix)]
#[test]
fn un_fichier_en_lecture_seule_donne_une_erreur_sans_fichier_temporaire() {
    use std::os::unix::fs::PermissionsExt;
    let d = espace();
    let dossier = d.path().join("Projets");
    fs::write(dossier.join("a.md"), "avant").unwrap();
    fs::set_permissions(&dossier, fs::Permissions::from_mode(0o555)).unwrap();
    let resultat = fichiers::ecrire(d.path(), "Projets/a.md", "après");
    fs::set_permissions(&dossier, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(resultat.is_err());
    assert_eq!(fs::read_to_string(dossier.join("a.md")).unwrap(), "avant");
    assert_eq!(fs::read_dir(&dossier).unwrap().count(), 1);
}

// --- Liens, actions, secrets, recherche ---

#[test]
fn les_liens_mal_formes_ne_cassent_rien() {
    let texte = "[[ouvert\n[[]] [[ | ]] [[a]]] [[[b]] [[c|d|e]] [[#ancre]] [[x:]] [[:y]]\r\n```\n[[code]]\n```\n";
    let cibles: Vec<String> = liens::extraire(texte)
        .into_iter()
        .map(|l| l.cible)
        .collect();
    assert!(
        cibles.contains(&"a".to_string()) && !cibles.contains(&"code".to_string()),
        "{cibles:?}"
    );
    assert_eq!(liens::reecrire(texte, |_| None), None);
    let recrit = liens::reecrire(texte, |c| (c == "a").then(|| "z".to_string())).unwrap();
    assert!(recrit.contains("[[z]]]") && recrit.contains("\r\n") && recrit.contains("[[code]]"));
    for cible in ["", "/", "///", "..", "a//b", "../x", "\u{0}"] {
        let _ = liens::resoudre(cible, "n.md", ["a.md", "b/c.md"]);
    }
    assert_eq!(
        liens::separer_espace("Réunion 10:30"),
        Some(("Réunion 10", "30"))
    );
    assert_eq!(liens::separer_espace("a/b:c"), None);
}

#[test]
fn les_actions_ignorent_les_dates_impossibles() {
    let texte = "- [ ] bissextile (2026-02-30)\n- [ ] treize (2026-13-01)\n\t- [ ] tabulée (2026-12-09)\n- [ ]\n- [ ] \n-[ ] collée\n";
    let trouvees = actions::extraire("n.md", texte);
    let par_texte = |debut: &str| trouvees.iter().find(|a| a.texte.starts_with(debut));
    assert_eq!(par_texte("bissextile").unwrap().echeance, None);
    assert_eq!(par_texte("treize").unwrap().echeance, None);
    assert_eq!(
        par_texte("tabulée").unwrap().echeance.as_deref(),
        Some("2026-12-09")
    );
    assert_eq!(trouvees.len(), 3, "{trouvees:?}");
}

#[test]
fn une_ligne_enorme_ne_bloque_ni_les_secrets_ni_la_recherche() {
    let ligne = format!(
        "password = \"{}\" ghp_{}\n",
        "A1b2".repeat(300_000),
        "x".repeat(50)
    );
    let debut = Instant::now();
    let _ = secrets::analyser("gros.md", &ligne, &Default::default());
    let mut index = recherche::Index::default();
    index.definir("e", "gros.md", &ligne, 0);
    let _ = index.chercher("password ghp", None, 10);
    assert!(
        debut.elapsed() < Duration::from_secs(5),
        "{:?}",
        debut.elapsed()
    );
}

#[test]
fn la_recherche_accepte_n_importe_quelle_requete() {
    let mut index = recherche::Index::default();
    index.definir(
        "e",
        "a.md",
        "coût (total) [[lien]] 100% c++ \\d+ 🚀 naïve\n",
        0,
    );
    for requete in [
        "",
        " ",
        "(",
        "[[",
        "*",
        "\\",
        "\\d+",
        "c++",
        "100%",
        "🚀",
        "\"",
        "a\0b",
        &"x".repeat(20_000),
    ] {
        let _ = index.chercher(requete, None, 10);
        let _ = index.chercher(requete, Some("absent"), 0);
    }
    assert_eq!(index.chercher("🚀", None, 10).len(), 1);
    assert_eq!(index.chercher("NAIVE cout", None, 10).len(), 1);
    assert_eq!(index.chercher("c++", None, 10).len(), 1);
}

// --- Réglages et configuration ---

#[test]
fn des_reglages_abimes_ne_sont_pas_ecrases() {
    let d = espace();
    fs::create_dir_all(d.path().join(".carnet")).unwrap();
    let abime = "{\n<<<<<<< HEAD\n  \"favoris\": [\"Plan.md\"]\n=======\n  \"favoris\": []\n>>>>>>> autre\n}\n";
    fs::write(d.path().join(".carnet/reglages.json"), abime).unwrap();
    assert!(favoris::lister(d.path()).is_empty());
    assert!(favoris::basculer(d.path(), "Plan.md").is_err());
    assert!(favoris::suivre(d.path(), "Plan.md", "Projet.md").is_err());
    assert_eq!(
        fs::read_to_string(d.path().join(".carnet/reglages.json")).unwrap(),
        abime
    );
    // Un tableau à la place de l'objet, ou des favoris qui n'en sont pas : même prudence ou tri.
    fs::write(d.path().join(".carnet/reglages.json"), "[1, 2]").unwrap();
    assert!(favoris::basculer(d.path(), "Plan.md").is_err());
    fs::write(
        d.path().join(".carnet/reglages.json"),
        r#"{"favoris": ["Plan.md", 3, null, "../x.md", "Plan.md"]}"#,
    )
    .unwrap();
    assert_eq!(favoris::lister(d.path()), ["Plan.md"]);
}

#[test]
fn une_configuration_abimee_est_mise_de_cote() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("config.json"), "{\"espaces\": [").unwrap();
    assert!(config::charger(d.path()).is_err());
    let (config, ecartee) = config::charger_ou_ecarter(d.path());
    assert!(config.espaces.is_empty());
    let ecartee = ecartee.expect("le fichier abîmé est gardé");
    assert_eq!(fs::read_to_string(&ecartee).unwrap(), "{\"espaces\": [");
    assert!(!d.path().join("config.json").exists());
    // Une configuration saine ou absente n'écarte rien.
    assert!(config::charger_ou_ecarter(d.path()).1.is_none());
    // Champs inconnus d'une version plus récente : acceptés.
    fs::write(
        d.path().join("config.json"),
        r#"{"espaces": [], "futur": {"x": 1}}"#,
    )
    .unwrap();
    assert!(config::charger_ou_ecarter(d.path()).1.is_none());
}

#[test]
fn la_capture_garde_le_texte_tel_quel() {
    let d = espace();
    let quand = chrono::NaiveDate::from_ymd_opt(2026, 12, 9)
        .unwrap()
        .and_hms_opt(8, 0, 0)
        .unwrap();
    assert!(journal::capturer(d.path(), "   ", quand).is_err());
    journal::capturer(d.path(), "ligne 1\n---\n# titre\n- [ ] case", quand).unwrap();
    journal::capturer(d.path(), "seconde", quand).unwrap();
    let inbox = fs::read_to_string(d.path().join("Inbox.md")).unwrap();
    assert!(
        inbox.contains("ligne 1") && inbox.contains("seconde"),
        "{inbox}"
    );
    // La capture ne fabrique ni en-tête ni titre parasite dans la boîte de réception.
    assert!(
        !inbox.lines().any(|l| l == "---" || l == "# titre"),
        "{inbox}"
    );
}

// --- Git ---

fn depot() -> tempfile::TempDir {
    let d = espace();
    git::initialiser(d.path()).unwrap();
    git::synchroniser(d.path(), "notes: initial").unwrap();
    d
}

fn git_brut(racine: &Path, args: &[&str]) -> String {
    let sortie = std::process::Command::new("git")
        .current_dir(racine)
        .args(args)
        .output()
        .unwrap();
    String::from_utf8_lossy(&sortie.stdout).into_owned()
}

#[test]
fn un_verrou_git_oublie_est_explique() {
    let d = depot();
    fs::write(d.path().join(".git/index.lock"), "").unwrap();
    fs::write(d.path().join("Plan.md"), "# Plan modifié\n").unwrap();
    let erreur = git::synchroniser(d.path(), "notes: essai")
        .unwrap_err()
        .to_string();
    assert!(erreur.contains("verrou"), "{erreur}");
    assert_eq!(
        fs::read_to_string(d.path().join("Plan.md")).unwrap(),
        "# Plan modifié\n"
    );
    fs::remove_file(d.path().join(".git/index.lock")).unwrap();
    git::synchroniser(d.path(), "notes: essai").unwrap();
}

#[test]
fn une_tete_detachee_ne_perd_aucune_modification() {
    let d = depot();
    fs::write(d.path().join("Plan.md"), "# v2\n").unwrap();
    git::synchroniser(d.path(), "notes: v2").unwrap();
    git_brut(d.path(), &["checkout", "-q", "--detach", "HEAD~1"]);
    fs::write(d.path().join("nouvelle.md"), "écrite tête détachée\n").unwrap();
    // Peu importe l'issue : rien ne panique et la note reste sur le disque.
    let _ = git::synchroniser(d.path(), "notes: détachée");
    let _ = git::etat(d.path());
    assert_eq!(
        fs::read_to_string(d.path().join("nouvelle.md")).unwrap(),
        "écrite tête détachée\n"
    );
}

#[test]
fn un_depot_vide_ou_abime_ne_fait_pas_paniquer() {
    let d = espace();
    git::initialiser(d.path()).unwrap();
    assert!(git::historique(d.path(), "Plan.md").unwrap().is_empty());
    assert!(git::etat(d.path()).is_ok());
    assert!(git::conflits(d.path()).unwrap().is_empty());
    // HEAD illisible.
    fs::write(d.path().join(".git/HEAD"), "n'importe quoi\n").unwrap();
    let _ = git::etat(d.path());
    let _ = git::synchroniser(d.path(), "notes: essai");
    let _ = git::historique(d.path(), "Plan.md");
    assert_eq!(
        fs::read_to_string(d.path().join("Plan.md")).unwrap(),
        "# Plan\n"
    );
}

#[test]
fn les_noms_de_fichiers_pieges_passent_par_git() {
    let d = depot();
    // Windows refuse la tabulation, le guillemet et l'astérisque dans un nom de fichier.
    let tous: &[&str] = if cfg!(windows) {
        &["-option.md", "avec espace.md", "é à ü.md", "🚀.md"]
    } else {
        &[
            "-option.md",
            "avec espace.md",
            "é à ü.md",
            "tab\tulation.md",
            "guillemet\".md",
            "*.md",
            "🚀.md",
        ]
    };
    let modifies: &[&str] = if cfg!(windows) {
        &["-option.md", "é à ü.md"]
    } else {
        &["-option.md", "é à ü.md", "tab\tulation.md", "*.md"]
    };
    for nom in tous {
        fs::write(d.path().join(nom), format!("contenu de {nom}\n")).unwrap();
    }
    git::synchroniser(d.path(), "notes: noms").unwrap();
    assert_eq!(git::etat(d.path()).unwrap().modifications, 0);
    for nom in modifies {
        fs::write(d.path().join(nom), "v2\n").unwrap();
        git::synchroniser(d.path(), "notes: v2").unwrap();
        let versions = git::historique(d.path(), nom).unwrap();
        assert_eq!(versions.len(), 2, "{nom}");
        assert_eq!(
            git::contenu_version(d.path(), &versions[1].commit, nom).unwrap(),
            format!("contenu de {nom}\n")
        );
    }
    assert!(git::contenu_version(d.path(), "--help", "Plan.md").is_err());
    assert!(git::contenu_version(d.path(), "HEAD", "../dehors.md").is_err());
}

// --- Citations sans lien ---

#[test]
fn les_citations_et_leur_liaison_acceptent_n_importe_quel_texte() {
    let pieges = [
        "",
        "\n",
        "\r\n",
        "[[",
        "]]",
        "[[redis",
        "redis]]",
        "`redis",
        "[redis](",
        "[redis]",
        "](redis",
        "http",
        "httpredis",
        "İredis",
        "redisİ",
        "e\u{301}redis",
        "redis\u{301}",
        "\u{feff}redis",
        "\u{202e}redis",
        "🚀redis🚀",
        "redis\0redis",
        "ｒｅｄｉｓ",
        "REDIS",
        "ré\u{a0}dis",
        "| redis | [[redis\\|x]] |",
        "---",
        "```",
        "~~~redis",
        "\t redis \t",
        "[[a|redis]] [[redis#x]] redis",
        "ß redis ẞ",
        "ǅ redis ǅ",
    ];
    let titres = [
        "Redis",
        "İstanbul",
        "C++",
        "a.b",
        "[[",
        "]](",
        "`x`",
        "🚀🚀🚀",
        "été",
        "   ",
        "ab",
        "x".repeat(400).as_str(),
    ]
    .map(str::to_string);
    for titre in &titres {
        let cible = format!("{titre}.md");
        let mut index = recherche::Index::default();
        index.definir("e", &cible, "", 0);
        for (n, piege) in pieges.iter().enumerate() {
            index.definir(
                "e",
                &format!("s{n}.md"),
                &format!("{piege}\n{titre} {piege} {titre}\n{piege}"),
                0,
            );
        }
        for mention in index.mentions("e", &cible) {
            let n: usize = mention.chemin[1..mention.chemin.len() - 3].parse().unwrap();
            let texte = format!(
                "{}\n{titre} {} {titre}\n{}",
                pieges[n], pieges[n], pieges[n]
            );
            let apres = index.lier_mention(
                "e",
                &mention.chemin,
                &texte,
                mention.ligne,
                mention.debut,
                mention.fin,
                &cible,
            );
            let apres = apres.unwrap_or_else(|| panic!("{titre:?} dans {texte:?}"));
            assert!(
                apres.len() > texte.len() && apres.contains("[["),
                "{apres:?}"
            );
        }
        // Des positions fantaisistes ne font rien, sans paniquer.
        for (ligne, debut, fin) in [
            (0, 0, 0),
            (1, 5, 2),
            (1, 0, 10_000),
            (99, 0, 3),
            (2, usize::MAX - 1, usize::MAX),
            (2, 1, 2),
        ] {
            for piege in pieges {
                let _ = index.lier_mention(
                    "e",
                    "s0.md",
                    &format!("{piege}\n{titre}\n"),
                    ligne,
                    debut,
                    fin,
                    &cible,
                );
            }
        }
    }
}

// --- Modèles ---

#[test]
fn des_espaces_absents_ou_des_modeles_abimes_ne_cassent_pas_les_modeles() {
    let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let absent = a.path().join("jamais créé");
    // Chez b : un modèle illisible, un dossier qui se fait passer pour un modèle, un nom piégé.
    let modeles_b = b.path().join(modeles::DOSSIER);
    fs::create_dir_all(modeles_b.join("dossier.md")).unwrap();
    fs::write(modeles_b.join("binaire.md"), [0xff, 0xfe, 0x00]).unwrap();
    fs::write(modeles_b.join("bon.md"), "# {{titre}} bon").unwrap();
    fs::write(modeles_b.join(".caché.md"), "non").unwrap();
    fs::write(modeles_b.join("sans extension"), "non").unwrap();
    // Chez un troisième espace, le dossier des modèles est un fichier.
    let c = tempfile::tempdir().unwrap();
    fs::create_dir_all(c.path().join(".carnet")).unwrap();
    fs::write(c.path().join(modeles::DOSSIER), "pas un dossier").unwrap();
    modeles::definir_espaces(vec![
        ("absent".into(), absent),
        ("a".into(), a.path().into()),
        ("b".into(), b.path().into()),
        ("c".into(), c.path().into()),
    ]);
    let noms: Vec<String> = modeles::lister(a.path())
        .into_iter()
        .filter(|m| !m.fourni)
        .map(|m| m.nom)
        .collect();
    assert_eq!(noms, ["binaire", "bon", "dossier"]);
    assert_eq!(
        modeles::lire(a.path(), "bon").as_deref(),
        Some("# {{titre}} bon")
    );
    // Illisibles : pas de texte, donc pas de note créée à moitié.
    assert_eq!(modeles::lire(a.path(), "binaire"), None);
    assert_eq!(modeles::lire(a.path(), "dossier"), None);
    assert_eq!(modeles::lire(a.path(), "../bon"), None);
    assert_eq!(
        modeles::lire(c.path(), "bon").as_deref(),
        Some("# {{titre}} bon")
    );
    assert!(modeles::lire(a.path(), "incident").is_some());
    // Un nom dangereux ne crée rien, ni ici ni ailleurs.
    for refuse in ["", "..", "a/b", "../x", ".caché", "a\0b"] {
        assert!(modeles::preparer(a.path(), refuse).is_err(), "{refuse:?}");
    }
    assert!(!a.path().join(modeles::DOSSIER).exists());
    // Un modèle neuf va dans l'espace demandé, jamais chez un autre.
    assert_eq!(modeles::preparer(a.path(), "neuf").unwrap().espace, None);
    assert!(a.path().join(modeles::DOSSIER).join("neuf.md").is_file());
    assert!(!modeles_b.join("neuf.md").exists());
    // Dans l'espace dont le dossier des modèles est un fichier : une erreur, et le fichier reste.
    assert!(modeles::preparer(c.path(), "autre").is_err());
    assert_eq!(
        fs::read_to_string(c.path().join(modeles::DOSSIER)).unwrap(),
        "pas un dossier"
    );
    modeles::definir_espaces(Vec::new());
}

// --- Espaces déclarés par le dépôt ---

#[test]
fn rapprocher_ne_touche_a_rien_sans_depot_ni_declaration() {
    let d = espace();
    let mut c = config::Config::default();
    c.espaces.push(config::Espace {
        id: "e".into(),
        nom: "E".into(),
        chemin: d.path().into(),
        distant: None,
    });
    c.espaces.push(config::Espace {
        id: "x".into(),
        nom: "X".into(),
        chemin: d.path().join("absent"),
        distant: None,
    });
    c.espace_actif = Some("x".into());
    let avant = c.clone();
    espaces::declarer_les_absentes(&c);
    assert!(!espaces::rapprocher(&mut c));
    assert_eq!(c, avant);
    assert!(!d.path().join(".carnet/espaces.json").exists());
    assert_eq!(espaces::declares(d.path()), None);
}
