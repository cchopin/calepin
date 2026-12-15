//! Opérations sur les notes et dossiers d'un espace.
//! Tous les chemins reçus sont relatifs à la racine de l'espace et vérifiés.

use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;

use crate::erreur::{Erreur, Resultat};

#[derive(Serialize, Debug, PartialEq)]
pub struct Noeud {
    pub nom: String,
    pub chemin: String,
    pub dossier: bool,
    pub enfants: Vec<Noeud>,
}

/// Transforme un chemin relatif en chemin absolu, en refusant toute sortie de l'espace
/// (`..`, chemin absolu, lien symbolique vers l'extérieur ou vers rien) et l'accès à `.git`.
pub fn resoudre(racine: &Path, relatif: &str) -> Resultat<PathBuf> {
    let hors = || Erreur::message(format!("chemin hors de l'espace : {relatif}"));
    let mut chemin = racine.to_path_buf();
    for composant in Path::new(relatif).components() {
        match composant {
            Component::Normal(partie) => {
                // À toute profondeur et sans regarder la casse : sur un Mac, « .GIT » est « .git ».
                // « git~1 » est son nom court sous Windows.
                if [".git", "git~1"].iter().any(|g| partie.eq_ignore_ascii_case(g)) {
                    return Err(hors());
                }
                chemin.push(partie);
            }
            Component::CurDir => {}
            _ => return Err(hors()),
        }
    }
    let racine_reelle = racine.canonicalize()?;
    let mut existant = chemin.as_path();
    // Le lien lui-même est cherché, pas sa cible : un lien vers un fichier absent compte, car y
    // écrire créerait ce fichier. Sa cible étant introuvable, il est refusé.
    while existant.symlink_metadata().is_err() {
        existant = existant.parent().ok_or_else(hors)?;
    }
    if !existant.canonicalize().map_err(|_| hors())?.starts_with(&racine_reelle) {
        return Err(hors());
    }
    Ok(chemin)
}

/// Crée un dossier de l'espace et ceux qui le contiennent, s'ils manquent.
pub fn creer_dossiers(racine: &Path, dossier: &str) -> Resultat<()> {
    Ok(fs::create_dir_all(resoudre(racine, dossier)?)?)
}

/// Chemin dans l'espace, toujours écrit avec des barres obliques, quel que soit le système.
pub(crate) fn relatif(racine: &Path, chemin: &Path) -> String {
    chemin
        .strip_prefix(racine)
        .unwrap_or(chemin)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

pub fn valider_nom(nom: &str) -> Resultat<&str> {
    let nom = nom.trim();
    if nom.is_empty() {
        return Err(Erreur::message("le nom est vide"));
    }
    if nom.starts_with('.') {
        return Err(Erreur::message("le nom ne peut pas commencer par un point"));
    }
    if nom.contains(['/', ':', '\0']) {
        return Err(Erreur::message("le nom ne peut pas contenir « / » ni « : »"));
    }
    if cfg!(windows) {
        nom_valide_sous_windows(nom)?;
    }
    // macOS limite un nom à 255 octets ; il faut garder la place de l'extension et d'un numéro.
    if nom.len() > 240 {
        return Err(Erreur::message("le nom est trop long"));
    }
    Ok(nom)
}

/// Windows refuse d'autres caractères, les noms finissant par un point et quelques noms réservés.
pub fn nom_valide_sous_windows(nom: &str) -> Resultat<()> {
    if nom.contains(['\\', '<', '>', '"', '|', '?', '*']) || nom.chars().any(|c| c.is_control()) {
        return Err(Erreur::message("le nom ne peut pas contenir \\ < > \" | ? ni *"));
    }
    if nom.ends_with('.') {
        return Err(Erreur::message("le nom ne peut pas finir par un point"));
    }
    let base = nom.split('.').next().unwrap_or(nom).trim().to_uppercase();
    let reserve = matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (base.len() == 4
            && (base.starts_with("COM") || base.starts_with("LPT"))
            && base.ends_with(|c: char| c.is_ascii_digit() && c != '0'));
    if reserve {
        return Err(Erreur::message("ce nom est réservé par Windows"));
    }
    Ok(())
}

fn est_note(nom: &str) -> bool {
    nom.to_lowercase().ends_with(".md")
}

/// La note « Accueil » d'un dossier (« Home » en anglais) en est la porte d'entrée : elle passe
/// avant les autres notes.
fn est_accueil(noeud: &Noeud) -> bool {
    !noeud.dossier && matches!(noeud.nom.to_lowercase().as_str(), "accueil.md" | "home.md")
}

/// Arborescence des dossiers et des notes `.md`. Les éléments cachés et les
/// dossiers `assets` sont masqués. Dossiers d'abord, puis la note d'accueil du
/// dossier, puis ordre alphabétique.
pub fn lister(racine: &Path) -> Resultat<Vec<Noeud>> {
    lister_dossier(racine, racine)
}

fn lister_dossier(racine: &Path, dossier: &Path) -> Resultat<Vec<Noeud>> {
    let mut noeuds = Vec::new();
    for entree in fs::read_dir(dossier)? {
        let entree = entree?;
        let nom = entree.file_name().to_string_lossy().into_owned();
        if nom.starts_with('.') {
            continue;
        }
        let genre = entree.file_type()?;
        let chemin = entree.path();
        if genre.is_dir() {
            if nom == "assets" {
                continue;
            }
            noeuds.push(Noeud {
                chemin: relatif(racine, &chemin),
                enfants: lister_dossier(racine, &chemin)?,
                nom,
                dossier: true,
            });
        } else if genre.is_file() && est_note(&nom) {
            noeuds.push(Noeud { chemin: relatif(racine, &chemin), nom, dossier: false, enfants: vec![] });
        }
    }
    noeuds.sort_by(|a, b| {
        b.dossier
            .cmp(&a.dossier)
            .then_with(|| est_accueil(b).cmp(&est_accueil(a)))
            .then_with(|| a.nom.to_lowercase().cmp(&b.nom.to_lowercase()))
    });
    Ok(noeuds)
}

pub fn lire(racine: &Path, chemin: &str) -> Resultat<String> {
    fs::read_to_string(resoudre(racine, chemin)?).map_err(|e| match e.kind() {
        std::io::ErrorKind::InvalidData => {
            Erreur::message("cette note n'est pas un texte lisible : son encodage n'est pas UTF-8")
        }
        _ => e.into(),
    })
}

pub fn ecrire(racine: &Path, chemin: &str, contenu: &str) -> Resultat<()> {
    ecrire_octets(racine, chemin, contenu.as_bytes())
}

/// Écriture atomique : fichier temporaire dans le même dossier, puis renommage. Un lien
/// symbolique n'est jamais suivi : le temporaire est toujours un fichier neuf, et le renommage
/// remplace le lien au lieu d'écrire dans sa cible.
pub fn ecrire_octets(racine: &Path, chemin: &str, contenu: &[u8]) -> Resultat<()> {
    let cible = resoudre(racine, chemin)?;
    let dossier = cible.parent().filter(|_| cible != racine).ok_or_else(|| Erreur::message("chemin de note invalide"))?;
    let (mut f, temporaire) = creer_temporaire(dossier)?;
    let resultat = (|| -> std::io::Result<()> {
        f.write_all(contenu)?;
        // Un fichier remplacé garde ses droits.
        #[cfg(unix)]
        if let Ok(infos) = fs::metadata(&cible) {
            f.set_permissions(infos.permissions())?;
        }
        f.sync_all()?;
        drop(f);
        fs::rename(&temporaire, &cible)
    })();
    if resultat.is_err() {
        let _ = fs::remove_file(&temporaire);
    }
    Ok(resultat?)
}

/// Fichier temporaire neuf. `create_new` échoue si le nom est pris, même par un lien symbolique :
/// un espace reçu ne peut pas détourner l'écriture en posant un lien à cette place.
fn creer_temporaire(dossier: &Path) -> std::io::Result<(fs::File, PathBuf)> {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NUMERO: AtomicU32 = AtomicU32::new(0);
    loop {
        let numero = NUMERO.fetch_add(1, Ordering::Relaxed);
        let chemin = dossier.join(format!(".{}-{numero}{SUFFIXE_TEMPORAIRE}", std::process::id()));
        match fs::OpenOptions::new().write(true).create_new(true).open(&chemin) {
            Ok(f) => return Ok((f, chemin)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
}

pub const SUFFIXE_TEMPORAIRE: &str = ".tmp-carnet";

/// Premier nom libre : « Sans titre.md », « Sans titre 2.md », etc.
fn chemin_libre(dossier: &Path, base: &str, extension: &str) -> PathBuf {
    let mut candidat = dossier.join(format!("{base}{extension}"));
    let mut n = 2;
    while candidat.exists() {
        candidat = dossier.join(format!("{base} {n}{extension}"));
        n += 1;
    }
    candidat
}

fn dossier_existant(racine: &Path, dossier: &str) -> Resultat<PathBuf> {
    let chemin = resoudre(racine, dossier)?;
    if !chemin.is_dir() {
        return Err(Erreur::message(format!("dossier introuvable : {dossier}")));
    }
    Ok(chemin)
}

pub fn creer_note(racine: &Path, dossier: &str, titre: &str) -> Resultat<String> {
    let parent = dossier_existant(racine, dossier)?;
    let titre = valider_nom(titre)?;
    let base = if est_note(titre) { &titre[..titre.len() - 3] } else { titre };
    let chemin = chemin_libre(&parent, base, ".md");
    fs::OpenOptions::new().write(true).create_new(true).open(&chemin)?;
    Ok(relatif(racine, &chemin))
}

pub fn creer_dossier(racine: &Path, dossier: &str, nom: &str) -> Resultat<String> {
    let parent = dossier_existant(racine, dossier)?;
    let chemin = chemin_libre(&parent, valider_nom(nom)?, "");
    fs::create_dir(&chemin)?;
    Ok(relatif(racine, &chemin))
}

fn meme_fichier(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y)
}

fn deplacer_vers(racine: &Path, source: &Path, cible: &Path) -> Resultat<String> {
    // Sur un volume insensible à la casse, « a.md » vers « A.md » désigne le même fichier.
    if cible.exists() && !meme_fichier(source, cible) {
        return Err(Erreur::message("un élément porte déjà ce nom à cet endroit"));
    }
    fs::rename(source, cible)?;
    Ok(relatif(racine, cible))
}

fn source_existante(racine: &Path, chemin: &str) -> Resultat<PathBuf> {
    let source = resoudre(racine, chemin)?;
    if source == racine || !source.exists() {
        return Err(Erreur::message(format!("élément introuvable : {chemin}")));
    }
    Ok(source)
}

/// Renomme une note ou un dossier. L'extension `.md` d'une note est conservée.
pub fn renommer(racine: &Path, chemin: &str, nouveau_nom: &str) -> Resultat<String> {
    let source = source_existante(racine, chemin)?;
    let mut nom = valider_nom(nouveau_nom)?.to_string();
    if source.is_file() && !est_note(&nom) {
        nom.push_str(".md");
    }
    deplacer_vers(racine, &source, &source.with_file_name(nom))
}

/// Déplace une note ou un dossier dans un autre dossier de l'espace (`""` pour la racine).
pub fn deplacer(racine: &Path, chemin: &str, destination: &str) -> Resultat<String> {
    let source = source_existante(racine, chemin)?;
    let dossier = dossier_existant(racine, destination)?;
    if dossier.starts_with(&source) {
        return Err(Erreur::message("impossible de déplacer un dossier dans lui-même"));
    }
    let nom = source.file_name().ok_or_else(|| Erreur::message("chemin invalide"))?;
    deplacer_vers(racine, &source, &dossier.join(nom))
}

/// Envoie la note ou le dossier dans la corbeille macOS.
pub fn supprimer(racine: &Path, chemin: &str) -> Resultat<()> {
    let source = source_existante(racine, chemin)?;
    trash::delete(&source).map_err(|e| Erreur::message(format!("mise à la corbeille impossible : {e}")))
}

const EXTENSIONS_IMAGE: [&str; 5] = ["png", "jpg", "jpeg", "gif", "webp"];
const TAILLE_MAX_IMAGE: usize = 50 * 1024 * 1024;

/// Enregistre une image dans le dossier `assets/` voisin de la note, sans jamais écraser
/// un fichier existant. Renvoie le chemin relatif au dossier de la note (`assets/nom.png`).
pub fn enregistrer_image(racine: &Path, dossier: &str, nom: &str, donnees: &[u8]) -> Resultat<String> {
    let parent = dossier_existant(racine, dossier)?;
    let nom = valider_nom(nom)?;
    let (base, extension) = nom.rsplit_once('.').ok_or_else(|| Erreur::message("image sans extension"))?;
    let extension = extension.to_lowercase();
    if base.is_empty() || !EXTENSIONS_IMAGE.contains(&extension.as_str()) {
        return Err(Erreur::message(format!("format d'image non pris en charge : {nom}")));
    }
    if donnees.is_empty() || donnees.len() > TAILLE_MAX_IMAGE {
        return Err(Erreur::message("image vide ou trop volumineuse"));
    }
    deposer(racine, &parent, base, &format!(".{extension}"), donnees)
}

/// Enregistre une pièce jointe (script SQL, PDF, archive...) dans le dossier `assets/` voisin
/// de la note, sans jamais écraser un fichier existant. Renvoie le chemin relatif au dossier
/// de la note.
pub fn enregistrer_piece(racine: &Path, dossier: &str, nom: &str, donnees: &[u8]) -> Resultat<String> {
    let parent = dossier_existant(racine, dossier)?;
    let nom = valider_nom(nom)?;
    if donnees.len() > TAILLE_MAX_IMAGE {
        return Err(Erreur::message("pièce jointe trop volumineuse (50 Mo au plus)"));
    }
    match nom.rsplit_once('.') {
        Some((base, extension)) if !base.is_empty() && !extension.is_empty() => {
            deposer(racine, &parent, base, &format!(".{}", extension.to_lowercase()), donnees)
        }
        _ => deposer(racine, &parent, nom.trim_end_matches('.'), "", donnees),
    }
}

/// Écrit `donnees` dans `assets/`, sous `base` + `suffixe`, numéroté si le nom est pris.
fn deposer(racine: &Path, parent: &Path, base: &str, suffixe: &str, donnees: &[u8]) -> Resultat<String> {
    let assets = parent.join("assets");
    creer_dossiers(racine, &relatif(racine, &assets))?;
    let mut n = 1;
    loop {
        let fichier = if n == 1 { format!("{base}{suffixe}") } else { format!("{base}-{n}{suffixe}") };
        match fs::OpenOptions::new().write(true).create_new(true).open(assets.join(&fichier)) {
            Ok(mut f) => {
                f.write_all(donnees)?;
                return Ok(format!("assets/{fichier}"));
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => return Err(e.into()),
        }
    }
}

/// Extensions que macOS exécute, installe ou monte à l'ouverture, ou qui renvoient vers autre
/// chose : ces pièces jointes sont montrées dans le Finder, jamais lancées depuis une note.
const EXTENSIONS_EXECUTABLES: &[&str] = &[
    "app", "command", "sh", "zsh", "bash", "csh", "ksh", "fish", "tool", "terminal", "scpt", "scptd", "applescript",
    "workflow", "action", "shortcut", "pkg", "mpkg", "jar", "jnlp", "dmg", "iso", "img", "cdr", "smi", "sparseimage",
    "sparsebundle", "xip", "inetloc", "fileloc", "webloc", "mobileconfig", "configprofile", "provisionprofile", "prefpane",
    "saver", "osax", "qlgenerator", "mdimporter", "plugin", "bundle", "kext", "py", "pyc", "pyw", "pyz", "rb", "pl", "php",
];

/// Leurs équivalents sous Windows.
const EXTENSIONS_EXECUTABLES_WINDOWS: &[&str] = &[
    "exe", "com", "bat", "cmd", "ps1", "ps1xml", "psm1", "psd1", "vb", "vbs", "vbe", "js", "jse", "ws", "wsc", "wsf", "wsh",
    "msi", "msix", "msixbundle", "msp", "msu", "appx", "appxbundle", "appinstaller", "application", "gadget", "scr", "lnk",
    "pif", "hta", "chm", "cpl", "msc", "inf", "reg", "url", "appref-ms", "settingcontent-ms", "library-ms", "search-ms",
    "searchconnector-ms", "scf", "sct", "theme", "themepack", "deskthemepack", "diagcab", "rdp", "vhd", "vhdx", "xll", "wll",
];

/// Vrai si ouvrir ce fichier reviendrait à l'exécuter. Un lien symbolique est jugé sur sa cible.
pub fn est_executable(fichier: &Path) -> bool {
    let vise = fichier.canonicalize().unwrap_or_else(|_| fichier.to_path_buf());
    let dangereuse = |chemin: &Path| {
        // Windows ignore les points et les espaces à la fin d'un nom.
        let nom = chemin.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        let extension = nom.trim_end_matches(['.', ' ']).rsplit_once('.').map(|(_, e)| e.to_string()).unwrap_or_default();
        EXTENSIONS_EXECUTABLES.contains(&extension.as_str()) || EXTENSIONS_EXECUTABLES_WINDOWS.contains(&extension.as_str())
    };
    dangereuse(fichier) || dangereuse(&vise) || vise.is_dir() || crate::systeme::droit_d_execution(&vise)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enregistre_les_pieces_jointes_sans_ecraser() {
        let d = espace();
        assert_eq!(enregistrer_piece(d.path(), "Projets", "requete.SQL", b"select 1").unwrap(), "assets/requete.sql");
        assert_eq!(enregistrer_piece(d.path(), "Projets", "requete.sql", b"select 2").unwrap(), "assets/requete-2.sql");
        assert_eq!(enregistrer_piece(d.path(), "", "Makefile", b"").unwrap(), "assets/Makefile");
        assert_eq!(fs::read(d.path().join("Projets/assets/requete.sql")).unwrap(), b"select 1");
        assert!(enregistrer_piece(d.path(), "Projets", "../x.sql", b"x").is_err());
        assert!(enregistrer_piece(d.path(), "Projets", ".cache", b"x").is_err());
        assert!(enregistrer_piece(d.path(), "Absent", "x.sql", b"x").is_err());
    }

    #[test]
    fn reconnait_ce_qui_s_executerait() {
        let d = tempfile::tempdir().unwrap();
        let sql = d.path().join("a.sql");
        fs::write(&sql, "x").unwrap();
        assert!(!est_executable(&sql));
        let script = d.path().join("lancer.command");
        fs::write(&script, "x").unwrap();
        assert!(est_executable(&script));
        assert!(est_executable(&d.path().join("installe.EXE")));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let binaire = d.path().join("outil");
            fs::write(&binaire, "x").unwrap();
            fs::set_permissions(&binaire, fs::Permissions::from_mode(0o755)).unwrap();
            assert!(est_executable(&binaire));
        }
        assert!(est_executable(d.path()));
    }

    fn espace() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("Projets/assets")).unwrap();
        fs::create_dir_all(d.path().join(".carnet")).unwrap();
        fs::create_dir_all(d.path().join(".git")).unwrap();
        fs::write(d.path().join("Projets/beta.md"), "b").unwrap();
        fs::write(d.path().join("Projets/Alpha.md"), "a").unwrap();
        fs::write(d.path().join("Projets/image.png"), "x").unwrap();
        fs::write(d.path().join("accueil.md"), "# Accueil").unwrap();
        fs::write(d.path().join(".DS_Store"), "x").unwrap();
        d
    }

    #[test]
    fn resoudre_refuse_les_sorties() {
        let d = espace();
        assert!(resoudre(d.path(), "../ailleurs.md").is_err());
        assert!(resoudre(d.path(), "Projets/../../x.md").is_err());
        assert!(resoudre(d.path(), "/etc/passwd").is_err());
        for chemin in [".git/config", ".GIT/config", "./.Git/hooks/x", "Projets/.git/config", "GIT~1/config"] {
            assert!(resoudre(d.path(), chemin).is_err(), "{chemin}");
        }
        assert!(resoudre(d.path(), ".gitignore").is_ok());
        assert_eq!(resoudre(d.path(), "Projets/beta.md").unwrap(), d.path().join("Projets/beta.md"));
        assert_eq!(resoudre(d.path(), "").unwrap(), d.path());
    }

    #[cfg(unix)]
    #[test]
    fn resoudre_refuse_les_liens_vers_l_exterieur() {
        let d = espace();
        let dehors = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(dehors.path(), d.path().join("lien")).unwrap();
        assert!(resoudre(d.path(), "lien/secret.md").is_err());
    }

    #[test]
    fn noms_refuses_par_windows() {
        for nom in ["a?b", "a*b", "a|b", "a<b", "a\\b", "fin.", "CON", "nul.md", "com1", "LPT9.txt"] {
            assert!(nom_valide_sous_windows(nom).is_err(), "{nom}");
        }
        for nom in ["Note", "Console", "com0", "comté", "a.b", "Plan (v2)"] {
            assert!(nom_valide_sous_windows(nom).is_ok(), "{nom}");
        }
    }

    #[test]
    fn lister_filtre_et_trie() {
        let d = espace();
        let arbre = lister(d.path()).unwrap();
        let noms: Vec<_> = arbre.iter().map(|n| n.nom.as_str()).collect();
        assert_eq!(noms, ["Projets", "accueil.md"]);
        let enfants: Vec<_> = arbre[0].enfants.iter().map(|n| n.chemin.as_str()).collect();
        assert_eq!(enfants, ["Projets/Alpha.md", "Projets/beta.md"]);
    }

    #[test]
    fn lister_place_l_accueil_avant_les_autres_notes() {
        let d = espace();
        for nom in ["00 - Début.md", "Zèbre.md", "Projets/Accueil.md", "Projets/00.md"] {
            fs::write(d.path().join(nom), "").unwrap();
        }
        let arbre = lister(d.path()).unwrap();
        let noms: Vec<_> = arbre.iter().map(|n| n.nom.as_str()).collect();
        assert_eq!(noms, ["Projets", "accueil.md", "00 - Début.md", "Zèbre.md"]);
        assert_eq!(arbre[0].enfants[0].chemin, "Projets/Accueil.md");
    }

    #[test]
    fn ecrire_puis_lire_sans_fichier_temporaire() {
        let d = espace();
        ecrire(d.path(), "Projets/beta.md", "nouveau contenu é").unwrap();
        assert_eq!(lire(d.path(), "Projets/beta.md").unwrap(), "nouveau contenu é");
        let restes = fs::read_dir(d.path().join("Projets"))
            .unwrap()
            .filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().ends_with(SUFFIXE_TEMPORAIRE))
            .count();
        assert_eq!(restes, 0);
    }

    #[test]
    fn creer_note_choisit_un_nom_libre() {
        let d = espace();
        assert_eq!(creer_note(d.path(), "Projets", "Sans titre").unwrap(), "Projets/Sans titre.md");
        assert_eq!(creer_note(d.path(), "Projets", "Sans titre").unwrap(), "Projets/Sans titre 2.md");
        assert_eq!(creer_note(d.path(), "", "idee.md").unwrap(), "idee.md");
        assert!(creer_note(d.path(), "Absent", "x").is_err());
        assert!(creer_note(d.path(), "", "a/b").is_err());
        assert!(creer_note(d.path(), "", ".cache").is_err());
    }

    #[test]
    fn creer_dossier_choisit_un_nom_libre() {
        let d = espace();
        assert_eq!(creer_dossier(d.path(), "", "Projets").unwrap(), "Projets 2");
        assert!(d.path().join("Projets 2").is_dir());
    }

    #[test]
    fn renommer_garde_l_extension_et_refuse_l_ecrasement() {
        let d = espace();
        assert_eq!(renommer(d.path(), "Projets/beta.md", "gamma").unwrap(), "Projets/gamma.md");
        assert!(renommer(d.path(), "Projets/gamma.md", "Alpha").is_err());
        assert_eq!(lire(d.path(), "Projets/Alpha.md").unwrap(), "a");
        assert_eq!(renommer(d.path(), "Projets", "Archives").unwrap(), "Archives");
        assert!(d.path().join("Archives/gamma.md").is_file());
        assert!(renommer(d.path(), "", "x").is_err());
    }

    #[test]
    fn renommer_peut_changer_la_casse() {
        let d = espace();
        assert_eq!(renommer(d.path(), "accueil.md", "Accueil").unwrap(), "Accueil.md");
        assert_eq!(lire(d.path(), "Accueil.md").unwrap(), "# Accueil");
    }

    #[test]
    fn deplacer_vers_un_dossier_ou_la_racine() {
        let d = espace();
        assert_eq!(deplacer(d.path(), "accueil.md", "Projets").unwrap(), "Projets/accueil.md");
        assert_eq!(deplacer(d.path(), "Projets/accueil.md", "").unwrap(), "accueil.md");
        fs::create_dir(d.path().join("Projets/Sous")).unwrap();
        assert!(deplacer(d.path(), "Projets", "Projets/Sous").is_err());
        assert!(deplacer(d.path(), "Projets", "Projets").is_err());
        fs::write(d.path().join("beta.md"), "racine").unwrap();
        assert!(deplacer(d.path(), "beta.md", "Projets").is_err());
        assert_eq!(lire(d.path(), "Projets/beta.md").unwrap(), "b");
    }

    #[test]
    fn enregistrer_image_dans_assets_sans_ecraser() {
        let d = espace();
        assert_eq!(enregistrer_image(d.path(), "Projets", "capture.png", b"un").unwrap(), "assets/capture.png");
        assert_eq!(enregistrer_image(d.path(), "Projets", "capture.png", b"deux").unwrap(), "assets/capture-2.png");
        assert_eq!(fs::read(d.path().join("Projets/assets/capture.png")).unwrap(), b"un");
        assert_eq!(fs::read(d.path().join("Projets/assets/capture-2.png")).unwrap(), b"deux");
        assert_eq!(enregistrer_image(d.path(), "", "a.PNG", b"x").unwrap(), "assets/a.png");
        assert!(d.path().join("assets/a.png").is_file());
    }

    #[test]
    fn enregistrer_image_refuse_les_entrees_douteuses() {
        let d = espace();
        assert!(enregistrer_image(d.path(), "", "script.sh", b"x").is_err());
        assert!(enregistrer_image(d.path(), "", "sans-extension", b"x").is_err());
        assert!(enregistrer_image(d.path(), "", "../dehors.png", b"x").is_err());
        assert!(enregistrer_image(d.path(), "..", "a.png", b"x").is_err());
        assert!(enregistrer_image(d.path(), "", "vide.png", b"").is_err());
    }
}
