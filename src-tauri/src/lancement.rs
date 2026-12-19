//! Lancement de Carnet à l'ouverture de session : un agent de lancement sous macOS
//! (`~/Library/LaunchAgents/app.carnet.bureau.plist`), une valeur du registre sous Windows, une
//! entrée de démarrage du bureau sous Linux (`~/.config/autostart/app.carnet.bureau.desktop`).
//! Carnet démarre alors sans fenêtre : l'icône de la barre de menus et la capture rapide sont
//! disponibles tout de suite.

use std::fs;
use std::path::{Path, PathBuf};

use crate::erreur::{Erreur, Resultat};
use crate::systeme::Systeme;

const NOM: &str = "app.carnet.bureau.plist";
const NOM_BUREAU: &str = "app.carnet.bureau.desktop";
/// Argument passé par l'agent : démarrer sans montrer la fenêtre.
pub const ARGUMENT_DISCRET: &str = "--discret";
/// Pour les essais : dossier qui remplace `~/Library/LaunchAgents` ou `~/.config/autostart`.
const VARIABLE_ESSAI: &str = "CARNET_LANCEMENT_ESSAI";

fn dossier() -> Resultat<PathBuf> {
    if let Some(essai) = std::env::var_os(VARIABLE_ESSAI).filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(essai));
    }
    if cfg!(target_os = "linux") {
        return Ok(crate::config::dossier_xdg("XDG_CONFIG_HOME", ".config")?.join("autostart"));
    }
    Ok(crate::config::domicile()?.join("Library/LaunchAgents"))
}

fn echapper(texte: &str) -> String {
    texte.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Commande de l'agent. Depuis une application, le lancement passe par `open` : macOS connaît
/// alors Carnet comme une application déjà ouverte, et un clic dans le Dock ne la lance pas
/// une seconde fois.
fn arguments(programme: &Path) -> Vec<String> {
    let paquet = programme.ancestors().nth(3).filter(|p| p.extension().is_some_and(|e| e == "app"));
    match paquet {
        Some(paquet) => vec![
            "/usr/bin/open".to_string(),
            "-g".to_string(),
            paquet.to_string_lossy().into_owned(),
            "--args".to_string(),
            ARGUMENT_DISCRET.to_string(),
        ],
        None => vec![programme.to_string_lossy().into_owned(), ARGUMENT_DISCRET.to_string()],
    }
}

/// Contenu de l'agent pour ce programme.
pub fn agent(programme: &Path) -> String {
    let lignes: String =
        arguments(programme).iter().map(|a| format!("        <string>{}</string>\n", echapper(a))).collect();
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>app.carnet.bureau</string>
    <key>ProgramArguments</key>
    <array>
{lignes}    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>ProcessType</key>
    <string>Interactive</string>
</dict>
</plist>
"#
    )
}

/// Entrée de démarrage d'un bureau Linux pour ce programme. Dans la ligne `Exec`, le chemin est
/// entre guillemets et ses caractères spéciaux sont neutralisés deux fois, comme le veut le format.
pub fn entree_bureau(programme: &Path) -> Resultat<String> {
    let chemin = programme.to_string_lossy();
    if chemin.chars().any(char::is_control) {
        return Err(Erreur::message("le chemin de Carnet contient un caractère inattendu"));
    }
    let mut cite = String::new();
    for c in chemin.chars() {
        match c {
            '"' | '`' | '$' => cite.extend(['\\', '\\', c]),
            '\\' => cite.push_str(r"\\\\"),
            '%' => cite.push_str("%%"),
            _ => cite.push(c),
        }
    }
    Ok(format!(
        "[Desktop Entry]\nType=Application\nName=Carnet\nExec=\"{cite}\" {ARGUMENT_DISCRET}\nX-GNOME-Autostart-enabled=true\n"
    ))
}

fn appliquer_dans(dossier: &Path, programme: &Path, actif: bool, systeme: Systeme) -> Resultat<()> {
    let fichier = dossier.join(if systeme == Systeme::Linux { NOM_BUREAU } else { NOM });
    if !actif {
        return match fs::remove_file(&fichier) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        };
    }
    let voulu = if systeme == Systeme::Linux { entree_bureau(programme)? } else { agent(programme) };
    // Réécrit seulement si l'application a changé de place ou si l'agent manque.
    if fs::read_to_string(&fichier).is_ok_and(|actuel| actuel == voulu) {
        return Ok(());
    }
    fs::create_dir_all(dossier)?;
    fs::write(&fichier, voulu)?;
    Ok(())
}

/// Installe ou retire l'agent, pour le programme en cours d'exécution.
pub fn appliquer(actif: bool) -> Resultat<()> {
    let programme = programme()?;
    if cfg!(windows) && std::env::var_os(VARIABLE_ESSAI).is_none_or(|v| v.is_empty()) {
        return inscrire_au_registre(&programme, actif);
    }
    appliquer_dans(&dossier()?, &programme, actif, crate::systeme::ICI)
}

/// Programme à relancer. Une AppImage tourne depuis un dossier monté le temps de la session :
/// c'est le fichier AppImage lui-même, donné par `APPIMAGE`, qu'il faut relancer.
fn programme() -> Resultat<PathBuf> {
    let appimage = std::env::var_os("APPIMAGE").map(PathBuf::from).filter(|f| cfg!(target_os = "linux") && f.is_absolute() && f.is_file());
    match appimage {
        Some(fichier) => Ok(fichier),
        None => std::env::current_exe().map_err(|e| Erreur::message(format!("programme introuvable : {e}"))),
    }
}

/// Clé du registre de Windows où la session lit les programmes à lancer à son ouverture.
const CLE_REGISTRE: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

/// Ligne de commande inscrite au registre : le programme entre guillemets, puis l'argument discret.
pub fn ligne_registre(programme: &Path) -> String {
    let chemin = programme.to_string_lossy();
    format!("\"{}\" {ARGUMENT_DISCRET}", chemin.strip_prefix(r"\\?\").unwrap_or(&chemin))
}

/// Sous Windows, pas d'agent : une valeur « Carnet » dans le registre de l'utilisateur.
fn inscrire_au_registre(programme: &Path, actif: bool) -> Resultat<()> {
    let mut commande = crate::systeme::commande("reg");
    if actif {
        commande.args(["add", CLE_REGISTRE, "/v", "Carnet", "/t", "REG_SZ", "/d", &ligne_registre(programme), "/f"]);
    } else {
        commande.args(["delete", CLE_REGISTRE, "/v", "Carnet", "/f"]);
    }
    let sortie = commande
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| Erreur::message(format!("registre inaccessible : {e}")))?;
    // Retirer une valeur absente n'est pas une erreur.
    if actif && !sortie.status.success() {
        return Err(Erreur::message(format!(
            "inscription au registre refusée : {}",
            String::from_utf8_lossy(&sortie.stderr).trim()
        )));
    }
    Ok(())
}

/// Vrai si Carnet a été lancé par l'agent, à l'ouverture de session.
pub fn discret() -> bool {
    std::env::args().any(|a| a == ARGUMENT_DISCRET)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installe_met_a_jour_et_retire_l_agent() {
        let d = tempfile::tempdir().unwrap();
        let dossier = d.path().join("LaunchAgents");
        let fichier = dossier.join(NOM);
        appliquer_dans(&dossier, Path::new("/Applications/Carnet.app/Contents/MacOS/carnet"), true, Systeme::Mac).unwrap();
        let contenu = fs::read_to_string(&fichier).unwrap();
        assert!(contenu.contains("<string>/usr/bin/open</string>\n        <string>-g</string>"));
        assert!(contenu.contains("<string>/Applications/Carnet.app</string>\n        <string>--args</string>"));
        assert!(contenu.contains("<string>--discret</string>") && contenu.contains("<key>RunAtLoad</key>"));
        // L'application a été déplacée : l'agent suit.
        appliquer_dans(&dossier, Path::new("/Users/moi/Apps & co/Carnet.app/Contents/MacOS/carnet"), true, Systeme::Mac).unwrap();
        assert!(fs::read_to_string(&fichier).unwrap().contains("Apps &amp; co"));
        // Hors d'une application (développement) : le programme est lancé tel quel.
        appliquer_dans(&dossier, Path::new("/tmp/carnet"), true, Systeme::Mac).unwrap();
        assert!(fs::read_to_string(&fichier).unwrap().contains("<string>/tmp/carnet</string>\n        <string>--discret</string>"));
        appliquer_dans(&dossier, Path::new("/x"), false, Systeme::Mac).unwrap();
        assert!(!fichier.exists());
        // Retirer un agent absent n'est pas une erreur.
        appliquer_dans(&dossier, Path::new("/x"), false, Systeme::Mac).unwrap();
    }

    #[test]
    fn installe_et_retire_l_entree_de_demarrage_d_un_bureau_linux() {
        let d = tempfile::tempdir().unwrap();
        let dossier = d.path().join("autostart");
        let fichier = dossier.join(NOM_BUREAU);
        appliquer_dans(&dossier, Path::new("/opt/Carnet/carnet"), true, Systeme::Linux).unwrap();
        let contenu = fs::read_to_string(&fichier).unwrap();
        assert!(contenu.starts_with("[Desktop Entry]\nType=Application\nName=Carnet\n"));
        assert!(contenu.contains("Exec=\"/opt/Carnet/carnet\" --discret\n"));
        appliquer_dans(&dossier, Path::new("/x"), false, Systeme::Linux).unwrap();
        assert!(!fichier.exists());
    }

    #[test]
    fn neutralise_les_caracteres_speciaux_du_chemin() {
        let entree = entree_bureau(Path::new(r#"/home/moi/Mes $apps/100%/a"b`c\d/Carnet.AppImage"#)).unwrap();
        assert!(entree.contains(r#"Exec="/home/moi/Mes \\$apps/100%%/a\\"b\\`c\\\\d/Carnet.AppImage" --discret"#));
        assert!(entree_bureau(Path::new("/tmp/a\nExec=autre")).is_err());
    }

    #[test]
    fn ligne_du_registre_entre_guillemets() {
        assert_eq!(
            ligne_registre(Path::new(r"C:\Program Files\Carnet\carnet.exe")),
            r#""C:\Program Files\Carnet\carnet.exe" --discret"#
        );
        assert_eq!(ligne_registre(Path::new(r"\\?\C:\Carnet\carnet.exe")), r#""C:\Carnet\carnet.exe" --discret"#);
    }
}
