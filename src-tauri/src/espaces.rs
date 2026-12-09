//! Gestion des espaces : ajout, retrait, préparation du dossier.

use std::fs;
use std::path::{Path, PathBuf};

use crate::config::{Config, Espace};
use crate::erreur::{Erreur, Resultat};

pub const ESPACES_PAR_DEFAUT: [&str; 3] = ["pro", "perso", "autres"];

const GITIGNORE: &str = "\
# Fichiers système macOS
.DS_Store
.AppleDouble
.LSOverride
._*
.Spotlight-V100
.Trashes
.fseventsd
";

/// Remplace un `~` initial par le dossier personnel.
pub fn developper(chemin: &str, domicile: &Path) -> PathBuf {
    let chemin = chemin.trim();
    if chemin == "~" {
        domicile.to_path_buf()
    } else if let Some(reste) = chemin.strip_prefix("~/") {
        domicile.join(reste)
    } else {
        PathBuf::from(chemin)
    }
}

fn identifiant(nom: &str, config: &Config) -> String {
    let mut base: String = nom
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    base = base.trim_matches('-').to_string();
    if base.is_empty() {
        base = "espace".into();
    }
    let mut id = base.clone();
    let mut n = 2;
    while config.espaces.iter().any(|e| e.id == id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

/// Crée le dossier de l'espace s'il manque, avec `.carnet/` et un `.gitignore`.
pub fn preparer_dossier(chemin: &Path) -> Resultat<()> {
    fs::create_dir_all(chemin.join(".carnet"))?;
    let gitignore = chemin.join(".gitignore");
    if !gitignore.exists() {
        fs::write(gitignore, GITIGNORE)?;
    }
    Ok(())
}

/// Vérifie qu'un espace de ce nom peut être ajouté dans ce dossier, sans rien créer.
pub fn verifier(config: &Config, nom: &str, chemin: &Path) -> Resultat<()> {
    let nom = nom.trim();
    if nom.is_empty() {
        return Err(Erreur::message("le nom de l'espace est vide"));
    }
    if !chemin.is_absolute() {
        return Err(Erreur::message("le chemin de l'espace doit être absolu"));
    }
    if chemin.is_file() {
        return Err(Erreur::message("ce chemin désigne un fichier, pas un dossier"));
    }
    if config.espaces.iter().any(|e| e.chemin == *chemin) {
        return Err(Erreur::message("ce dossier est déjà un espace"));
    }
    if config.espaces.iter().any(|e| e.nom.eq_ignore_ascii_case(nom)) {
        return Err(Erreur::message("un espace porte déjà ce nom"));
    }
    Ok(())
}

pub fn ajouter(config: &mut Config, nom: &str, chemin: &str, domicile: &Path) -> Resultat<Espace> {
    let nom = nom.trim();
    let chemin = developper(chemin, domicile);
    verifier(config, nom, &chemin)?;
    preparer_dossier(&chemin)?;
    let espace = Espace { id: identifiant(nom, config), nom: nom.to_string(), chemin, distant: None };
    config.espaces.push(espace.clone());
    if config.espace_actif.is_none() {
        config.espace_actif = Some(espace.id.clone());
    }
    Ok(espace)
}

/// Retire l'espace de la liste. Les fichiers restent sur le disque.
pub fn retirer(config: &mut Config, id: &str) -> Resultat<()> {
    config.espace(id)?;
    config.espaces.retain(|e| e.id != id);
    if config.espace_actif.as_deref() == Some(id) {
        config.espace_actif = config.espaces.first().map(|e| e.id.clone());
    }
    Ok(())
}

/// Change le nom affiché d'un espace. L'identifiant, le dossier et le dépôt ne bougent pas.
/// Renvoie l'ancien nom.
pub fn renommer(config: &mut Config, id: &str, nom: &str) -> Resultat<String> {
    let nom = nom.trim();
    let ancien = config.espace(id)?.nom.clone();
    if nom.is_empty() {
        return Err(Erreur::message("le nom de l'espace est vide"));
    }
    if nom.contains(':') || nom.contains('/') {
        return Err(Erreur::message("le nom d'un espace ne peut contenir ni « : » ni « / »"));
    }
    let cle = crate::liens::cle(nom);
    // Un lien `[[nom:Titre]]` cherche d'abord un identifiant : le nom ne doit pas en imiter un autre.
    if config.espaces.iter().any(|e| e.id != id && (crate::liens::cle(&e.nom) == cle || crate::liens::cle(&e.id) == cle)) {
        return Err(Erreur::message("un autre espace porte déjà ce nom"));
    }
    // Les notes de réunion allaient d'office dans l'espace nommé « pro » : elles y restent.
    if config.espace_reunions.is_none() && ancien.eq_ignore_ascii_case("pro") && !nom.eq_ignore_ascii_case("pro") {
        config.espace_reunions = Some(id.to_string());
    }
    config.espaces.iter_mut().find(|e| e.id == id).expect("espace vérifié").nom = nom.to_string();
    Ok(ancien)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renomme_un_espace_sans_toucher_au_reste() {
        let d = tempfile::tempdir().unwrap();
        let mut config = Config::default();
        ajouter(&mut config, "pro", &d.path().join("pro").to_string_lossy(), d.path()).unwrap();
        ajouter(&mut config, "perso", &d.path().join("perso").to_string_lossy(), d.path()).unwrap();
        let chemin = config.espaces[0].chemin.clone();

        assert_eq!(renommer(&mut config, "pro", "  Travail ").unwrap(), "pro");
        assert_eq!(config.espaces[0].nom, "Travail");
        assert_eq!(config.espaces[0].id, "pro");
        assert_eq!(config.espaces[0].chemin, chemin);
        // L'espace « pro » recevait les notes de réunion : c'est maintenant dit en toutes lettres.
        assert_eq!(config.espace_reunions.as_deref(), Some("pro"));

        // Changer seulement la casse de son propre nom est permis.
        renommer(&mut config, "pro", "travail").unwrap();
        for refuse in ["", "  ", "Perso", "perso", "a:b", "a/b"] {
            assert!(renommer(&mut config, "pro", refuse).is_err(), "{refuse}");
        }
        assert!(renommer(&mut config, "absent", "x").is_err());
        // Le nom d'un espace ne peut pas imiter l'identifiant d'un autre.
        assert!(renommer(&mut config, "perso", "pro").is_err());
        assert_eq!(config.espaces[0].nom, "travail");
    }

    #[test]
    fn developpe_le_tilde() {
        let d = Path::new("/Users/x");
        assert_eq!(developper("~/Carnet/pro", d), PathBuf::from("/Users/x/Carnet/pro"));
        assert_eq!(developper("~", d), PathBuf::from("/Users/x"));
        assert_eq!(developper("/a/b", d), PathBuf::from("/a/b"));
    }

    #[test]
    fn ajoute_et_prepare_le_dossier() {
        let d = tempfile::tempdir().unwrap();
        let mut config = Config::default();
        let chemin = d.path().join("pro");
        let e = ajouter(&mut config, " Pro ", chemin.to_str().unwrap(), d.path()).unwrap();
        assert_eq!(e.id, "pro");
        assert_eq!(e.nom, "Pro");
        assert!(chemin.join(".carnet").is_dir());
        assert!(fs::read_to_string(chemin.join(".gitignore")).unwrap().contains(".DS_Store"));
        assert_eq!(config.espace_actif.as_deref(), Some("pro"));
    }

    #[test]
    fn ne_remplace_pas_un_gitignore_existant() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join(".gitignore"), "perso\n").unwrap();
        preparer_dossier(d.path()).unwrap();
        assert_eq!(fs::read_to_string(d.path().join(".gitignore")).unwrap(), "perso\n");
    }

    #[test]
    fn refuse_doublons_et_chemins_relatifs() {
        let d = tempfile::tempdir().unwrap();
        let mut config = Config::default();
        let a = d.path().join("a");
        ajouter(&mut config, "a", a.to_str().unwrap(), d.path()).unwrap();
        assert!(ajouter(&mut config, "b", a.to_str().unwrap(), d.path()).is_err());
        assert!(ajouter(&mut config, "A", d.path().join("c").to_str().unwrap(), d.path()).is_err());
        assert!(ajouter(&mut config, "c", "relatif/c", d.path()).is_err());
        assert!(ajouter(&mut config, "  ", "/tmp/x", d.path()).is_err());
    }

    #[test]
    fn retirer_change_l_espace_actif() {
        let d = tempfile::tempdir().unwrap();
        let mut config = Config::default();
        ajouter(&mut config, "a", d.path().join("a").to_str().unwrap(), d.path()).unwrap();
        ajouter(&mut config, "b", d.path().join("b").to_str().unwrap(), d.path()).unwrap();
        retirer(&mut config, "a").unwrap();
        assert_eq!(config.espace_actif.as_deref(), Some("b"));
        assert!(d.path().join("a").is_dir());
        assert!(retirer(&mut config, "a").is_err());
    }
}
