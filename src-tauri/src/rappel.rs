//! Rappel du matin : une notification de macOS annonce les actions à faire aujourd'hui et
//! celles en retard, une fois par jour, à partir de 8 heures ou au premier lancement ensuite.

use std::fs;
use std::time::Duration;

use chrono::{NaiveDateTime, Timelike};
use tauri::{AppHandle, Manager};

use crate::actions::Action;
use crate::commandes::Etat;

/// Heure à partir de laquelle le rappel du jour est envoyé.
const HEURE: u32 = 8;
const FICHIER: &str = "dernier-rappel";
/// Pour les essais : fichier qui reçoit le message à la place de la notification.
const VARIABLE_ESSAI: &str = "CARNET_RAPPEL_ESSAI";

/// Nombre d'actions à faire aujourd'hui, puis en retard.
pub fn compter<'a>(
    actions: impl IntoIterator<Item = &'a Action>,
    aujourdhui: &str,
) -> (usize, usize) {
    actions
        .into_iter()
        .filter_map(|a| a.echeance.as_deref())
        .fold((0, 0), |(jour, retard), echeance| {
            match echeance.cmp(aujourdhui) {
                std::cmp::Ordering::Equal => (jour + 1, retard),
                std::cmp::Ordering::Less => (jour, retard + 1),
                std::cmp::Ordering::Greater => (jour, retard),
            }
        })
}

fn actions(n: usize) -> String {
    if n == 1 {
        "1 action".to_string()
    } else {
        format!("{n} actions")
    }
}

/// Texte du rappel, ou `None` s'il n'y a rien à annoncer.
pub fn message(du_jour: usize, en_retard: usize) -> Option<String> {
    match (du_jour, en_retard) {
        (0, 0) => None,
        (jour, 0) => Some(format!("{} à faire aujourd'hui", actions(jour))),
        (0, retard) => Some(format!("{} en retard", actions(retard))),
        (jour, retard) => Some(format!(
            "{} à faire aujourd'hui, {retard} en retard",
            actions(jour)
        )),
    }
}

/// Vrai si le rappel du jour reste à envoyer. `dernier` est le jour du dernier rappel.
pub fn a_envoyer(maintenant: NaiveDateTime, dernier: Option<&str>) -> bool {
    maintenant.hour() >= HEURE
        && dernier.map(str::trim) != Some(maintenant.format("%Y-%m-%d").to_string().as_str())
}

fn envoyer(app: &AppHandle, texte: &str) {
    if let Some(fichier) = std::env::var_os(VARIABLE_ESSAI).filter(|v| !v.is_empty()) {
        let _ = fs::write(fichier, texte);
        return;
    }
    use tauri_plugin_notification::NotificationExt;
    if let Err(e) = app
        .notification()
        .builder()
        .title("Carnet")
        .body(texte)
        .show()
    {
        eprintln!("rappel des actions : {e}");
    }
}

/// Jour du dernier rappel de cette exécution, au cas où le fichier ne pourrait pas être écrit.
static DERNIER: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

fn verifier(app: &AppHandle) {
    let etat = app.state::<Etat>();
    let (actif, espaces) = {
        let config = etat.config.lock().unwrap();
        (config.rappel_actions, config.espaces.clone())
    };
    if !actif {
        return;
    }
    let maintenant = chrono::Local::now().naive_local();
    let fichier = etat.dossier_config.join(FICHIER);
    let aujourdhui = maintenant.format("%Y-%m-%d").to_string();
    let mut dernier = DERNIER.lock().unwrap();
    if dernier.as_deref() == Some(aujourdhui.as_str())
        || !a_envoyer(maintenant, fs::read_to_string(&fichier).ok().as_deref())
    {
        return;
    }
    *dernier = Some(aujourdhui.clone());
    drop(dernier);
    let (du_jour, en_retard) = espaces
        .iter()
        .map(|e| {
            compter(
                &crate::actions::lister(&e.chemin).unwrap_or_default(),
                &aujourdhui,
            )
        })
        .fold((0, 0), |(a, b), (c, d)| (a + c, b + d));
    // Le jour est noté même sans rien à annoncer : un seul relevé par jour.
    let _ = fs::create_dir_all(&etat.dossier_config);
    let _ = fs::write(&fichier, &aujourdhui);
    if let Some(texte) = message(du_jour, en_retard) {
        envoyer(app, &texte);
    }
}

/// Lance la surveillance en arrière-plan, pour la durée de l'application.
pub fn surveiller(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(15));
        loop {
            verifier(&app);
            std::thread::sleep(Duration::from_secs(300));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn action(echeance: Option<&str>) -> Action {
        Action {
            chemin: "n.md".into(),
            ligne: 1,
            texte: "x".into(),
            personnes: vec![],
            echeance: echeance.map(String::from),
        }
    }

    #[test]
    fn compte_le_jour_et_les_retards() {
        let liste = [
            action(Some("2026-12-09")),
            action(Some("2026-12-01")),
            action(Some("2026-11-30")),
            action(Some("2026-12-10")),
            action(None),
        ];
        assert_eq!(compter(&liste, "2026-12-09"), (1, 2));
        assert_eq!(compter(&[], "2026-12-09"), (0, 0));
    }

    #[test]
    fn redige_le_message() {
        assert_eq!(message(0, 0), None);
        assert_eq!(message(1, 0).unwrap(), "1 action à faire aujourd'hui");
        assert_eq!(message(0, 3).unwrap(), "3 actions en retard");
        assert_eq!(
            message(2, 1).unwrap(),
            "2 actions à faire aujourd'hui, 1 en retard"
        );
    }

    #[test]
    fn une_fois_par_jour_a_partir_de_huit_heures() {
        let a = |h: u32| {
            NaiveDate::from_ymd_opt(2026, 12, 9)
                .unwrap()
                .and_hms_opt(h, 30, 0)
                .unwrap()
        };
        assert!(!a_envoyer(a(7), None));
        assert!(a_envoyer(a(8), None));
        assert!(a_envoyer(a(14), Some("2026-12-08\n")));
        assert!(!a_envoyer(a(14), Some("2026-12-09\n")));
    }
}
