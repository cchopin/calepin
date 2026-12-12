//! Quand une note ou un dossier est renommé ou déplacé, ce qui désignait l'ancien chemin le
//! suit : liens `[[...]]`, modèle par défaut d'un dossier, favoris, ordre manuel, partage.

use std::path::Path;

use crate::recherche::Index;
use crate::{favoris, liens, modeles, ordre, partage};

/// Ce qu'il faut savoir de l'espace avant l'opération pour corriger les liens après.
pub enum Releve {
    /// Notes qui citent la note, et toutes les notes de l'espace.
    Note { sources: Vec<String>, notes: Vec<String> },
    /// Toutes les notes de l'espace, pour les liens vers les notes du dossier.
    Dossier { notes: Vec<String> },
}

fn est_note(chemin: &str) -> bool {
    chemin.to_lowercase().ends_with(".md")
}

/// À appeler avant de renommer ou de déplacer `chemin`.
pub fn relever(index: &Index, espace: &str, chemin: &str) -> Releve {
    let notes = index.chemins(espace);
    if est_note(chemin) {
        let sources = index.retroliens(espace, chemin).into_iter().map(|r| r.chemin).collect();
        Releve::Note { sources, notes }
    } else {
        Releve::Dossier { notes }
    }
}

/// À appeler après : `chemin` est devenu `nouveau`. Sans relevé (index indisponible), les liens
/// restent tels quels et le reste suit quand même.
pub fn appliquer(racine: &Path, chemin: &str, nouveau: &str, releve: Option<Releve>) {
    if !est_note(chemin) {
        let _ = modeles::suivre(racine, chemin, nouveau);
    }
    match releve {
        Some(Releve::Note { mut sources, notes }) => {
            sources.dedup();
            liens::corriger(racine, &sources, &notes, chemin, nouveau);
        }
        Some(Releve::Dossier { notes }) if notes.iter().any(|n| n.starts_with(&format!("{chemin}/"))) => {
            liens::corriger_dossier(racine, &notes, chemin, nouveau);
        }
        _ => {}
    }
    let _ = favoris::suivre(racine, chemin, nouveau);
    let _ = ordre::suivre(racine, chemin, nouveau);
    let _ = partage::suivre(racine, chemin, nouveau);
}
