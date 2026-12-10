//! Nouvelles versions : Carnet demande à GitHub quelle est la dernière version publiée et,
//! si l'utilisateur le veut, la télécharge et remplace l'application.
//!
//! Rien ne s'installe sans un clic. La requête ne porte ni token ni donnée de l'utilisateur.
//! L'archive vient de la page des versions du dépôt, en https ; son empreinte SHA-256 est
//! comparée à celle que GitHub annonce. La signature étant ad hoc, l'authenticité repose sur
//! GitHub et sur le compte qui publie, pas sur une clé de signature propre à Carnet.

use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::erreur::{Erreur, Resultat};

const DEPOT: &str = "cchopin/calepin";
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

/// Suffixe des archives que Carnet sait installer sur ce système.
pub fn cible() -> Option<&'static str> {
    cible_de(crate::langue::ORIGINE)
}

/// La version anglaise se met à jour avec l'archive anglaise, quel que soit le réglage de langue.
fn cible_de(origine: crate::langue::Langue) -> Option<&'static str> {
    let nom = match origine {
        crate::langue::Langue::Fr => "macos-arm64",
        crate::langue::Langue::En => "macos-arm64-en",
    };
    (cfg!(target_os = "macos") && cfg!(target_arch = "aarch64")).then_some(nom)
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
    let pages = format!("https://github.com/{DEPOT}/releases/");
    let page = texte("html_url").filter(|u| u.starts_with(&pages)).map(str::to_string).unwrap_or(pages.clone());
    let archive = cible.and_then(|cible| {
        let nom = format!("Carnet-{version}-{cible}.zip");
        let piece = reponse.get("assets")?.as_array()?.iter().find(|a| a.get("name").and_then(Value::as_str) == Some(&nom))?;
        let url = piece.get("browser_download_url")?.as_str()?;
        let empreinte = piece.get("digest")?.as_str()?.strip_prefix("sha256:")?;
        let valide = empreinte.len() == 64 && empreinte.chars().all(|c| c.is_ascii_hexdigit());
        (url.starts_with(&format!("{pages}download/")) && valide)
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

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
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

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn outil(programme: &str, arguments: &[&std::ffi::OsStr]) -> Resultat<String> {
    let sortie = crate::systeme::commande(programme).args(arguments).stdin(Stdio::null()).output()?;
    if !sortie.status.success() {
        return Err(Erreur::message(format!("{programme} a échoué : {}", String::from_utf8_lossy(&sortie.stderr).trim())));
    }
    Ok(String::from_utf8_lossy(&sortie.stdout).trim().to_string())
}

/// Télécharge la version, la vérifie et la met à la place de l'application en cours.
/// L'application en cours continue de tourner ; la nouvelle prend effet au prochain lancement.
/// Renvoie le chemin de l'application.
#[cfg(target_os = "macos")]
pub fn installer(disponible: &Disponible) -> Resultat<PathBuf> {
    let archive = disponible
        .archive
        .as_ref()
        .ok_or_else(|| Erreur::message("cette version ne s'installe pas depuis Carnet : téléchargez-la depuis sa page"))?;
    if !plus_recente(&disponible.version, VERSION) || !archive.url.starts_with(&format!("https://github.com/{DEPOT}/releases/download/")) {
        return Err(Erreur::message("cette version n'est pas installable"));
    }
    let application = application()?;
    let parent = application.parent().ok_or_else(|| Erreur::message("emplacement de l'application inconnu"))?;
    // À côté de l'application, pour que le remplacement soit un simple renommage.
    let atelier = tempfile::Builder::new().prefix(".carnet-maj-").tempdir_in(parent).map_err(|e| {
        Erreur::message(format!("impossible d'écrire dans {} ({e}) : installez la version à la main", parent.display()))
    })?;
    let zip = atelier.path().join("carnet.zip");
    curl(&["--proto", "=https", "--proto-redir", "=https", "--max-time", "600", "-o", &zip.to_string_lossy(), &archive.url])?;
    if empreinte(&zip)? != archive.empreinte {
        return Err(Erreur::message("le fichier téléchargé ne correspond pas à l'empreinte annoncée par GitHub : rien n'a été installé"));
    }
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
    let ancienne = atelier.path().join("ancienne.app");
    std::fs::rename(&application, &ancienne)?;
    if let Err(e) = std::fs::rename(&nouvelle, &application) {
        // L'application d'origine est remise en place.
        let _ = std::fs::rename(&ancienne, &application);
        return Err(e.into());
    }
    Ok(application)
}

#[cfg(not(target_os = "macos"))]
pub fn installer(_disponible: &Disponible) -> Resultat<PathBuf> {
    Err(Erreur::message("cette version ne s'installe pas depuis Carnet : téléchargez-la depuis sa page"))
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

#[cfg(not(target_os = "macos"))]
pub fn rouvrir_apres_arret() -> Resultat<()> {
    Ok(())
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
        let d = lire(&reponse("0.6.0"), "0.5.4", Some("macos-arm64")).unwrap();
        assert_eq!(d.version, "0.6.0");
        assert_eq!(d.actuelle, "0.5.4");
        assert_eq!(d.page, "https://github.com/cchopin/calepin/releases/tag/v0.6.0");
        let archive = d.archive.unwrap();
        assert!(archive.url.ends_with("/v0.6.0/Carnet-0.6.0-macos-arm64.zip"));
        assert_eq!(archive.empreinte, "ab".repeat(32));
    }

    #[test]
    fn ne_propose_rien_sans_version_plus_recente() {
        assert_eq!(lire(&reponse("0.5.4"), "0.5.4", Some("macos-arm64")), None);
        assert_eq!(lire(&reponse("0.5.0"), "0.5.4", Some("macos-arm64")), None);
        let mut brouillon = reponse("0.6.0");
        brouillon["prerelease"] = json!(true);
        assert_eq!(lire(&brouillon, "0.5.4", Some("macos-arm64")), None);
        assert_eq!(lire(&json!({ "message": "Not Found" }), "0.5.4", Some("macos-arm64")), None);
    }

    #[test]
    fn renvoie_a_la_page_quand_l_archive_n_est_pas_sure() {
        // Pas d'archive pour ce système.
        assert_eq!(lire(&reponse("0.6.0"), "0.5.4", None).unwrap().archive, None);
        assert_eq!(lire(&reponse("0.6.0"), "0.5.4", Some("linux-x64")).unwrap().archive, None);
        // Archive hébergée ailleurs que sur la page des versions du dépôt.
        let mut ailleurs = reponse("0.6.0");
        ailleurs["assets"][0]["browser_download_url"] = json!("https://exemple.invalid/Carnet-0.6.0-macos-arm64.zip");
        ailleurs["html_url"] = json!("https://exemple.invalid/");
        let d = lire(&ailleurs, "0.5.4", Some("macos-arm64")).unwrap();
        assert_eq!(d.archive, None);
        assert_eq!(d.page, "https://github.com/cchopin/calepin/releases/");
        // Empreinte absente ou mal formée.
        let mut sans = reponse("0.6.0");
        sans["assets"][0]["digest"] = json!("sha256:xyz");
        assert_eq!(lire(&sans, "0.5.4", Some("macos-arm64")).unwrap().archive, None);
    }

    #[test]
    fn calcule_l_empreinte_d_un_fichier() {
        let d = tempfile::tempdir().unwrap();
        let fichier = d.path().join("f");
        std::fs::write(&fichier, "abc").unwrap();
        assert_eq!(empreinte(&fichier).unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn la_version_anglaise_prend_l_archive_anglaise() {
        let mut reponse = reponse("0.6.0");
        let anglaise = json!({
            "name": "Carnet-0.6.0-macos-arm64-en.zip",
            "browser_download_url": "https://github.com/cchopin/calepin/releases/download/v0.6.0/Carnet-0.6.0-macos-arm64-en.zip",
            "digest": format!("sha256:{}", "cd".repeat(32)),
        });
        reponse["assets"].as_array_mut().unwrap().push(anglaise);
        let archive = lire(&reponse, "0.5.5", Some("macos-arm64-en")).unwrap().archive.unwrap();
        assert!(archive.url.ends_with("-macos-arm64-en.zip"));
        assert_eq!(archive.empreinte, "cd".repeat(32));
        if let Some(cible) = cible_de(crate::langue::Langue::En) {
            assert_eq!(cible, "macos-arm64-en");
        }
    }
}
