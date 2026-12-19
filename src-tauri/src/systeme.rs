//! Ce qui change d'un système à l'autre : lancement des programmes, fichiers réservés à
//! l'utilisateur, coffre des secrets (Trousseau de macOS, Gestionnaire d'identification de Windows,
//! trousseau du bureau sous Linux).

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::erreur::Resultat;

/// Prépare le lancement d'un programme. Sous Windows, aucune fenêtre de console ne s'ouvre.
pub fn commande(programme: impl AsRef<OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut commande = Command::new(programme);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        commande.creation_flags(CREATE_NO_WINDOW);
    }
    commande
}

/// Programme `curl` du système, jamais celui que le `PATH` proposerait.
pub fn curl() -> PathBuf {
    #[cfg(windows)]
    {
        let racine = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        racine.join("System32").join("curl.exe")
    }
    #[cfg(not(windows))]
    {
        PathBuf::from("/usr/bin/curl")
    }
}

/// Commande `ssh` que Git doit employer : jamais de question posée dans un terminal invisible.
/// Sous Windows, le `ssh` du système est préféré : c'est lui qui parle à l'agent SSH de Windows.
pub fn commande_ssh() -> String {
    const OPTIONS: &str = "-o BatchMode=yes -o ConnectTimeout=15";
    #[cfg(windows)]
    {
        let racine = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        let ssh = racine.join("System32").join("OpenSSH").join("ssh.exe");
        if ssh.is_file() {
            return format!("'{}' {OPTIONS}", pour_git(&ssh));
        }
    }
    format!("ssh {OPTIONS}")
}

/// Chemin tel que Git et son interpréteur de commandes le lisent : barres obliques partout,
/// sans le préfixe `\\?\` des chemins longs de Windows.
pub fn pour_git(chemin: &Path) -> String {
    let texte = chemin.to_string_lossy();
    if cfg!(windows) {
        texte.strip_prefix(r"\\?\").unwrap_or(&texte).replace('\\', "/")
    } else {
        texte.into_owned()
    }
}

/// Système pour lequel Carnet est compilé : il décide du vocabulaire et du nom des touches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Systeme {
    Mac,
    Windows,
    Linux,
}

pub const ICI: Systeme = if cfg!(target_os = "macos") {
    Systeme::Mac
} else if cfg!(windows) {
    Systeme::Windows
} else {
    Systeme::Linux
};

/// Fichier AppImage d'où tourne Carnet sous Linux, donné par `APPIMAGE`. Une AppImage tourne
/// depuis un dossier monté le temps de la session : c'est ce fichier qu'il faut relancer ou remplacer.
pub fn appimage() -> Option<PathBuf> {
    let fichier = std::env::var_os("APPIMAGE").map(PathBuf::from).filter(|_| cfg!(target_os = "linux"))?;
    (fichier.is_absolute() && fichier.is_file()).then(|| fichier.canonicalize().ok()).flatten()
}

/// L'ordinateur de l'utilisateur, dans les messages.
pub const CET_ORDINATEUR: &str = if cfg!(target_os = "macos") { "ce Mac" } else { "ce PC" };

/// Assistant d'identification de Git : il range les identifiants https dans le coffre du système.
/// macOS et Git pour Windows fournissent le leur. Sous Linux aucun n'est installé partout :
/// Carnet tient ce rôle lui-même (`carnet identifiants`, voir `identifiants.rs`).
pub fn assistant_git(programme: Option<&Path>) -> String {
    match (ICI, programme) {
        (Systeme::Mac, _) => "credential.helper=osxkeychain".to_string(),
        (Systeme::Windows, _) => "credential.helper=manager".to_string(),
        (Systeme::Linux, Some(programme)) => {
            // « ! » : Git lit la suite comme une commande, ce qui permet les guillemets autour du chemin.
            format!("credential.helper=!'{}' identifiants", pour_git(programme).replace('\'', "'\\''"))
        }
        // Sans programme connu, aucun assistant : Git échoue au lieu de poser une question.
        (Systeme::Linux, None) => "credential.helper=".to_string(),
    }
}

/// Crée un dossier que l'utilisateur est seul à pouvoir lire. Sous Windows, le dossier temporaire
/// est déjà propre à la session.
pub fn creer_dossier_prive(dossier: &Path) -> std::io::Result<()> {
    #[allow(unused_mut)]
    let mut constructeur = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        constructeur.mode(0o700);
    }
    constructeur.create(dossier)
}

/// Ouvre un fichier vide que l'utilisateur est seul à pouvoir lire, même s'il existait déjà avec
/// des droits plus larges.
pub fn creer_fichier_prive(chemin: &Path) -> std::io::Result<fs::File> {
    let fichier = reserver(fs::OpenOptions::new().write(true).create(true).truncate(true)).open(chemin)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fichier.set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    Ok(fichier)
}

/// Réserve à l'utilisateur le fichier que ces options vont créer.
pub fn reserver(options: &mut fs::OpenOptions) -> &mut fs::OpenOptions {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options
}

/// Vrai si le fichier porte un droit d'exécution. Windows n'a pas cette notion : l'extension décide.
pub fn droit_d_execution(fichier: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(fichier).is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    {
        let _ = fichier;
        false
    }
}

/// Coffre des secrets du système. Les appelants vérifient la forme du secret : sous macOS il
/// est écrit dans une commande lue par `security`.
pub mod coffre {
    use super::*;
    use crate::erreur::Erreur;

    #[cfg(target_os = "macos")]
    mod natif {
        use super::*;
        use std::io::Write;
        use std::process::Stdio;

        const SECURITY: &str = "/usr/bin/security";

        pub fn lire(service: &str, compte: &str) -> Resultat<Option<String>> {
            let sortie = Command::new(SECURITY)
                .args(["find-generic-password", "-s", service, "-a", compte, "-w"])
                .stdin(Stdio::null())
                .output()
                .map_err(|e| Erreur::message(format!("Trousseau inaccessible : {e}")))?;
            if sortie.status.success() {
                Ok(Some(String::from_utf8_lossy(&sortie.stdout).trim().to_string()))
            } else if sortie.status.code() == Some(44) {
                Ok(None) // élément absent
            } else {
                Err(Erreur::message(format!(
                    "lecture du Trousseau refusée : {}",
                    String::from_utf8_lossy(&sortie.stderr).trim()
                )))
            }
        }

        pub fn ecrire(service: &str, compte: &str, secret: &str) -> Resultat<()> {
            // Le secret est donné sur l'entrée standard : il n'apparaît pas dans la liste des processus.
            let mut enfant = Command::new(SECURITY)
                .arg("-i")
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| Erreur::message(format!("Trousseau inaccessible : {e}")))?;
            if let Some(mut entree) = enfant.stdin.take() {
                writeln!(entree, "add-generic-password -U -s {service} -a {compte} -w {secret}")?;
            }
            enfant.wait()?;
            Ok(())
        }

        pub fn supprimer(service: &str, compte: &str) {
            let _ = Command::new(SECURITY)
                .args(["delete-generic-password", "-s", service, "-a", compte])
                .stdin(Stdio::null())
                .output();
        }
    }

    #[cfg(windows)]
    mod natif {
        use super::*;

        fn entree(service: &str, compte: &str) -> Resultat<keyring::Entry> {
            keyring::Entry::new(service, compte)
                .map_err(|e| Erreur::message(format!("Gestionnaire d'identification inaccessible : {e}")))
        }

        pub fn lire(service: &str, compte: &str) -> Resultat<Option<String>> {
            match entree(service, compte)?.get_password() {
                Ok(secret) => Ok(Some(secret.trim().to_string())),
                Err(keyring::Error::NoEntry) => Ok(None),
                Err(e) => Err(Erreur::message(format!("lecture du Gestionnaire d'identification refusée : {e}"))),
            }
        }

        pub fn ecrire(service: &str, compte: &str, secret: &str) -> Resultat<()> {
            entree(service, compte)?
                .set_password(secret)
                .map_err(|e| Erreur::message(format!("écriture dans le Gestionnaire d'identification refusée : {e}")))
        }

        pub fn supprimer(service: &str, compte: &str) {
            if let Ok(entree) = entree(service, compte) {
                let _ = entree.delete_credential();
            }
        }
    }

    // Sous Linux, le trousseau est un service du bureau (GNOME Keyring, KWallet), joint par le
    // Secret Service de D-Bus : il peut manquer ou être fermé, et le message le dit.
    #[cfg(target_os = "linux")]
    mod natif {
        use super::*;

        fn entree(service: &str, compte: &str) -> Resultat<keyring::Entry> {
            keyring::Entry::new(service, compte).map_err(|e| {
                Erreur::message(format!("trousseau du bureau inaccessible (GNOME Keyring ou KWallet doit être ouvert) : {e}"))
            })
        }

        pub fn lire(service: &str, compte: &str) -> Resultat<Option<String>> {
            match entree(service, compte)?.get_password() {
                Ok(secret) => Ok(Some(secret.trim().to_string())),
                Err(keyring::Error::NoEntry) => Ok(None),
                Err(e) => Err(Erreur::message(format!(
                    "lecture du trousseau du bureau refusée (GNOME Keyring ou KWallet doit être ouvert) : {e}"
                ))),
            }
        }

        pub fn ecrire(service: &str, compte: &str, secret: &str) -> Resultat<()> {
            entree(service, compte)?.set_password(secret).map_err(|e| {
                Erreur::message(format!(
                    "écriture dans le trousseau du bureau refusée (GNOME Keyring ou KWallet doit être ouvert) : {e}"
                ))
            })
        }

        pub fn supprimer(service: &str, compte: &str) {
            if let Ok(entree) = entree(service, compte) {
                let _ = entree.delete_credential();
            }
        }
    }

    #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
    mod natif {
        use super::*;

        const ABSENT: &str = "aucun coffre de secrets n'est pris en charge sur ce système";

        pub fn lire(_: &str, _: &str) -> Resultat<Option<String>> {
            Err(Erreur::message(ABSENT))
        }

        pub fn ecrire(_: &str, _: &str, _: &str) -> Resultat<()> {
            Err(Erreur::message(ABSENT))
        }

        pub fn supprimer(_: &str, _: &str) {}
    }

    pub use natif::{ecrire, lire, supprimer};

    /// Nom du coffre, pour les messages.
    pub const NOM: &str = if cfg!(windows) { "Gestionnaire d'identification" } else { "Trousseau" };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chemin_pour_git() {
        if cfg!(windows) {
            assert_eq!(pour_git(Path::new(r"\\?\C:\Users\moi\Carnet\carnet.exe")), "C:/Users/moi/Carnet/carnet.exe");
        } else {
            assert_eq!(pour_git(Path::new("/Applications/Carnet.app")), "/Applications/Carnet.app");
        }
    }

    #[test]
    fn dossier_et_fichier_reserves() {
        let d = tempfile::tempdir().unwrap();
        let dossier = d.path().join("prive");
        creer_dossier_prive(&dossier).unwrap();
        let fichier = dossier.join("cle");
        reserver(fs::OpenOptions::new().write(true).create_new(true)).open(&fichier).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(&dossier).unwrap().permissions().mode() & 0o777, 0o700);
            assert_eq!(fs::metadata(&fichier).unwrap().permissions().mode() & 0o777, 0o600);
        }
        assert!(!droit_d_execution(&fichier));
    }
}
