//! Nouvelles versions : Carnet demande à GitHub quelle est la dernière version publiée et,
//! si l'utilisateur le veut, la télécharge et remplace l'application.
//!
//! Rien ne s'installe sans un clic. La requête ne porte ni token ni donnée de l'utilisateur.
//! L'archive vient de la page des versions du dépôt, en https ; son empreinte SHA-256 est
//! comparée à celle que GitHub annonce. La signature étant ad hoc, l'authenticité repose sur
//! GitHub et sur le compte qui publie, pas sur une clé de signature propre à Carnet.
//!
//! Carnet sait se remplacer quand il tient en un seul objet que l'utilisateur peut écrire :
//! l'application de macOS, le fichier AppImage sous Linux, le `Carnet.exe` portable sous Windows.
//! Un paquet `.deb` ou une installation Windows restent à mettre à jour depuis la page.

use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::erreur::{Erreur, Resultat};

const DEPOT: &str = "cchopin/calepin";
/// Les noms sous lesquels le dépôt publie ses versions : celui d'aujourd'hui et celui qu'il prendra.
/// Sans le second, une version installée refuserait toute archive après le changement de nom.
const DEPOTS: [&str; 2] = [DEPOT, "cchopin/carnet"];
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const IDENTIFIANT: &str = "app.carnet.bureau";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Archive installable par Carnet lui-même.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Archive {
    pub url: String,
    /// Empreinte SHA-256 annoncée par GitHub, en hexadécimal.
    pub empreinte: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Disponible {
    pub version: String,
    pub actuelle: String,
    /// Page de la version, avec ses notes et ses téléchargements.
    pub page: String,
    /// Absente quand Carnet ne sait pas installer cette version lui-même sur ce système.
    pub archive: Option<Archive>,
}

fn nombres(version: &str) -> Option<Vec<u64>> {
    let parties: Vec<u64> = version.trim().trim_start_matches('v').split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    (!parties.is_empty()).then_some(parties)
}

/// Vrai si `candidate` est une version plus récente que `actuelle`. Une version illisible ne l'est jamais.
pub fn plus_recente(candidate: &str, actuelle: &str) -> bool {
    match (nombres(candidate), nombres(actuelle)) {
        (Some(c), Some(a)) => c > a,
        _ => false,
    }
}

/// Argument du Carnet relancé après une mise à jour : il attend l'arrêt de celui qui l'a lancé.
pub const ARGUMENT_APRES: &str = "--apres-arret";

/// Fin du nom du fichier que Carnet sait installer ici, tel qu'il est lancé.
pub fn cible() -> Option<&'static str> {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some("macos-arm64.zip")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        crate::systeme::appimage().map(|_| "linux-x64.AppImage")
    } else if cfg!(all(windows, target_arch = "x86_64")) {
        portable().map(|_| "windows-x64-portable.zip")
    } else {
        None
    }
}

/// Le programme en cours, s'il est le `Carnet.exe` portable de Windows : un fichier seul, sans le
/// désinstallateur que l'installation pose à côté de lui.
#[cfg_attr(not(windows), allow(dead_code))]
fn portable() -> Option<PathBuf> {
    let programme = std::env::current_exe().ok()?.canonicalize().ok()?;
    let installe = programme.parent()?.join("uninstall.exe").exists();
    (cfg!(windows) && !installe).then_some(programme)
}

/// Lit la réponse de GitHub sur la dernière version. `None` si elle n'est pas plus récente.
pub fn lire(reponse: &Value, actuelle: &str, cible: Option<&str>) -> Option<Disponible> {
    let texte = |cle: &str| reponse.get(cle).and_then(Value::as_str);
    let drapeau = |cle: &str| reponse.get(cle).and_then(Value::as_bool).unwrap_or(false);
    if drapeau("draft") || drapeau("prerelease") {
        return None;
    }
    let version = texte("tag_name")?.trim().trim_start_matches('v').to_string();
    if !plus_recente(&version, actuelle) {
        return None;
    }
    let page = texte("html_url")
        .filter(|u| du_depot(u, "releases/"))
        .map(str::to_string)
        .unwrap_or_else(|| format!("https://github.com/{DEPOT}/releases/"));
    let archive = cible.and_then(|cible| {
        let nom = format!("Carnet-{version}-{cible}");
        let piece = reponse.get("assets")?.as_array()?.iter().find(|a| a.get("name").and_then(Value::as_str) == Some(&nom))?;
        let url = piece.get("browser_download_url")?.as_str()?;
        let empreinte = piece.get("digest")?.as_str()?.strip_prefix("sha256:")?;
        let valide = empreinte.len() == 64 && empreinte.chars().all(|c| c.is_ascii_hexdigit());
        (du_depot(url, "releases/download/") && valide)
            .then(|| Archive { url: url.to_string(), empreinte: empreinte.to_lowercase() })
    });
    Some(Disponible { version, actuelle: actuelle.to_string(), page, archive })
}

fn curl(arguments: &[&str]) -> Resultat<Vec<u8>> {
    let sortie = crate::systeme::commande(crate::systeme::curl())
        .args(["-q", "-sS", "-f", "-L", "--connect-timeout", "15", "-A", "Carnet"])
        .args(arguments)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| Erreur::message(format!("curl introuvable : {e}")))?;
    if !sortie.status.success() {
        return Err(Erreur::message("GitHub est injoignable : vérifiez la connexion, puis réessayez"));
    }
    Ok(sortie.stdout)
}

/// Demande à GitHub s'il existe une version plus récente que celle-ci.
pub fn chercher() -> Resultat<Option<Disponible>> {
    let base = std::env::var(crate::partage::VARIABLE_API).ok().filter(|v| !v.is_empty());
    let essai = base.is_some();
    let url = format!("{}/repos/{DEPOT}/releases/latest", base.as_deref().unwrap_or("https://api.github.com"));
    let mut arguments = vec!["--max-time", "20", "-H", "Accept: application/vnd.github+json"];
    if !essai {
        arguments.extend(["--proto", "=https", "--proto-redir", "=https"]);
    }
    arguments.push(&url);
    let reponse: Value =
        serde_json::from_slice(&curl(&arguments)?).map_err(|_| Erreur::message("réponse de GitHub incompréhensible"))?;
    Ok(lire(&reponse, VERSION, cible()))
}

fn empreinte(fichier: &Path) -> Resultat<String> {
    use std::io::Read;
    let mut lecteur = std::fs::File::open(fichier)?;
    let mut calcul = Sha256::new();
    let mut tampon = [0u8; 65536];
    loop {
        let lus = lecteur.read(&mut tampon)?;
        if lus == 0 {
            break;
        }
        calcul.update(&tampon[..lus]);
    }
    Ok(calcul.finalize().iter().map(|o| format!("{o:02x}")).collect())
}

/// Dossier `.app` d'où tourne Carnet, s'il tourne bien depuis une application installée.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn application() -> Resultat<PathBuf> {
    let binaire = std::env::current_exe()?.canonicalize()?;
    binaire
        .ancestors()
        .nth(3)
        .filter(|a| a.extension().is_some_and(|e| e == "app") && binaire.starts_with(a.join("Contents").join("MacOS")))
        .map(Path::to_path_buf)
        .ok_or_else(|| Erreur::message("Carnet ne tourne pas depuis une application installée : téléchargez la version à la main"))
}

#[cfg_attr(target_os = "linux", allow(dead_code))]
fn outil(programme: &str, arguments: &[&std::ffi::OsStr]) -> Resultat<String> {
    let sortie = crate::systeme::commande(programme).args(arguments).stdin(Stdio::null()).output()?;
    if !sortie.status.success() {
        return Err(Erreur::message(format!("{programme} a échoué : {}", String::from_utf8_lossy(&sortie.stderr).trim())));
    }
    Ok(String::from_utf8_lossy(&sortie.stdout).trim().to_string())
}

/// Vrai si l'adresse est celle du dépôt de Carnet, sous l'un de ses noms, et continue par `suite`.
fn du_depot(adresse: &str, suite: &str) -> bool {
    DEPOTS.iter().any(|depot| adresse.starts_with(&format!("https://github.com/{depot}/{suite}")))
}

/// L'archive de cette version, si elle est bien plus récente et hébergée sur la page des versions.
fn archive_sure(disponible: &Disponible) -> Resultat<&Archive> {
    let archive = disponible
        .archive
        .as_ref()
        .ok_or_else(|| Erreur::message("cette version ne s'installe pas depuis Carnet : téléchargez-la depuis sa page"))?;
    if !plus_recente(&disponible.version, VERSION) || !du_depot(&archive.url, "releases/download/") {
        return Err(Erreur::message("cette version n'est pas installable"));
    }
    Ok(archive)
}

/// Dossier de travail à côté de `cible`, pour que le remplacement soit un simple renommage.
fn atelier_pres_de(cible: &Path) -> Resultat<tempfile::TempDir> {
    let parent = cible.parent().ok_or_else(|| Erreur::message("emplacement de l'application inconnu"))?;
    tempfile::Builder::new().prefix(".carnet-maj-").tempdir_in(parent).map_err(|e| {
        Erreur::message(format!("impossible d'écrire dans {} ({e}) : installez la version à la main", parent.display()))
    })
}

/// Télécharge l'archive dans `fichier` et compare son empreinte à celle que GitHub annonce.
fn telecharger(archive: &Archive, fichier: &Path) -> Resultat<()> {
    curl(&["--proto", "=https", "--proto-redir", "=https", "--max-time", "600", "-o", &fichier.to_string_lossy(), &archive.url])?;
    if empreinte(fichier)? != archive.empreinte {
        return Err(Erreur::message("le fichier téléchargé ne correspond pas à l'empreinte annoncée par GitHub : rien n'a été installé"));
    }
    Ok(())
}

/// Met `nouvelle` à la place de `cible`, mise de côté dans `ancienne`. Si la mise en place
/// échoue, l'application d'origine retrouve sa place.
fn remplacer(cible: &Path, nouvelle: &Path, ancienne: &Path) -> Resultat<()> {
    std::fs::rename(cible, ancienne)?;
    if let Err(e) = std::fs::rename(nouvelle, cible) {
        let _ = std::fs::rename(ancienne, cible);
        return Err(e.into());
    }
    Ok(())
}

/// Vrai si le fichier commence comme le programme attendu sur ce système : une AppImage (un
/// programme ELF marqué `AI`, version 2) ou un programme Windows (`MZ`).
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn commence_comme(fichier: &Path, appimage: bool) -> Resultat<bool> {
    use std::io::Read;
    let mut debut = [0u8; 11];
    let lus = std::fs::File::open(fichier)?.read(&mut debut)?;
    let debut = &debut[..lus];
    Ok(if appimage { debut.starts_with(b"\x7fELF") && debut.get(8..11) == Some(b"AI\x02") } else { debut.starts_with(b"MZ") })
}

/// Télécharge la version, la vérifie et la met à la place de l'application en cours.
/// L'application en cours continue de tourner ; la nouvelle prend effet au prochain lancement.
/// Renvoie le chemin de l'application.
#[cfg(target_os = "macos")]
pub fn installer(disponible: &Disponible) -> Resultat<PathBuf> {
    let archive = archive_sure(disponible)?;
    let application = application()?;
    let atelier = atelier_pres_de(&application)?;
    let zip = atelier.path().join("carnet.zip");
    telecharger(archive, &zip)?;
    let extrait = atelier.path().join("extrait");
    outil("/usr/bin/ditto", &["-x".as_ref(), "-k".as_ref(), zip.as_os_str(), extrait.as_os_str()])?;
    let nouvelle = extrait.join("Carnet.app");
    if !nouvelle.is_dir() || nouvelle.is_symlink() {
        return Err(Erreur::message("l'archive ne contient pas l'application attendue : rien n'a été installé"));
    }
    outil("/usr/bin/codesign", &["--verify".as_ref(), "--deep".as_ref(), "--strict".as_ref(), nouvelle.as_os_str()])
        .map_err(|_| Erreur::message("l'application téléchargée est abîmée (signature invalide) : rien n'a été installé"))?;
    let fiche = nouvelle.join("Contents").join("Info.plist");
    let lue = |cle: &str| outil("/usr/bin/plutil", &["-extract".as_ref(), cle.as_ref(), "raw".as_ref(), fiche.as_os_str()]);
    if lue("CFBundleIdentifier")? != IDENTIFIANT || lue("CFBundleShortVersionString")? != disponible.version {
        return Err(Erreur::message("l'archive ne contient pas la version annoncée : rien n'a été installé"));
    }
    remplacer(&application, &nouvelle, &atelier.path().join("ancienne.app"))?;
    Ok(application)
}

/// Sous Linux, l'AppImage est un seul fichier : le nouveau prend sa place. Celui qui tourne reste
/// lisible jusqu'à son arrêt, même retiré du dossier.
#[cfg(target_os = "linux")]
pub fn installer(disponible: &Disponible) -> Resultat<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    let archive = archive_sure(disponible)?;
    let appimage = crate::systeme::appimage()
        .ok_or_else(|| Erreur::message("cette version ne s'installe pas depuis Carnet : téléchargez-la depuis sa page"))?;
    // `APPIMAGE` vient de l'environnement : seul un fichier qui est bien une AppImage est remplacé.
    if !commence_comme(&appimage, true)? {
        return Err(Erreur::message("Carnet ne tourne pas depuis une application installée : téléchargez la version à la main"));
    }
    let atelier = atelier_pres_de(&appimage)?;
    let nouvelle = atelier.path().join("Carnet.AppImage");
    telecharger(archive, &nouvelle)?;
    if !commence_comme(&nouvelle, true)? {
        return Err(Erreur::message("l'archive ne contient pas l'application attendue : rien n'a été installé"));
    }
    std::fs::set_permissions(&nouvelle, std::fs::Permissions::from_mode(0o755))?;
    remplacer(&appimage, &nouvelle, &atelier.path().join("ancienne"))?;
    Ok(appimage)
}

/// Sous Windows, le programme portable qui tourne ne peut pas être effacé, mais il peut changer
/// de nom : il est mis de côté sous le nom `Carnet.ancienne`, retiré au lancement suivant.
#[cfg(windows)]
pub fn installer(disponible: &Disponible) -> Resultat<PathBuf> {
    let archive = archive_sure(disponible)?;
    let programme =
        portable().ok_or_else(|| Erreur::message("cette version ne s'installe pas depuis Carnet : téléchargez-la depuis sa page"))?;
    let atelier = atelier_pres_de(&programme)?;
    let zip = atelier.path().join("carnet.zip");
    telecharger(archive, &zip)?;
    let extrait = atelier.path().join("extrait");
    std::fs::create_dir(&extrait)?;
    // Le `tar` fourni avec Windows lit les archives zip.
    let racine = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let tar = racine.join("System32").join("tar.exe");
    outil(&tar.to_string_lossy(), &["-xf".as_ref(), zip.as_os_str(), "-C".as_ref(), extrait.as_os_str()])?;
    let nouvelle = extrait.join("Carnet.exe");
    if !nouvelle.is_file() || nouvelle.is_symlink() || !commence_comme(&nouvelle, false)? {
        return Err(Erreur::message("l'archive ne contient pas l'application attendue : rien n'a été installé"));
    }
    let ancienne = mise_de_cote(&programme);
    let _ = std::fs::remove_file(&ancienne);
    remplacer(&programme, &nouvelle, &ancienne)?;
    Ok(programme)
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
pub fn installer(_disponible: &Disponible) -> Resultat<PathBuf> {
    Err(Erreur::message("cette version ne s'installe pas depuis Carnet : téléchargez-la depuis sa page"))
}

/// Nom sous lequel le programme remplacé attend d'être retiré.
#[cfg_attr(not(windows), allow(dead_code))]
fn mise_de_cote(programme: &Path) -> PathBuf {
    programme.with_extension("ancienne")
}

/// Au lancement sous Windows : retire le programme mis de côté par la dernière mise à jour.
pub fn nettoyer() {
    if let Some(programme) = portable() {
        let _ = std::fs::remove_file(mise_de_cote(&programme));
    }
}

/// Rouvre l'application dès que ce processus s'est arrêté.
#[cfg(target_os = "macos")]
pub fn rouvrir_apres_arret() -> Resultat<()> {
    let application = application()?;
    let script = "while /bin/kill -0 \"$1\" 2>/dev/null; do /bin/sleep 0.2; done; /usr/bin/open \"$2\"";
    crate::systeme::commande("/bin/sh")
        .args(["-c", script, "sh", &std::process::id().to_string()])
        .arg(&application)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(())
}

/// Entrée standard du Carnet relancé, gardée ouverte jusqu'à l'arrêt de celui-ci.
#[cfg(not(target_os = "macos"))]
static TEMOIN: std::sync::Mutex<Option<std::process::ChildStdin>> = std::sync::Mutex::new(None);

/// Ce que l'AppImage en cours a réglé pour elle-même : la suivante ne doit pas en hériter.
#[cfg(not(target_os = "macos"))]
const REGLAGES_APPIMAGE: [&str; 13] = [
    "APPDIR",
    "APPIMAGE",
    "ARGV0",
    "OWD",
    "GTK_DATA_PREFIX",
    "GTK_THEME",
    "GSETTINGS_SCHEMA_DIR",
    "GI_TYPELIB_PATH",
    "GIO_MODULE_DIR",
    "GTK_EXE_PREFIX",
    "GTK_PATH",
    "GTK_IM_MODULE_FILE",
    "GDK_PIXBUF_MODULE_FILE",
];

/// Lance tout de suite le nouveau Carnet, qui attend l'arrêt de celui-ci avant de s'ouvrir : son
/// entrée standard reste ouverte tant que ce processus tourne, et se ferme avec lui.
#[cfg(not(target_os = "macos"))]
pub fn rouvrir_apres_arret() -> Resultat<()> {
    let programme = match crate::systeme::appimage() {
        Some(appimage) => appimage,
        None => std::env::current_exe()?,
    };
    let mut commande = crate::systeme::commande(&programme);
    commande.arg(ARGUMENT_APRES).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
    if cfg!(target_os = "linux") {
        for reglage in REGLAGES_APPIMAGE {
            commande.env_remove(reglage);
        }
    }
    *TEMOIN.lock().unwrap() = commande.spawn()?.stdin.take();
    Ok(())
}

/// Dans le Carnet relancé après une mise à jour : attend que celui qui l'a lancé se soit arrêté,
/// c'est-à-dire que l'entrée standard se ferme. L'attente est bornée : Carnet s'ouvre de toute façon.
pub fn attendre_l_arret_precedent() {
    if !std::env::args().any(|a| a == ARGUMENT_APRES) {
        return;
    }
    let (fini, attente) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink());
        let _ = fini.send(());
    });
    let _ = attente.recv_timeout(std::time::Duration::from_secs(60));
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn reponse(version: &str) -> Value {
        json!({
            "tag_name": format!("v{version}"),
            "draft": false,
            "prerelease": false,
            "html_url": format!("https://github.com/cchopin/calepin/releases/tag/v{version}"),
            "assets": [
                {
                    "name": format!("Carnet-{version}-macos-arm64.zip"),
                    "browser_download_url": format!("https://github.com/cchopin/calepin/releases/download/v{version}/Carnet-{version}-macos-arm64.zip"),
                    "digest": format!("sha256:{}", "AB".repeat(32)),
                },
                { "name": format!("Carnet-{version}-windows-x64-portable.zip"), "browser_download_url": "https://exemple.invalid/x.zip" },
            ],
        })
    }

    #[test]
    fn compare_les_versions_comme_des_nombres() {
        assert!(plus_recente("0.5.10", "0.5.9"));
        assert!(plus_recente("v1.0.0", "0.9.9"));
        assert!(plus_recente("0.6", "0.5.4"));
        assert!(!plus_recente("0.5.4", "0.5.4"));
        assert!(!plus_recente("0.5.3", "0.5.4"));
        assert!(!plus_recente("bientot", "0.5.4"));
        assert!(!plus_recente("0.5.5-beta", "0.5.4"));
    }

    #[test]
    fn propose_la_version_plus_recente_avec_son_archive() {
        let d = lire(&reponse("0.6.0"), "0.5.4", Some("macos-arm64.zip")).unwrap();
        assert_eq!(d.version, "0.6.0");
        assert_eq!(d.actuelle, "0.5.4");
        assert_eq!(d.page, "https://github.com/cchopin/calepin/releases/tag/v0.6.0");
        let archive = d.archive.unwrap();
        assert!(archive.url.ends_with("/v0.6.0/Carnet-0.6.0-macos-arm64.zip"));
        assert_eq!(archive.empreinte, "ab".repeat(32));
    }

    #[test]
    fn ne_propose_rien_sans_version_plus_recente() {
        assert_eq!(lire(&reponse("0.5.4"), "0.5.4", Some("macos-arm64.zip")), None);
        assert_eq!(lire(&reponse("0.5.0"), "0.5.4", Some("macos-arm64.zip")), None);
        let mut brouillon = reponse("0.6.0");
        brouillon["prerelease"] = json!(true);
        assert_eq!(lire(&brouillon, "0.5.4", Some("macos-arm64.zip")), None);
        assert_eq!(lire(&json!({ "message": "Not Found" }), "0.5.4", Some("macos-arm64.zip")), None);
    }

    #[test]
    fn renvoie_a_la_page_quand_l_archive_n_est_pas_sure() {
        // Pas d'archive pour ce système.
        assert_eq!(lire(&reponse("0.6.0"), "0.5.4", None).unwrap().archive, None);
        assert_eq!(lire(&reponse("0.6.0"), "0.5.4", Some("linux-x64.rpm")).unwrap().archive, None);
        // Archive hébergée ailleurs que sur la page des versions du dépôt.
        let mut ailleurs = reponse("0.6.0");
        ailleurs["assets"][0]["browser_download_url"] = json!("https://exemple.invalid/Carnet-0.6.0-macos-arm64.zip");
        ailleurs["html_url"] = json!("https://exemple.invalid/");
        let d = lire(&ailleurs, "0.5.4", Some("macos-arm64.zip")).unwrap();
        assert_eq!(d.archive, None);
        assert_eq!(d.page, "https://github.com/cchopin/calepin/releases/");
        // Empreinte absente ou mal formée.
        let mut sans = reponse("0.6.0");
        sans["assets"][0]["digest"] = json!("sha256:xyz");
        assert_eq!(lire(&sans, "0.5.4", Some("macos-arm64.zip")).unwrap().archive, None);
    }

    #[test]
    fn accepte_le_depot_sous_son_futur_nom_et_aucun_autre() {
        let sous = |depot: &str| {
            let mut fiche = reponse("0.6.0");
            fiche["html_url"] = json!(format!("https://github.com/{depot}/releases/tag/v0.6.0"));
            fiche["assets"][0]["browser_download_url"] =
                json!(format!("https://github.com/{depot}/releases/download/v0.6.0/Carnet-0.6.0-macos-arm64.zip"));
            lire(&fiche, "0.5.4", Some("macos-arm64.zip")).unwrap()
        };
        let renomme = sous("cchopin/carnet");
        assert!(renomme.archive.is_some());
        assert_eq!(renomme.page, "https://github.com/cchopin/carnet/releases/tag/v0.6.0");
        // Un nom qui commence pareil, ou un autre compte, ne passe pas.
        for depot in ["cchopin/carnet-aws", "cchopin/carnetx", "autre/carnet", "cchopin/calepin.evil"] {
            let ailleurs = sous(depot);
            assert_eq!(ailleurs.archive, None, "{depot}");
            assert_eq!(ailleurs.page, "https://github.com/cchopin/calepin/releases/", "{depot}");
        }
    }

    #[test]
    fn calcule_l_empreinte_d_un_fichier() {
        let d = tempfile::tempdir().unwrap();
        let fichier = d.path().join("f");
        std::fs::write(&fichier, "abc").unwrap();
        assert_eq!(empreinte(&fichier).unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn propose_l_appimage_et_le_programme_portable() {
        let mut reponse = reponse("0.7.0");
        // La fiche d'exemple porte un fichier Windows hébergé ailleurs : il laisse la place au vrai.
        reponse["assets"].as_array_mut().unwrap().truncate(1);
        for nom in ["Carnet-0.7.0-linux-x64.AppImage", "Carnet-0.7.0-windows-x64-portable.zip"] {
            reponse["assets"].as_array_mut().unwrap().push(json!({
                "name": nom,
                "browser_download_url": format!("https://github.com/cchopin/calepin/releases/download/v0.7.0/{nom}"),
                "digest": format!("sha256:{}", "ef".repeat(32)),
            }));
        }
        let pour = |cible: &str| lire(&reponse, "0.6.2", Some(cible)).unwrap().archive.unwrap().url;
        assert!(pour("linux-x64.AppImage").ends_with("/Carnet-0.7.0-linux-x64.AppImage"));
        assert!(pour("windows-x64-portable.zip").ends_with("/Carnet-0.7.0-windows-x64-portable.zip"));
    }

    #[test]
    fn remplace_l_application_et_la_remet_si_la_nouvelle_manque() {
        let d = tempfile::tempdir().unwrap();
        let (cible, nouvelle, ancienne) = (d.path().join("Carnet"), d.path().join("neuf"), d.path().join("ancienne"));
        std::fs::write(&cible, "un").unwrap();
        // Rien à mettre en place : l'application d'origine retrouve sa place.
        assert!(remplacer(&cible, &nouvelle, &ancienne).is_err());
        assert_eq!(std::fs::read_to_string(&cible).unwrap(), "un");
        assert!(!ancienne.exists());
        std::fs::write(&nouvelle, "deux").unwrap();
        remplacer(&cible, &nouvelle, &ancienne).unwrap();
        assert_eq!(std::fs::read_to_string(&cible).unwrap(), "deux");
        assert_eq!(std::fs::read_to_string(&ancienne).unwrap(), "un");
        assert_eq!(mise_de_cote(Path::new("C:/Outils/Carnet.exe")), Path::new("C:/Outils/Carnet.ancienne"));
    }

    #[test]
    fn reconnait_une_appimage_et_un_programme_windows_a_leur_debut() {
        let d = tempfile::tempdir().unwrap();
        let fichier = d.path().join("f");
        std::fs::write(&fichier, b"\x7fELF\x02\x01\x01\x00AI\x02\x00suite").unwrap();
        assert!(commence_comme(&fichier, true).unwrap() && !commence_comme(&fichier, false).unwrap());
        // Un programme ELF ordinaire n'est pas une AppImage.
        std::fs::write(&fichier, b"\x7fELF\x02\x01\x01\x00\x00\x00\x00\x00").unwrap();
        assert!(!commence_comme(&fichier, true).unwrap());
        std::fs::write(&fichier, b"MZ\x90\x00").unwrap();
        assert!(commence_comme(&fichier, false).unwrap() && !commence_comme(&fichier, true).unwrap());
        std::fs::write(&fichier, b"<html>").unwrap();
        assert!(!commence_comme(&fichier, true).unwrap() && !commence_comme(&fichier, false).unwrap());
    }

    /// L'archive « -en » n'est publiée que pour les versions anglaises d'avant la 0.6.
    #[test]
    fn ignore_l_archive_des_anciennes_versions_anglaises() {
        let mut reponse = reponse("0.6.0");
        let ancienne = json!({
            "name": "Carnet-0.6.0-macos-arm64-en.zip",
            "browser_download_url": "https://github.com/cchopin/calepin/releases/download/v0.6.0/Carnet-0.6.0-macos-arm64-en.zip",
            "digest": format!("sha256:{}", "cd".repeat(32)),
        });
        reponse["assets"].as_array_mut().unwrap().insert(0, ancienne);
        let archive = lire(&reponse, "0.5.13", Some("macos-arm64.zip")).unwrap().archive.unwrap();
        assert!(archive.url.ends_with("-macos-arm64.zip"));
    }
}
