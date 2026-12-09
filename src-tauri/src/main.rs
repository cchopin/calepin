#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Git lance ce même programme comme filtre de chiffrement : `carnet filtre ...`.
    if let Some(code) = carnet_lib::chiffrement::filtre::lancer_si_demande() {
        std::process::exit(code);
    }
    carnet_lib::run()
}
