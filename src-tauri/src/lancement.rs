//! Lancement de Carnet à l'ouverture de session, par un agent de lancement de macOS
//! (`~/Library/LaunchAgents/app.carnet.bureau.plist`). Carnet démarre alors sans fenêtre :
//! l'icône de la barre de menus et la capture rapide sont disponibles tout de suite.

use std::fs;
use std::path::{Path, PathBuf};

use crate::erreur::{Erreur, Resultat};

const NOM: &str = "app.carnet.bureau.plist";
/// Argument passé par l'agent : démarrer sans montrer la fenêtre.
pub const ARGUMENT_DISCRET: &str = "--discret";
/// Pour les essais : dossier qui remplace `~/Library/LaunchAgents`.
const VARIABLE_ESSAI: &str = "CARNET_LANCEMENT_ESSAI";

fn dossier() -> Resultat<PathBuf> {
    if let Some(essai) = std::env::var_os(VARIABLE_ESSAI).filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(essai));
    }
    Ok(crate::config::domicile()?.join("Library/LaunchAgents"))
}

fn echapper(texte: &str) -> String {
    texte
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Commande de l'agent. Depuis une application, le lancement passe par `open` : macOS connaît
/// alors Carnet comme une application déjà ouverte, et un clic dans le Dock ne la lance pas
/// une seconde fois.
fn arguments(programme: &Path) -> Vec<String> {
    let paquet = programme
        .ancestors()
        .nth(3)
        .filter(|p| p.extension().is_some_and(|e| e == "app"));
    match paquet {
        Some(paquet) => vec![
            "/usr/bin/open".to_string(),
            "-g".to_string(),
            paquet.to_string_lossy().into_owned(),
            "--args".to_string(),
            ARGUMENT_DISCRET.to_string(),
        ],
        None => vec![
            programme.to_string_lossy().into_owned(),
            ARGUMENT_DISCRET.to_string(),
        ],
    }
}

/// Contenu de l'agent pour ce programme.
pub fn agent(programme: &Path) -> String {
    let lignes: String = arguments(programme)
        .iter()
        .map(|a| format!("        <string>{}</string>\n", echapper(a)))
        .collect();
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

fn appliquer_dans(dossier: &Path, programme: &Path, actif: bool) -> Resultat<()> {
    let fichier = dossier.join(NOM);
    if !actif {
        return match fs::remove_file(&fichier) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        };
    }
    let voulu = agent(programme);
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
    let programme = std::env::current_exe()
        .map_err(|e| Erreur::message(format!("programme introuvable : {e}")))?;
    if cfg!(windows) && std::env::var_os(VARIABLE_ESSAI).is_none_or(|v| v.is_empty()) {
        return inscrire_au_registre(&programme, actif);
    }
    appliquer_dans(&dossier()?, &programme, actif)
}

/// Clé du registre de Windows où la session lit les programmes à lancer à son ouverture.
const CLE_REGISTRE: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

/// Ligne de commande inscrite au registre : le programme entre guillemets, puis l'argument discret.
pub fn ligne_registre(programme: &Path) -> String {
    let chemin = programme.to_string_lossy();
    format!(
        "\"{}\" {ARGUMENT_DISCRET}",
        chemin.strip_prefix(r"\\?\").unwrap_or(&chemin)
    )
}

/// Sous Windows, pas d'agent : une valeur « Carnet » dans le registre de l'utilisateur.
fn inscrire_au_registre(programme: &Path, actif: bool) -> Resultat<()> {
    let mut commande = crate::systeme::commande("reg");
    if actif {
        commande.args([
            "add",
            CLE_REGISTRE,
            "/v",
            "Carnet",
            "/t",
            "REG_SZ",
            "/d",
            &ligne_registre(programme),
            "/f",
        ]);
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
        appliquer_dans(
            &dossier,
            Path::new("/Applications/Carnet.app/Contents/MacOS/carnet"),
            true,
        )
        .unwrap();
        let contenu = fs::read_to_string(&fichier).unwrap();
        assert!(contenu.contains("<string>/usr/bin/open</string>\n        <string>-g</string>"));
        assert!(contenu.contains(
            "<string>/Applications/Carnet.app</string>\n        <string>--args</string>"
        ));
        assert!(
            contenu.contains("<string>--discret</string>")
                && contenu.contains("<key>RunAtLoad</key>")
        );
        // L'application a été déplacée : l'agent suit.
        appliquer_dans(
            &dossier,
            Path::new("/Users/moi/Apps & co/Carnet.app/Contents/MacOS/carnet"),
            true,
        )
        .unwrap();
        assert!(fs::read_to_string(&fichier)
            .unwrap()
            .contains("Apps &amp; co"));
        // Hors d'une application (développement) : le programme est lancé tel quel.
        appliquer_dans(&dossier, Path::new("/tmp/carnet"), true).unwrap();
        assert!(fs::read_to_string(&fichier)
            .unwrap()
            .contains("<string>/tmp/carnet</string>\n        <string>--discret</string>"));
        appliquer_dans(&dossier, Path::new("/x"), false).unwrap();
        assert!(!fichier.exists());
        // Retirer un agent absent n'est pas une erreur.
        appliquer_dans(&dossier, Path::new("/x"), false).unwrap();
    }

    #[test]
    fn ligne_du_registre_entre_guillemets() {
        assert_eq!(
            ligne_registre(Path::new(r"C:\Program Files\Carnet\carnet.exe")),
            r#""C:\Program Files\Carnet\carnet.exe" --discret"#
        );
        assert_eq!(
            ligne_registre(Path::new(r"\\?\C:\Carnet\carnet.exe")),
            r#""C:\Carnet\carnet.exe" --discret"#
        );
    }
}
