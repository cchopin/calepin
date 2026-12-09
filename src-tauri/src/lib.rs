mod commandes;
pub mod config;
pub mod erreur;
pub mod espaces;
pub mod fichiers;
pub mod git;
mod menu;
pub mod secrets;
pub mod surveillance;

use std::sync::Mutex;

use tauri::Manager;

use commandes::Etat;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dossier_config = config::dossier_config()?;
            let config = config::charger(&dossier_config)?;
            app.manage(Etat { dossier_config, config: Mutex::new(config), surveillance: Mutex::new(None), verrous: Mutex::default() });
            app.state::<Etat>().appliquer_espaces(app.handle());

            app.set_menu(menu::construire(app.handle())?)?;
            app.on_menu_event(|app, evenement| menu::relayer(app, evenement.id().as_ref()));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commandes::lire_config,
            commandes::ajouter_espace,
            commandes::creer_espaces_par_defaut,
            commandes::retirer_espace,
            commandes::definir_espace_actif,
            commandes::lister_arborescence,
            commandes::lire_note,
            commandes::ecrire_note,
            commandes::creer_note,
            commandes::creer_dossier,
            commandes::renommer,
            commandes::deplacer,
            commandes::supprimer,
            commandes::enregistrer_image,
            commandes::exporter_fichier,
            commandes::etat_synchro,
            commandes::synchroniser,
            commandes::lister_conflits,
            commandes::resoudre_conflit,
            commandes::continuer_synchro,
            commandes::abandonner_synchro,
            commandes::ignorer_secret,
            commandes::definir_distant,
            commandes::quitter,
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de Carnet");
}
