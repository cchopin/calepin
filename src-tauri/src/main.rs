#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Git lance ce même programme comme filtre de chiffrement : `carnet filtre ...`.
    if let Some(code) = carnet_lib::chiffrement::filtre::lancer_si_demande() {
        std::process::exit(code);
    }
    // Sous Linux, Git lance aussi ce programme pour lire et ranger le token d'un dépôt https.
    #[cfg(target_os = "linux")]
    if let Some(code) = carnet_lib::identifiants::lancer_si_demande() {
        std::process::exit(code);
    }
    // `carnet deverrouiller <dossier>` : remet la clé d'un espace chiffré, sans ouvrir de fenêtre.
    if let Some(code) = carnet_lib::deverrouiller_si_demande() {
        std::process::exit(code);
    }
    // `carnet notes`, `carnet read <note>`... : les commandes pour les scripts, sans fenêtre.
    if let Some(code) = carnet_lib::cli::lancer_si_demande() {
        std::process::exit(code);
    }
    // Relancé après une mise à jour : l'ancien Carnet finit d'enregistrer et de synchroniser d'abord.
    carnet_lib::maj::attendre_l_arret_precedent();
    carnet_lib::maj::nettoyer();
    carnet_lib::run()
}
