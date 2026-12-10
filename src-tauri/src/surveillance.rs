//! Surveillance des espaces : les modifications faites hors de Carnet
//! (autre éditeur, git) sont regroupées et signalées à l'interface.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::{Duration, Instant};

use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::config::Espace;
use crate::fichiers::SUFFIXE_TEMPORAIRE;
use crate::recherche::Index;

pub const EVENEMENT: &str = "fichiers-modifies";
const DELAI_REGROUPEMENT: Duration = Duration::from_millis(300);

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Modification {
    pub espace: String,
    pub chemins: Vec<String>,
}

pub struct Surveillance {
    _surveillant: RecommendedWatcher,
}

fn chemin_relatif(racines: &[PathBuf], chemin: &Path) -> Option<String> {
    let relatif = racines.iter().find_map(|r| chemin.strip_prefix(r).ok())?;
    let parties: Vec<String> = relatif
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    if parties.first().is_some_and(|p| p == ".git") {
        return None;
    }
    if parties
        .last()
        .is_some_and(|p| p.ends_with(SUFFIXE_TEMPORAIRE))
    {
        return None;
    }
    Some(parties.join("/"))
}

/// Répartit des chemins absolus par espace, en ignorant `.git` et les fichiers temporaires.
/// `racines` associe chaque espace à ses écritures de chemin possibles (brute et canonique).
pub fn regrouper(racines: &[(String, Vec<PathBuf>)], chemins: &[PathBuf]) -> Vec<Modification> {
    racines
        .iter()
        .filter_map(|(espace, formes)| {
            let relatifs: BTreeSet<String> = chemins
                .iter()
                .filter_map(|c| chemin_relatif(formes, c))
                .collect();
            (!relatifs.is_empty()).then(|| Modification {
                espace: espace.clone(),
                chemins: relatifs.into_iter().collect(),
            })
        })
        .collect()
}

pub fn demarrer(
    app: AppHandle,
    espaces: &[Espace],
    index: Arc<RwLock<Index>>,
) -> notify::Result<Surveillance> {
    let (emetteur, recepteur) = mpsc::channel::<PathBuf>();
    let mut surveillant =
        notify::recommended_watcher(move |resultat: notify::Result<notify::Event>| {
            if let Ok(evenement) = resultat {
                if matches!(evenement.kind, EventKind::Access(_)) {
                    return;
                }
                for chemin in evenement.paths {
                    let _ = emetteur.send(chemin);
                }
            }
        })?;

    let mut racines = Vec::new();
    let dossiers: Vec<(String, PathBuf)> = espaces
        .iter()
        .map(|e| (e.id.clone(), e.chemin.clone()))
        .collect();
    for espace in espaces {
        if !espace.chemin.is_dir() {
            continue;
        }
        surveillant.watch(&espace.chemin, RecursiveMode::Recursive)?;
        let mut formes = vec![espace.chemin.clone()];
        if let Ok(reelle) = espace.chemin.canonicalize() {
            if reelle != espace.chemin {
                formes.push(reelle);
            }
        }
        racines.push((espace.id.clone(), formes));
    }

    // Le fil s'arrête quand le surveillant, donc l'émetteur, est libéré.
    thread::spawn(move || {
        while let Ok(premier) = recepteur.recv() {
            let mut lot = vec![premier];
            let fin = Instant::now() + DELAI_REGROUPEMENT;
            loop {
                match recepteur.recv_timeout(fin.saturating_duration_since(Instant::now())) {
                    Ok(chemin) => lot.push(chemin),
                    Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => break,
                }
            }
            let modifications = regrouper(&racines, &lot);
            if !modifications.is_empty() {
                // L'index de recherche suit les fichiers avant que l'interface soit prévenue.
                if let Ok(mut index) = index.write() {
                    for modification in &modifications {
                        let Some((_, racine)) =
                            dossiers.iter().find(|(id, _)| *id == modification.espace)
                        else {
                            continue;
                        };
                        for chemin in &modification.chemins {
                            index.actualiser(&modification.espace, racine, chemin);
                        }
                    }
                }
                let _ = app.emit(EVENEMENT, modifications);
            }
        }
    });

    Ok(Surveillance {
        _surveillant: surveillant,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regroupe_par_espace_et_filtre() {
        let racines = vec![
            (
                "pro".to_string(),
                vec![PathBuf::from("/c/pro"), PathBuf::from("/private/c/pro")],
            ),
            ("perso".to_string(), vec![PathBuf::from("/c/perso")]),
        ];
        let chemins = [
            PathBuf::from("/private/c/pro/Réunions/a.md"),
            PathBuf::from("/c/pro/Réunions/a.md"),
            PathBuf::from("/c/pro/.git/index"),
            PathBuf::from("/c/pro/.note.md.tmp-carnet"),
            PathBuf::from("/c/perso/b.md"),
            PathBuf::from("/ailleurs/c.md"),
        ];
        assert_eq!(
            regrouper(&racines, &chemins),
            vec![
                Modification {
                    espace: "pro".into(),
                    chemins: vec!["Réunions/a.md".into()]
                },
                Modification {
                    espace: "perso".into(),
                    chemins: vec!["b.md".into()]
                },
            ]
        );
    }
}
