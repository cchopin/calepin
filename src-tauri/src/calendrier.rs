//! Lecture du Calendrier de macOS (EventKit), où le compte Exchange ou Outlook est configuré.
//! Carnet ne fait que lire, et seulement les événements proches de l'instant présent.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::erreur::Resultat;
use crate::reunions::{self, Brut, Evenement};

#[derive(Serialize, Debug)]
pub struct Reponse {
    /// Faux si l'accès au Calendrier n'a pas été accordé à Carnet.
    pub acces: bool,
    pub evenements: Vec<Evenement>,
}

/// Fichier JSON d'événements qui remplace le Calendrier, pour les essais.
const VARIABLE_ESSAI: &str = "CARNET_EVENEMENTS_ESSAI";

fn maintenant() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// Réunion en cours et réunions qui commencent dans l'heure.
pub fn evenements_proches() -> Resultat<Reponse> {
    let instant = maintenant();
    if let Some(fichier) = std::env::var_os(VARIABLE_ESSAI) {
        let bruts: Vec<Brut> = serde_json::from_str(&std::fs::read_to_string(fichier)?)?;
        return Ok(Reponse { acces: true, evenements: reunions::proches(&bruts, instant) });
    }
    Ok(match systeme::lire(instant)? {
        Some(bruts) => Reponse { acces: true, evenements: reunions::proches(&bruts, instant) },
        None => Reponse { acces: false, evenements: Vec::new() },
    })
}

#[cfg(target_os = "macos")]
mod systeme {
    use std::sync::mpsc;
    use std::time::Duration;

    use block2::RcBlock;
    use objc2::runtime::Bool;
    use objc2::sel;
    use objc2_event_kit::{EKAuthorizationStatus, EKEntityType, EKEventStatus, EKEventStore};
    use objc2_foundation::{NSDate, NSError, NSObjectProtocol};

    use super::{Brut, Resultat};
    use crate::erreur::Erreur;

    /// Les réunions commencées depuis plus longtemps ne sont pas cherchées.
    const DUREE_MAX: i64 = 12 * 3600;
    const HORIZON: i64 = 3600 + 60;

    fn autorise() -> bool {
        // `FullAccess` vaut aussi pour l'ancien statut « autorisé » des systèmes antérieurs à macOS 14.
        // SAFETY: méthode de classe d'EventKit, sans argument à valider, appelable de tout fil.
        unsafe { EKEventStore::authorizationStatusForEntityType(EKEntityType::Event) == EKAuthorizationStatus::FullAccess }
    }

    /// Demande l'accès au Calendrier si la question n'a jamais été posée, et attend la réponse.
    fn demander_acces(magasin: &EKEventStore) -> Resultat<()> {
        // SAFETY: méthode de classe d'EventKit, sans argument à valider, appelable de tout fil.
        let statut = unsafe { EKEventStore::authorizationStatusForEntityType(EKEntityType::Event) };
        if statut != EKAuthorizationStatus::NotDetermined {
            return Ok(());
        }
        let (emetteur, recepteur) = mpsc::channel::<bool>();
        let bloc = RcBlock::new(move |accorde: Bool, _erreur: *mut NSError| {
            let _ = emetteur.send(accorde.as_bool());
        });
        let completion = RcBlock::as_ptr(&bloc);
        // SAFETY: `bloc` vit jusqu'à la fin de la fonction et EventKit en garde sa propre copie ;
        // le sélecteur récent n'est appelé que si le système le connaît.
        unsafe {
            if magasin.respondsToSelector(sel!(requestFullAccessToEventsWithCompletion:)) {
                magasin.requestFullAccessToEventsWithCompletion(completion);
            } else {
                #[allow(deprecated)]
                magasin.requestAccessToEntityType_completion(EKEntityType::Event, completion);
            }
        }
        recepteur
            .recv_timeout(Duration::from_secs(120))
            .map(|_| ())
            .map_err(|_| Erreur::message("la demande d'accès au Calendrier est restée sans réponse"))
    }

    /// Événements autour de `maintenant`, ou `None` si l'accès au Calendrier est refusé.
    #[allow(unused_unsafe)]
    pub fn lire(maintenant: i64) -> Resultat<Option<Vec<Brut>>> {
        // SAFETY: constructeur sans argument d'un objet qui reste sur ce fil.
        let magasin = unsafe { EKEventStore::new() };
        demander_acces(&magasin)?;
        if !autorise() {
            return Ok(None);
        }
        let mut bruts = Vec::new();
        // SAFETY: lecture seule d'objets EventKit tenus par des références comptées, sur le fil
        // qui a créé le magasin ; l'accès vient d'être vérifié.
        unsafe {
            let debut = NSDate::dateWithTimeIntervalSince1970((maintenant - DUREE_MAX) as f64);
            let fin = NSDate::dateWithTimeIntervalSince1970((maintenant + HORIZON) as f64);
            let filtre = magasin.predicateForEventsWithStartDate_endDate_calendars(&debut, &fin, None);
            for evenement in magasin.eventsMatchingPredicate(&filtre).iter() {
                if evenement.status() == EKEventStatus::Canceled {
                    continue;
                }
                let participants = evenement
                    .attendees()
                    .map(|liste| {
                        liste
                            .iter()
                            .filter(|p| !p.isCurrentUser())
                            .filter_map(|p| p.name())
                            .map(|nom| nom.to_string())
                            .filter(|nom| !nom.trim().is_empty())
                            .collect()
                    })
                    .unwrap_or_default();
                bruts.push(Brut {
                    titre: evenement.title().to_string(),
                    debut: evenement.startDate().timeIntervalSince1970() as i64,
                    fin: evenement.endDate().timeIntervalSince1970() as i64,
                    journee: evenement.isAllDay(),
                    lieu: evenement.location().map(|l| l.to_string()),
                    notes: evenement.notes().map(|n| n.to_string()),
                    url: evenement.URL().and_then(|u| u.absoluteString()).map(|u| u.to_string()),
                    participants,
                });
            }
        }
        Ok(Some(bruts))
    }
}

#[cfg(not(target_os = "macos"))]
mod systeme {
    use super::{Brut, Resultat};

    pub fn lire(_maintenant: i64) -> Resultat<Option<Vec<Brut>>> {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_fichier_d_essai_remplace_le_calendrier() {
        let d = tempfile::tempdir().unwrap();
        let fichier = d.path().join("evenements.json");
        let n = maintenant();
        let json = format!(
            r#"[{{"titre":"En cours","debut":{},"fin":{},"notes":"https://teams.microsoft.com/l/x","participants":["Alice"]}},
                {{"titre":"Demain","debut":{},"fin":{}}}]"#,
            n - 60,
            n + 600,
            n + 86_400,
            n + 90_000
        );
        std::fs::write(&fichier, json).unwrap();
        // SAFETY: seul test à toucher cette variable, que rien d'autre ne lit pendant ce temps.
        unsafe { std::env::set_var(VARIABLE_ESSAI, &fichier) };
        let reponse = evenements_proches().unwrap();
        // SAFETY: même variable, même test.
        unsafe { std::env::remove_var(VARIABLE_ESSAI) };
        assert!(reponse.acces);
        assert_eq!(reponse.evenements.len(), 1);
        let e = &reponse.evenements[0];
        assert_eq!((e.titre.as_str(), e.en_cours), ("En cours", true));
        assert_eq!(e.lien_teams.as_deref(), Some("https://teams.microsoft.com/l/x"));
        assert_eq!(e.participants, ["Alice"]);
    }
}
