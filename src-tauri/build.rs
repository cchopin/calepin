fn main() {
    // Langue d'origine de l'application produite : « en » pour la version anglaise.
    println!("cargo:rerun-if-env-changed=CARNET_LANGUE");
    tauri_build::build()
}
