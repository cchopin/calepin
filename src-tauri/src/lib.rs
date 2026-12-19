pub mod actions;
mod barre_menus;
pub mod calendrier;
pub mod chiffrement;
pub mod cli;
mod commandes;
pub mod config;
pub mod erreur;
pub mod espaces;
pub mod exemple;
pub mod favoris;
pub mod systeme;
pub mod ordre;
pub mod fichiers;
pub mod git;
#[cfg(target_os = "linux")]
pub mod identifiants;
pub mod journal;
pub mod langue;
pub mod lancement;
pub mod liens;
pub mod maj;
pub mod modeles;
pub mod obsidian;
pub mod partage;
mod pdf;
pub mod rappel;
mod menu;
pub mod recherche;
pub mod reunions;
pub mod secrets;
pub mod suivi;
pub mod surveillance;

use std::sync::Mutex;

use tauri::Manager;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use commandes::Etat;

/// Prépare l'application au lancement : configuration, langue, espaces, raccourci, menus.
fn preparer(app: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let dossier_config = config::dossier_config()?;
    let (mut config, ecartee) = config::charger_ou_ecarter(&dossier_config);
    // Le réglage déduit est retenu : il sera écrit avec la prochaine modification.
    let reglage = config.reglage_langue();
    langue::definir(langue::voulue(&reglage));
    config.langue = Some(reglage);
    if let Some(ecartee) = ecartee {
        annoncer_configuration_ecartee(app, &ecartee);
    }
    app.manage(Etat { dossier_config, config: Mutex::new(config), surveillance: Mutex::new(None), verrous: Mutex::default(), index: Default::default() });
    app.state::<Etat>().appliquer_espaces(app);

    // Raccourci global de la note de réunion, actif même quand Carnet est en arrière-plan.
    let raccourci = app.state::<Etat>().config.lock().unwrap().raccourci_reunion.clone();
    if !raccourci.trim().is_empty() {
        if let Err(e) = app.global_shortcut().register(raccourci.as_str()) {
            eprintln!("raccourci global {raccourci} indisponible : {e}");
        }
    }

    // Lancement à l'ouverture de session : l'agent suit l'application si elle a été
    // déplacée, et Carnet démarre alors sans fenêtre.
    if app.state::<Etat>().config.lock().unwrap().lancement_session {
        if let Err(e) = lancement::appliquer(true) {
            eprintln!("lancement à l'ouverture de session : {e}");
        }
    }
    if !lancement::discret() {
        barre_menus::montrer_principale(app);
    }

    rappel::surveiller(app.clone());
    barre_menus::installer(app)?;
    menu::installer(app)?;
    app.on_menu_event(|app, evenement| menu::relayer(app, evenement.id().as_ref()));
    Ok(())
}

/// Prévient que le fichier de configuration, illisible, a été mis de côté.
fn annoncer_configuration_ecartee(app: &tauri::AppHandle, ecartee: &std::path::Path) {
    use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
    app.dialog()
        .message(match langue::actuelle() {
            langue::Langue::Fr => format!(
                "Le fichier de configuration de Carnet était illisible. Il a été mis de côté ici :\n{}\n\nCarnet repart sans espace. Vos notes ne sont pas touchées : ajoutez de nouveau leurs dossiers comme espaces.",
                ecartee.display()
            ),
            langue::Langue::En => format!(
                "Carnet's configuration file could not be read. It has been set aside here:\n{}\n\nCarnet starts again with no space. Your notes are untouched: add their folders again as spaces.",
                ecartee.display()
            ),
        })
        .title(langue::tr("Configuration illisible"))
        .kind(MessageDialogKind::Warning)
        .show(|_| {});
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _raccourci, evenement| {
                    if evenement.state() == ShortcutState::Pressed {
                        commandes::note_reunion_demandee(app);
                    }
                })
                .build(),
        )
        .setup(|app| preparer(app.handle()))
        .invoke_handler(tauri::generate_handler![
            commandes::lire_config,
            commandes::langue_interface,
            commandes::definir_langue,
            commandes::ajouter_espace,
            commandes::importer_obsidian,
            commandes::creer_espaces_par_defaut,
            commandes::creer_espace_exemple,
            commandes::chercher_mise_a_jour,
            commandes::installer_mise_a_jour,
            commandes::rouvrir_apres_arret,
            commandes::retirer_espace,
            commandes::rapprocher_espaces,
            commandes::dossier_des_espaces,
            commandes::renommer_espace,
            commandes::definir_icone_espace,
            commandes::etat_partage,
            commandes::notes_partagees,
            commandes::definir_token_partage,
            commandes::retirer_token_partage,
            commandes::partager_note,
            commandes::arreter_partage,
            commandes::actualiser_partage,
            commandes::image_partageable,
            commandes::definir_espace_actif,
            commandes::lister_arborescence,
            commandes::lire_note,
            commandes::ecrire_note,
            commandes::creer_note,
            commandes::creer_dossier,
            commandes::renommer,
            commandes::deplacer,
            commandes::ranger,
            commandes::ordre_alphabetique,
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
            commandes::enregistrer_piece,
            commandes::ouvrir_piece,
            commandes::lister_favoris,
            commandes::basculer_favori,
            commandes::definir_reglages,
            commandes::masquer_fenetre,
            commandes::menu_editeur,
            commandes::analyser_secrets,
            commandes::historique_note,
            commandes::enregistrer_version,
            commandes::lire_image,
            commandes::exporter_pdf,
            commandes::version_note,
            commandes::etat_chiffrement,
            commandes::activer_chiffrement,
            commandes::cle_chiffrement,
            commandes::exporter_cle,
            commandes::deverrouiller_espace,
            commandes::quitter,
            commandes::evenements_proches,
            commandes::creer_note_reunion,
            commandes::lister_actions,
            commandes::rechercher,
            commandes::retroliens,
            commandes::mentions,
            commandes::lier_mention,
            commandes::lister_tags,
            commandes::notes_du_tag,
            commandes::lister_modeles,
            commandes::associer_modele,
            commandes::preparer_modele,
            commandes::renommer_modele,
            commandes::lister_notes,
            commandes::ouvrir_journal,
            commandes::capturer,
            commandes::ouvrir_capture,
            commandes::fermer_capture,
        ])
        .build(tauri::generate_context!())
        .expect("erreur au lancement de Carnet")
        .run(|app, evenement| {
            // Clic sur l'icône du Dock quand la fenêtre est cachée : elle revient.
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = evenement {
                barre_menus::montrer_principale(app);
            }
            #[cfg(not(target_os = "macos"))]
            let _ = (app, evenement);
        });
}

/// `carnet deverrouiller <dossier>` : donne à ce Mac la clé d'un espace chiffré déjà cloné, pour
/// un script d'installation. La clé est lue sur l'entrée standard, jamais dans les arguments, que
/// les autres programmes peuvent voir. Elle est rangée dans le Trousseau et les notes sont remises
/// en clair. Renvoie le code de sortie, ou `None` si ce n'est pas ce qui est demandé.
pub fn deverrouiller_si_demande() -> Option<i32> {
    let arguments: Vec<String> = std::env::args().collect();
    if arguments.get(1).map(String::as_str) != Some("deverrouiller") {
        return None;
    }
    let resultat = (|| -> erreur::Resultat<()> {
        let dossier = arguments
            .get(2)
            .ok_or_else(|| erreur::Erreur::message("usage : carnet deverrouiller <dossier de l'espace>, la clé sur l'entrée standard"))?;
        let racine = std::fs::canonicalize(dossier)
            .map_err(|_| erreur::Erreur::message(format!("dossier introuvable : {dossier}")))?;
        let mut texte = String::new();
        std::io::Read::read_to_string(&mut std::io::Read::take(std::io::stdin().lock(), 64 * 1024), &mut texte)?;
        let secret = chiffrement::extraire_cle(&texte)
            .ok_or_else(|| erreur::Erreur::message("aucune clé trouvée : elle commence par AGE-SECRET-KEY-"))?;
        git::deverrouiller(&racine, &secret)
    })();
    Some(match resultat {
        Ok(()) => {
            // Seule écriture sur la sortie standard : la réponse de cette commande.
            #[allow(clippy::print_stdout)]
            {
                println!("espace déverrouillé");
            }
            0
        }
        Err(e) => {
            eprintln!("carnet : {e}");
            1
        }
    })
}
