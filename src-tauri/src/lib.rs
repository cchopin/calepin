mod commandes;
pub mod config;
pub mod erreur;
pub mod espaces;
pub mod fichiers;
mod menu;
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
            app.manage(Etat { dossier_config, config: Mutex::new(config), surveillance: Mutex::new(None) });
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
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de Carnet");
}
