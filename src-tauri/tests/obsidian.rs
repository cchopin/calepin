//! Import d'un coffre Obsidian, de bout en bout sur de vrais dossiers.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use carnet_lib::{fichiers, liens, modeles, obsidian};

fn poser(racine: &Path, chemin: &str, contenu: impl AsRef<[u8]>) {
    let f = racine.join(chemin);
    fs::create_dir_all(f.parent().unwrap()).unwrap();
    fs::write(f, contenu).unwrap();
}

fn coffre(fichiers: &[(&str, &str)]) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir(d.path().join("coffre")).unwrap();
    fs::create_dir(d.path().join("coffre/.obsidian")).unwrap();
    for (chemin, contenu) in fichiers {
        poser(&d.path().join("coffre"), chemin, contenu);
    }
    d
}

fn importer(d: &tempfile::TempDir) -> obsidian::Bilan {
    obsidian::importer(&d.path().join("coffre"), &d.path().join("espace")).unwrap()
}

fn lire(d: &tempfile::TempDir, chemin: &str) -> String {
    fs::read_to_string(d.path().join("espace").join(chemin)).unwrap_or_else(|e| panic!("{chemin} : {e}"))
}

/// Tous les fichiers d'un dossier, contenu et date, pour vérifier que rien n'a bougé.
fn empreinte(dossier: &Path) -> BTreeMap<String, (Vec<u8>, std::time::SystemTime)> {
    let mut tout = BTreeMap::new();
    for e in fs::read_dir(dossier).unwrap().map(Result::unwrap) {
        if e.file_type().unwrap().is_dir() {
            tout.extend(empreinte(&e.path()));
        } else {
            tout.insert(e.path().display().to_string(), (fs::read(e.path()).unwrap_or_default(), e.metadata().unwrap().modified().unwrap()));
        }
    }
    tout
}

#[test]
fn convertit_les_images_les_pieces_et_les_inclusions() {
    let d = coffre(&[
        ("Fichiers/mon schéma (1).png", "png"),
        ("Fichiers/doc.pdf", "pdf"),
        ("Projets/Plan.md", "# Plan\n"),
        (
            "Projets/Note.md",
            "![[mon schéma (1).png|300]] ![[mon schéma (1).png|Vue d'ensemble|300x200]]\n![[doc.pdf#page=3]] et [[doc.pdf|le contrat]]\n![[Plan#But]] [[Plan|le plan]] [[Absente]] #suivi\n![[perdue.png]]\n| a | ![[mon schéma (1).png\\|50]] | ![[Plan\\|p]] |\n",
        ),
    ]);
    let avant = empreinte(&d.path().join("coffre"));
    let bilan = importer(&d);
    let image = "../assets/Fichiers/mon%20schéma%20%281%29.png";
    assert_eq!(
        lire(&d, "Projets/Note.md"),
        format!(
            "![mon schéma (1)]({image}) ![Vue d'ensemble]({image})\n[doc.pdf](../assets/Fichiers/doc.pdf#page=3) et [le contrat](../assets/Fichiers/doc.pdf)\n[[Plan#But]] [[Plan|le plan]] [[Absente]] #suivi\n![[perdue.png]]\n| a | ![mon schéma (1)]({image}) | [[Plan\\|p]] |\n"
        )
    );
    assert_eq!(lire(&d, "assets/Fichiers/mon schéma (1).png"), "png");
    assert_eq!((bilan.notes, bilan.pieces, bilan.inclusions), (2, 2, 2));
    assert_eq!(bilan.introuvables, ["Projets/Note : perdue.png"]);
    // Le coffre n'a pas changé d'un octet, et l'arborescence ne montre pas le dossier des images.
    assert_eq!(empreinte(&d.path().join("coffre")), avant);
    let noms: Vec<String> = fichiers::lister(&d.path().join("espace")).unwrap().into_iter().map(|n| n.nom).collect();
    assert_eq!(noms, ["Projets"]);
}

#[test]
fn ne_touche_ni_au_code_ni_a_l_entete_ni_aux_adresses_du_web() {
    let note = "---\nimage: \"![[a.png]]\"\ntags: [x]\n---\n`![[a.png]]` ![w](https://exemple.fr/a.png) [m](mailto:a@b.fr)\n```md\n![[a.png]]\n```\n> [!note] Titre\n> ==texte== %%caché%%\n";
    let d = coffre(&[("a.png", "i"), ("N.md", note)]);
    let bilan = importer(&d);
    assert_eq!(lire(&d, "N.md"), note);
    assert_eq!(bilan.liens, 0);
}

#[test]
fn les_adresses_markdown_suivent_les_fichiers_deplaces() {
    let d = coffre(&[
        ("img/a b.png", "i"),
        ("assets/c.png", "i"),
        ("Dossier/N.md", "![x|120](img/a%20b.png) ![](<../img/a b.png>) ![c](../assets/c.png) ![d](c.png \"t\") [m](../M.md#t) ![w|50](https://e.fr/i.png)\n"),
        ("M.md", "m"),
    ]);
    importer(&d);
    assert_eq!(
        lire(&d, "Dossier/N.md"),
        "![x](../assets/img/a%20b.png) ![](../assets/img/a%20b.png) ![c](../assets/c.png) ![d](../assets/c.png \"t\") [m](../M.md#t) ![w](https://e.fr/i.png)\n"
    );
}

#[test]
fn range_les_notes_quotidiennes_dans_le_journal_et_les_liens_suivent() {
    let d = coffre(&[
        (".obsidian/daily-notes.json", r#"{"folder":"Quotidien/","format":"YYYY-MM-DD"}"#),
        ("Quotidien/2026-03-01.md", "Voir [[Idées]] ![[s.png]]\n"),
        ("Quotidien/Idées.md", "i"),
        ("Quotidien/s.png", "i"),
        ("Réunion du 2026-03-01.md", "[[2026-03-01]] [[Quotidien/2026-03-01]] [[Quotidien/2026-03-01#Soir|ce jour]]\n"),
        ("Archives/2025-01-01.md", "a"),
    ]);
    let bilan = importer(&d);
    assert_eq!(bilan.journal, 1);
    assert_eq!(lire(&d, "Journal/2026/2026-03-01.md"), "Voir [[Idées]] ![s](../../Quotidien/s.png)\n");
    assert_eq!(lire(&d, "Archives/2025-01-01.md"), "a");
    assert_eq!(
        lire(&d, "Réunion du 2026-03-01.md"),
        "[[2026-03-01]] [[Journal/2026/2026-03-01|2026-03-01]] [[Journal/2026/2026-03-01#Soir|ce jour]]\n"
    );
}

#[test]
fn convertit_les_modeles_sans_remplacer_ceux_de_carnet() {
    let d = coffre(&[
        (".obsidian/templates.json", r#"{"folder":"Modèles"}"#),
        ("Modèles/Fiche.md", "# {{title}}\n{{date:DD/MM/YYYY}} {{time}} {{autre}}\n"),
        ("Modèles/Sous/Incident.md", "x"),
        ("N.md", "n"),
    ]);
    let bilan = importer(&d);
    let espace = d.path().join("espace");
    assert_eq!((bilan.notes, bilan.modeles), (1, 2));
    assert_eq!(modeles::lire(&espace, "Fiche").unwrap(), "# {{titre}}\n{{date}} {{heure}} {{autre}}\n");
    assert_ne!(modeles::lire(&espace, "incident").unwrap(), "x");
    assert_eq!(modeles::lire(&espace, "Incident 2").unwrap(), "x");
    assert!(!espace.join("Modèles").exists());
}

#[test]
fn les_notes_d_un_dossier_assets_restent_visibles() {
    let d = coffre(&[("assets/Note.md", "![[i.png]]"), ("assets/i.png", "i"), ("A.md", "[[assets/Note]]")]);
    importer(&d);
    assert_eq!(lire(&d, "assets (notes)/Note.md"), "![i](../assets/i.png)");
    assert_eq!(lire(&d, "A.md"), "[[assets (notes)/Note|Note]]");
}

#[test]
fn apres_l_import_carnet_suit_les_memes_liens_que_obsidian() {
    // Deux homonymes : Obsidian prend le chemin complet donné depuis la racine, même s'il finit un autre chemin.
    let d = coffre(&[
        ("Sous/A/Note.md", "profonde"),
        ("A/Note.md", "racine"),
        ("Sous/A/Voisine.md", "[[A/Note]] [[Note]] [[../../A/Note]]\n"),
    ]);
    importer(&d);
    let espace = d.path().join("espace");
    let notes = ["Sous/A/Note.md", "A/Note.md", "Sous/A/Voisine.md"];
    let texte = lire(&d, "Sous/A/Voisine.md");
    let cibles: Vec<&str> =
        liens::extraire(&texte).iter().map(|l| liens::resoudre(&l.cible, "Sous/A/Voisine.md", notes).unwrap()).collect();
    assert_eq!(cibles, ["A/Note.md", "Sous/A/Note.md", "A/Note.md"], "{texte}");
    assert!(espace.join("A/Note.md").exists());
}

#[test]
fn refuse_un_dossier_ordinaire_une_destination_occupee_ou_dans_le_coffre() {
    let d = coffre(&[("N.md", "n")]);
    let c = d.path().join("coffre");
    let simple = d.path().join("simple");
    poser(&simple, "x.md", "x");
    assert!(obsidian::importer(&simple, &d.path().join("e")).unwrap_err().to_string().contains(".obsidian"));
    assert!(obsidian::importer(&c, &simple).is_err());
    assert!(obsidian::importer(&c, &c.join("Nouveau/espace")).is_err());
    assert!(!c.join("Nouveau").exists());
    assert_eq!(fs::read_to_string(simple.join("x.md")).unwrap(), "x");
    // Un dossier vide convient.
    fs::create_dir(d.path().join("vide")).unwrap();
    assert_eq!(obsidian::importer(&c, &d.path().join("vide")).unwrap().notes, 1);
}

#[test]
fn garde_les_octets_d_une_note_illisible_et_la_date_des_fichiers() {
    let d = coffre(&[("N.md", "n")]);
    poser(&d.path().join("coffre"), "latin.md", b"caf\xe9 ![[N]]");
    let vieux = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_500_000_000);
    fs::File::options().write(true).open(d.path().join("coffre/N.md")).unwrap().set_modified(vieux).unwrap();
    let bilan = importer(&d);
    assert_eq!(bilan.illisibles, ["latin.md"]);
    assert_eq!(fs::read(d.path().join("espace/latin.md")).unwrap(), b"caf\xe9 ![[N]]");
    assert_eq!(fs::metadata(d.path().join("espace/N.md")).unwrap().modified().unwrap(), vieux);
}

#[cfg(unix)]
#[test]
fn ne_suit_pas_les_liens_symboliques_et_ne_laisse_rien_apres_un_echec() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let d = coffre(&[("N.md", "n")]);
    let c = d.path().join("coffre");
    poser(d.path(), "secret.md", "s");
    symlink(d.path().join("secret.md"), c.join("lien.md")).unwrap();
    symlink(&c, c.join("boucle")).unwrap();
    let bilan = importer(&d);
    assert_eq!((bilan.notes, bilan.ignores), (1, 2));
    assert!(!d.path().join("espace/lien.md").exists());

    poser(&c, "Z.md", "z");
    fs::set_permissions(c.join("Z.md"), fs::Permissions::from_mode(0o000)).unwrap();
    let cible = d.path().join("autre");
    assert!(obsidian::importer(&c, &cible).is_err());
    assert!(!cible.exists());
}

#[test]
fn un_gros_coffre_et_une_ligne_piegee_restent_rapides() {
    let d = coffre(&[("i.png", "i")]);
    let c = d.path().join("coffre");
    for n in 0..1500 {
        poser(&c, &format!("D{}/Note {n}.md", n % 30), format!("[[Note {}]] ![[i.png]]\n", (n + 1) % 1500));
    }
    for (n, motif) in ["![[", "[a](", "![", "[[a|", "](", "![a](("].iter().enumerate() {
        poser(&c, &format!("piege {n}.md"), motif.repeat(100_000));
    }
    let debut = std::time::Instant::now();
    let bilan = importer(&d);
    assert_eq!((bilan.notes, bilan.liens), (1506, 1500));
    assert!(debut.elapsed().as_secs() < 30, "{:?}", debut.elapsed());
}

// --- Coffres piégés ---

#[cfg(unix)]
fn lancer_avec_limite(d: &tempfile::TempDir) -> Result<obsidian::Bilan, String> {
    let (coffre, espace) = (d.path().join("coffre"), d.path().join("espace"));
    let (envoi, retour) = std::sync::mpsc::channel();
    std::thread::spawn(move || drop(envoi.send(obsidian::importer(&coffre, &espace).map_err(|e| e.to_string()))));
    retour.recv_timeout(std::time::Duration::from_secs(20)).expect("l'import est bloqué")
}

/// Un réglage qui est un tube, ou un lien vers un fichier sans fin, ne bloque pas l'import.
#[cfg(unix)]
#[test]
fn un_reglage_piege_est_ignore() {
    let d = coffre(&[("2026-01-01.md", "n")]);
    let reglage = d.path().join("coffre/.obsidian/templates.json");
    assert!(std::process::Command::new("mkfifo").arg(&reglage).status().unwrap().success());
    assert_eq!(lancer_avec_limite(&d).unwrap().notes, 1);
}

/// Une « note » énorme est copiée sans être chargée en mémoire ni convertie.
#[test]
fn une_note_demesuree_est_copiee_sans_conversion() {
    let d = coffre(&[("N.md", "n")]);
    let f = fs::File::create(d.path().join("coffre/Enorme.md")).unwrap();
    f.set_len(60 * 1024 * 1024).unwrap();
    let bilan = importer(&d);
    assert_eq!(bilan.demesurees, ["Enorme.md"]);
    assert_eq!(fs::metadata(d.path().join("espace/Enorme.md")).unwrap().len(), 60 * 1024 * 1024);
}

/// Le nom d'un fichier ne peut pas se faire passer pour une adresse du web, ni sortir du lien.
#[cfg(unix)]
#[test]
fn un_nom_de_fichier_trompeur_reste_un_fichier() {
    let d = coffre(&[
        ("https:piege.exemple.pdf", "x"),
        ("saut\n# Titre.pdf", "x"),
        ("doc.pdf", "x"),
        ("N.md", "[[https:piege.exemple.pdf]] [[doc.pdf#a) b]]\n"),
        ("Sous/M.md", "[a](saut%0A%23%20Titre.pdf)\n"),
    ]);
    importer(&d);
    assert_eq!(lire(&d, "N.md"), "[https:piege.exemple.pdf](https%3Apiege.exemple.pdf) [doc.pdf](doc.pdf#a%29%20b)\n");
    assert_eq!(lire(&d, "Sous/M.md"), "[a](../saut%0A%23%20Titre.pdf)\n");
}

/// Un programme copié perd le droit de s'exécuter, garde la marque « téléchargé d'Internet »,
/// et un fichier privé le reste.
#[cfg(target_os = "macos")]
#[test]
fn les_droits_et_la_quarantaine_suivent() {
    use std::os::unix::fs::PermissionsExt;
    let d = coffre(&[("N.md", "n"), ("outil.command", "#!/bin/sh\n"), ("prive.pdf", "x")]);
    let c = d.path().join("coffre");
    let droits = |f: &Path, m: u32| fs::set_permissions(f, fs::Permissions::from_mode(m)).unwrap();
    droits(&c.join("outil.command"), 0o755);
    droits(&c.join("prive.pdf"), 0o600);
    droits(&c.join("N.md"), 0o600);
    let marque = "0083;5f000000;Safari;";
    let xattr = |args: &[&str], f: &Path| std::process::Command::new("/usr/bin/xattr").args(args).arg(f).output().unwrap();
    assert!(xattr(&["-w", "com.apple.quarantine", marque], &c.join("outil.command")).status.success());
    importer(&d);
    let e = d.path().join("espace");
    let mode = |f: &str| fs::metadata(e.join(f)).unwrap().permissions().mode() & 0o777;
    assert_eq!((mode("outil.command"), mode("prive.pdf"), mode("N.md")), (0o644, 0o600, 0o600));
    let lue = xattr(&["-p", "com.apple.quarantine"], &e.join("outil.command"));
    assert_eq!(String::from_utf8_lossy(&lue.stdout).trim(), marque);
}

/// Un fichier arrivé d'ailleurs dans le dossier de destination n'est jamais effacé par le nettoyage.
#[cfg(unix)]
#[test]
fn le_nettoyage_ne_retire_que_ce_que_l_import_a_cree() {
    use std::os::unix::fs::PermissionsExt;
    let d = coffre(&[("Z/illisible.md", "z")]);
    let c = d.path().join("coffre");
    for n in 0..3000 {
        poser(&c, &format!("A/{n}.md"), "a");
    }
    fs::set_permissions(c.join("Z/illisible.md"), fs::Permissions::from_mode(0o000)).unwrap();
    let espace = d.path().join("espace");
    let guet = espace.clone();
    let voisin = std::thread::spawn(move || {
        while !guet.join("A").is_dir() {
            std::thread::yield_now();
        }
        fs::write(guet.join("A/arrivé d'ailleurs.md"), "précieux").unwrap();
    });
    assert!(obsidian::importer(&c, &espace).is_err());
    voisin.join().unwrap();
    assert_eq!(fs::read_to_string(espace.join("A/arrivé d'ailleurs.md")).unwrap(), "précieux");
    assert_eq!(fs::read_dir(espace.join("A")).unwrap().count(), 1);
}

#[cfg(windows)]
#[test]
fn la_marque_de_windows_suit() {
    let d = coffre(&[("N.md", "n"), ("outil.exe", "x")]);
    let marque = "[ZoneTransfer]\r\nZoneId=3\r\n";
    fs::write(d.path().join("coffre").join("outil.exe:Zone.Identifier"), marque).unwrap();
    importer(&d);
    assert_eq!(fs::read_to_string(d.path().join("espace").join("outil.exe:Zone.Identifier")).unwrap(), marque);
}

/// Textes aléatoires : ni plantage, ni adresse du web que la note ne contenait pas.
#[test]
fn des_textes_aleatoires_ne_font_ni_planter_ni_apparaitre_d_adresse() {
    const MORCEAUX: [&str; 30] = [
        "[[", "]]", "![[", "![", "[", "]", "](", "(", ")", "<", ">", "`", "```", "|", "\\|", "\\", "#", "%", "%2", "%C3", "\n", "\r\n", " ",
        "é", "🎉", "a.png", "N 1", "../", "https:x.pdf", "300",
    ];
    let d = coffre(&[("a.png", "i"), ("Sous/b.png", "i")]);
    let c = d.path().join("coffre");
    if cfg!(unix) {
        poser(&c, "https:x.pdf", "x");
    }
    let mut graine: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut hasard = |n: usize| {
        graine ^= graine << 13;
        graine ^= graine >> 7;
        graine ^= graine << 17;
        (graine % n as u64) as usize
    };
    for n in 0..2000 {
        let texte: String = (0..hasard(60)).map(|_| MORCEAUX[hasard(MORCEAUX.len())]).collect();
        poser(&c, &format!("D{}/N {n}.md", n % 5), texte);
    }
    importer(&d);
    for n in 0..2000 {
        let chemin = format!("D{}/N {n}.md", n % 5);
        let avant = fs::read_to_string(c.join(&chemin)).unwrap();
        let apres = lire(&d, &chemin);
        assert!(apres.matches("](https:").count() <= avant.matches("](https:").count(), "{avant:?}\n{apres:?}");
    }
}
