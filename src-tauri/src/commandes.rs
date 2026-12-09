//! Commandes exposées à l'interface.

use std::path::PathBuf;
use std::sync::Mutex;

use percent_encoding::percent_decode_str;
use tauri::ipc::{InvokeBody, Request};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::config::{self, Config};
use crate::erreur::{Erreur, Resultat};
use crate::espaces;
use crate::fichiers::{self, Noeud};
use crate::surveillance::{self, Surveillance};

pub struct Etat {
    pub dossier_config: PathBuf,
    pub config: Mutex<Config>,
    pub surveillance: Mutex<Option<Surveillance>>,
}

impl Etat {
    fn racine(&self, espace: &str) -> Resultat<PathBuf> {
        Ok(self.config.lock().unwrap().espace(espace)?.chemin.clone())
    }

    /// Applique une modification à la configuration et l'enregistre.
    /// En cas d'échec, la configuration en mémoire reste inchangée.
    fn modifier(&self, f: impl FnOnce(&mut Config) -> Resultat<()>) -> Resultat<Config> {
        let mut courante = self.config.lock().unwrap();
        let mut copie = courante.clone();
        f(&mut copie)?;
        config::enregistrer(&self.dossier_config, &copie)?;
        *courante = copie.clone();
        Ok(copie)
    }

    /// À appeler au démarrage et après tout changement de la liste des espaces :
    /// autorise l'affichage des images des espaces et relance leur surveillance.
    pub fn appliquer_espaces(&self, app: &AppHandle) {
        let espaces = self.config.lock().unwrap().espaces.clone();
        for espace in &espaces {
            if let Err(e) = app.asset_protocol_scope().allow_directory(&espace.chemin, true) {
                eprintln!("images de l'espace {} inaccessibles : {e}", espace.nom);
            }
        }
        let mut garde = self.surveillance.lock().unwrap();
        *garde = None;
        match surveillance::demarrer(app.clone(), &espaces) {
            Ok(s) => *garde = Some(s),
            Err(e) => eprintln!("surveillance des espaces indisponible : {e}"),
        }
    }
}

#[tauri::command]
pub fn lire_config(etat: State<'_, Etat>) -> Config {
    etat.config.lock().unwrap().clone()
}

#[tauri::command]
pub fn ajouter_espace(app: AppHandle, etat: State<'_, Etat>, nom: String, chemin: String) -> Resultat<Config> {
    let domicile = config::domicile()?;
    let config = etat.modifier(|c| {
        let espace = espaces::ajouter(c, &nom, &chemin, &domicile)?;
        c.espace_actif = Some(espace.id);
        Ok(())
    })?;
    etat.appliquer_espaces(&app);
    Ok(config)
}

#[tauri::command]
pub fn creer_espaces_par_defaut(app: AppHandle, etat: State<'_, Etat>) -> Resultat<Config> {
    let domicile = config::domicile()?;
    let config = etat.modifier(|c| {
        for nom in espaces::ESPACES_PAR_DEFAUT {
            let chemin = domicile.join("Carnet").join(nom);
            if c.espaces.iter().any(|e| e.chemin == chemin || e.nom == nom) {
                continue;
            }
            espaces::ajouter(c, nom, &chemin.to_string_lossy(), &domicile)?;
        }
        Ok(())
    })?;
    etat.appliquer_espaces(&app);
    Ok(config)
}

#[tauri::command]
pub fn retirer_espace(app: AppHandle, etat: State<'_, Etat>, id: String) -> Resultat<Config> {
    let config = etat.modifier(|c| espaces::retirer(c, &id))?;
    etat.appliquer_espaces(&app);
    Ok(config)
}

#[tauri::command]
pub fn definir_espace_actif(etat: State<'_, Etat>, id: String) -> Resultat<()> {
    etat.modifier(|c| {
        c.espace(&id)?;
        c.espace_actif = Some(id);
        Ok(())
    })?;
    Ok(())
}

#[tauri::command]
pub fn lister_arborescence(etat: State<'_, Etat>, espace: String) -> Resultat<Vec<Noeud>> {
    fichiers::lister(&etat.racine(&espace)?)
}

#[tauri::command]
pub fn lire_note(etat: State<'_, Etat>, espace: String, chemin: String) -> Resultat<String> {
    fichiers::lire(&etat.racine(&espace)?, &chemin)
}

#[tauri::command]
pub fn ecrire_note(etat: State<'_, Etat>, espace: String, chemin: String, contenu: String) -> Resultat<()> {
    fichiers::ecrire(&etat.racine(&espace)?, &chemin, &contenu)
}

#[tauri::command]
pub fn creer_note(etat: State<'_, Etat>, espace: String, dossier: String, titre: String) -> Resultat<String> {
    fichiers::creer_note(&etat.racine(&espace)?, &dossier, &titre)
}

#[tauri::command]
pub fn creer_dossier(etat: State<'_, Etat>, espace: String, dossier: String, nom: String) -> Resultat<String> {
    fichiers::creer_dossier(&etat.racine(&espace)?, &dossier, &nom)
}

#[tauri::command]
pub fn renommer(etat: State<'_, Etat>, espace: String, chemin: String, nom: String) -> Resultat<String> {
    fichiers::renommer(&etat.racine(&espace)?, &chemin, &nom)
}

#[tauri::command]
pub fn deplacer(etat: State<'_, Etat>, espace: String, chemin: String, destination: String) -> Resultat<String> {
    fichiers::deplacer(&etat.racine(&espace)?, &chemin, &destination)
}

#[tauri::command]
pub fn supprimer(etat: State<'_, Etat>, espace: String, chemin: String) -> Resultat<()> {
    fichiers::supprimer(&etat.racine(&espace)?, &chemin)
}

fn entete(requete: &Request<'_>, nom: &str) -> Resultat<String> {
    let brut = requete
        .headers()
        .get(nom)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| Erreur::message(format!("en-tête manquant : {nom}")))?;
    percent_decode_str(brut)
        .decode_utf8()
        .map(|s| s.into_owned())
        .map_err(|_| Erreur::message(format!("en-tête invalide : {nom}")))
}

/// Reçoit les octets de l'image en corps brut ; l'espace, le dossier de la note
/// et le nom du fichier passent par des en-têtes encodés.
#[tauri::command]
pub fn enregistrer_image(etat: State<'_, Etat>, requete: Request<'_>) -> Resultat<String> {
    let InvokeBody::Raw(octets) = requete.body() else {
        return Err(Erreur::message("image attendue en données brutes"));
    };
    let racine = etat.racine(&entete(&requete, "x-espace")?)?;
    fichiers::enregistrer_image(&racine, &entete(&requete, "x-dossier")?, &entete(&requete, "x-nom")?, octets)
}

/// Enregistre un fichier exporté (diagramme, note) à l'emplacement choisi dans la boîte de
/// dialogue du système. L'interface ne fournit que le nom proposé et le contenu, jamais le chemin.
/// Renvoie le chemin retenu, ou `None` si l'utilisateur a annulé.
#[tauri::command(async)]
pub fn exporter_fichier(app: AppHandle, requete: Request<'_>) -> Resultat<Option<String>> {
    let InvokeBody::Raw(octets) = requete.body() else {
        return Err(Erreur::message("contenu attendu en données brutes"));
    };
    let propose = entete(&requete, "x-nom")?;
    let nom = fichiers::valider_nom(&propose)?;
    let mut dialogue = app.dialog().file().set_file_name(nom);
    if let Some((_, extension)) = nom.rsplit_once('.') {
        dialogue = dialogue.add_filter(extension.to_uppercase(), &[extension]);
    }
    let Some(choix) = dialogue.blocking_save_file() else {
        return Ok(None);
    };
    let chemin = choix.into_path().map_err(|e| Erreur::message(format!("emplacement inutilisable : {e}")))?;
    std::fs::write(&chemin, octets)?;
    Ok(Some(chemin.display().to_string()))
}
