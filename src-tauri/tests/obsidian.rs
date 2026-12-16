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
