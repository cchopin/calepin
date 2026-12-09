//! Commandes exposées à l'interface.

use std::path::PathBuf;
use std::sync::Mutex;

use tauri::{AppHandle, State};

use crate::config::{self, Config};
use crate::erreur::Resultat;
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

    pub fn relancer_surveillance(&self, app: &AppHandle) {
        let espaces = self.config.lock().unwrap().espaces.clone();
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
    etat.relancer_surveillance(&app);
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
    etat.relancer_surveillance(&app);
    Ok(config)
}

#[tauri::command]
pub fn retirer_espace(app: AppHandle, etat: State<'_, Etat>, id: String) -> Resultat<Config> {
    let config = etat.modifier(|c| espaces::retirer(c, &id))?;
    etat.relancer_surveillance(&app);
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
