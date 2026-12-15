//! Notes de réunion : choix de l'événement du calendrier et création de la note depuis un modèle.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::LazyLock;

use chrono::{Local, NaiveDateTime, TimeZone};
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::langue::Langue;
use crate::erreur::{Erreur, Resultat};

pub const DOSSIER: &str = "Réunions";

/// Événement tel que lu dans le calendrier.
#[derive(Deserialize, Clone, Debug, Default)]
pub struct Brut {
    pub titre: String,
    /// Début et fin en secondes depuis 1970.
    pub debut: i64,
    pub fin: i64,
    #[serde(default)]
    pub journee: bool,
    #[serde(default)]
    pub lieu: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub participants: Vec<String>,
}

/// Événement proposé pour une note de réunion.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Evenement {
    pub titre: String,
    /// Début à l'heure locale, `AAAA-MM-JJTHH:MM`.
    pub debut: String,
    pub fin: String,
    pub lieu: Option<String>,
    pub participants: Vec<String>,
    pub lien_teams: Option<String>,
    pub en_cours: bool,
}

static LIEN_TEAMS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"https://teams\.(?:microsoft|live)\.com/[^\s<>"'\])]+"#).unwrap());

/// Premier lien de réunion Teams trouvé dans les textes de l'événement.
pub fn lien_teams<'a>(textes: impl IntoIterator<Item = &'a str>) -> Option<String> {
    textes.into_iter().find_map(|t| LIEN_TEAMS.find(t)).map(|m| m.as_str().trim_end_matches(['.', ',']).to_string())
}

fn heure_locale(secondes: i64) -> String {
    Local.timestamp_opt(secondes, 0).single().map(|d| d.format("%Y-%m-%dT%H:%M").to_string()).unwrap_or_default()
}

const HORIZON: i64 = 3600;

/// Réunions en cours, puis celles qui commencent dans l'heure. Les événements sur la journée
/// entière sont écartés.
pub fn proches(bruts: &[Brut], maintenant: i64) -> Vec<Evenement> {
    let mut retenus: Vec<&Brut> =
        bruts.iter().filter(|b| !b.journee && b.fin > maintenant && b.debut <= maintenant + HORIZON).collect();
    retenus.sort_by_key(|b| (b.debut > maintenant, b.debut, b.titre.clone()));
    retenus
        .into_iter()
        .map(|b| Evenement {
            titre: b.titre.trim().to_string(),
            debut: heure_locale(b.debut),
            fin: heure_locale(b.fin),
            lieu: b.lieu.as_deref().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("https://")).map(String::from),
            participants: b.participants.clone(),
            lien_teams: lien_teams([b.url.as_deref(), b.lieu.as_deref(), b.notes.as_deref()].into_iter().flatten()),
            en_cours: b.debut <= maintenant,
        })
        .collect()
}

pub const MODELE: &str = "\
---
date: {{date}}
heure: \"{{heure}}\"
participants: {{participants}}
type: réunion
---
# {{titre}}

[Rejoindre la réunion Teams]({{lien_teams}})

Réunion précédente : {{precedente}}

## Ordre du jour

## Notes

## Décisions

## Actions

- [ ] 
";

pub const MODELE_EN: &str = "\
---
date: {{date}}
time: \"{{heure}}\"
participants: {{participants}}
type: meeting
---
# {{titre}}

[Join the Teams meeting]({{lien_teams}})

Previous meeting: {{precedente}}

## Agenda

## Notes

## Decisions

## Actions

- [ ] 
";

pub const DOSSIER_EN: &str = "Meetings";

/// Dossier des notes de réunion : celui de la langue, sauf si seul celui de l'autre langue existe.
fn dossier(racine: &Path, langue: Langue) -> &'static str {
    let (voulu, autre) = match langue {
        Langue::Fr => (DOSSIER, DOSSIER_EN),
        Langue::En => (DOSSIER_EN, DOSSIER),
    };
    if !racine.join(voulu).is_dir() && racine.join(autre).is_dir() { autre } else { voulu }
}

/// Variables qui, vides, font disparaître la ligne qui les contient.
const FACULTATIVES: [&str; 2] = ["lien_teams", "precedente"];

/// Remplace les variables `{{nom}}` d'un modèle. Une variable inconnue est laissée telle quelle.
pub fn appliquer_modele(modele: &str, variables: &[(&str, String)]) -> String {
    let mut sortie = String::with_capacity(modele.len());
    let mut retiree = false;
    for ligne in modele.split_inclusive('\n') {
        let vide = FACULTATIVES.iter().any(|nom| {
            ligne.contains(&format!("{{{{{nom}}}}}"))
                && variables.iter().any(|(n, valeur)| n == nom && valeur.is_empty())
        });
        if vide {
            retiree = true;
            continue;
        }
        // La ligne vide qui suivait une ligne retirée part avec elle.
        if retiree && ligne.trim().is_empty() {
            retiree = false;
            continue;
        }
        retiree = false;
        let mut texte = ligne.to_string();
        for (nom, valeur) in variables {
            texte = texte.replace(&format!("{{{{{nom}}}}}"), valeur);
        }
        sortie.push_str(&texte);
    }
    sortie
}

/// Titre utilisable comme nom de fichier.
fn nom_de_fichier(titre: &str, defaut: &str) -> String {
    let propre: String = titre.chars().map(|c| if c.is_control() || "/:\\".contains(c) { ' ' } else { c }).collect();
    let propre = propre.split_whitespace().collect::<Vec<_>>().join(" ");
    let propre: String = propre.trim_matches(['.', ' ']).chars().take(120).collect();
    if propre.trim().is_empty() { defaut.to_string() } else { propre.trim().to_string() }
}

fn encoder_cible(nom: &str) -> String {
    nom.chars()
        .map(|c| if " ()<>".contains(c) { format!("%{:02X}", c as u32) } else { c.to_string() })
        .collect()
}

/// Note la plus récente du même titre, antérieure à `date`.
fn precedente(dossier: &Path, titre: &str, date: &str) -> Option<String> {
    let suffixe = format!(" - {titre}.md");
    fs::read_dir(dossier)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|nom| {
            nom.len() == 10 + suffixe.len()
                && nom.ends_with(&suffixe)
                && chrono::NaiveDate::parse_from_str(&nom[..10], "%Y-%m-%d").is_ok()
                && &nom[..10] < date
        })
        .max()
}

fn lire_modele(racine: &Path, langue: Langue) -> String {
    match langue {
        Langue::Fr => crate::modeles::lire(racine, "réunion").unwrap_or_else(|| MODELE.to_string()),
        Langue::En => crate::modeles::lire(racine, "meeting").unwrap_or_else(|| MODELE_EN.to_string()),
    }
}

/// Crée `Réunions/AAAA-MM-JJ - <titre>.md` depuis le modèle et renvoie son chemin dans l'espace.
/// Si la note existe déjà, elle est renvoyée telle quelle, sans être modifiée.
pub fn creer(racine: &Path, evenement: Option<&Evenement>, maintenant: NaiveDateTime) -> Resultat<String> {
    creer_en(racine, evenement, maintenant, crate::langue::actuelle())
}

/// Comme `creer`, dans une langue donnée : en anglais le dossier est `Meetings`.
pub fn creer_en(racine: &Path, evenement: Option<&Evenement>, maintenant: NaiveDateTime, langue: Langue) -> Resultat<String> {
    let sans_titre = if langue == Langue::En { "Meeting" } else { "Réunion" };
    let nom_dossier = dossier(racine, langue);
    let debut = evenement
        .and_then(|e| NaiveDateTime::parse_from_str(&e.debut, "%Y-%m-%dT%H:%M").ok())
        .unwrap_or(maintenant);
    let date = debut.format("%Y-%m-%d").to_string();
    let titre_complet = evenement.map(|e| e.titre.trim()).filter(|t| !t.is_empty()).unwrap_or(sans_titre);
    let titre = nom_de_fichier(titre_complet, sans_titre);

    let dossier = racine.join(nom_dossier);
    crate::fichiers::creer_dossiers(racine, nom_dossier)?;
    let nom = format!("{date} - {titre}.md");
    let relatif = format!("{nom_dossier}/{nom}");
    let chemin = dossier.join(&nom);
    if chemin.exists() {
        return Ok(relatif);
    }

    let participants = evenement.map(|e| e.participants.as_slice()).unwrap_or_default();
    let lien = evenement.and_then(|e| e.lien_teams.as_deref()).map(encoder_cible).unwrap_or_default();
    let precedente = precedente(&dossier, &titre, &date)
        .map(|n| format!("[{}]({})", n.trim_end_matches(".md"), encoder_cible(&n)))
        .unwrap_or_default();
    let contenu = appliquer_modele(
        &lire_modele(racine, langue),
        &[
            ("date", date),
            ("heure", debut.format("%H:%M").to_string()),
            ("titre", titre_complet.split_whitespace().collect::<Vec<_>>().join(" ")),
            // Une liste JSON est aussi une liste YAML valide, guillemets et accents compris.
            ("participants", serde_json::to_string(participants)?.replace("\",\"", "\", \"")),
            ("lien_teams", lien),
            ("precedente", precedente),
        ],
    );
    let mut fichier = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&chemin)
        .map_err(|e| Erreur::message(format!("note de réunion non créée : {e}")))?;
    fichier.write_all(contenu.as_bytes())?;
    Ok(relatif)
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: i64 = 1_800_000_000;

    fn brut(titre: &str, debut: i64, fin: i64) -> Brut {
        Brut { titre: titre.into(), debut, fin, ..Default::default() }
    }

    fn quand(texte: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(texte, "%Y-%m-%dT%H:%M").unwrap()
    }

    fn evenement(titre: &str, debut: &str) -> Evenement {
        Evenement {
            titre: titre.into(),
            debut: debut.into(),
            fin: debut.into(),
            lieu: None,
            participants: vec!["Alice Martin".into(), "Bob \"le DBA\" Durand".into()],
            lien_teams: Some("https://teams.microsoft.com/l/meetup-join/19%3ameeting_abc/0?context=%7b%22Tid%22%7d".into()),
            en_cours: true,
        }
    }

    #[test]
    fn retient_la_reunion_en_cours_et_celles_de_l_heure() {
        let bruts = [
            brut("Terminée", T0 - 7200, T0 - 3600),
            brut("Dans 30 minutes", T0 + 1800, T0 + 5400),
            brut("En cours", T0 - 600, T0 + 1200),
            brut("Dans deux heures", T0 + 7200, T0 + 9000),
            Brut { journee: true, ..brut("Congés", T0 - 40_000, T0 + 40_000) },
            brut("Dans une heure pile", T0 + 3600, T0 + 7200),
        ];
        let proches = proches(&bruts, T0);
        assert_eq!(proches.iter().map(|e| e.titre.as_str()).collect::<Vec<_>>(), ["En cours", "Dans 30 minutes", "Dans une heure pile"]);
        assert_eq!(proches.iter().map(|e| e.en_cours).collect::<Vec<_>>(), [true, false, false]);
        assert_eq!(proches[0].debut, heure_locale(T0 - 600));
        assert!(super::proches(&[], T0).is_empty());
    }

    #[test]
    fn trouve_le_lien_teams_dans_le_lieu_ou_les_notes() {
        let notes = "Rejoindre la réunion\n<https://teams.microsoft.com/l/meetup-join/19%3ameeting_xyz/0?context=abc>\nID : 123";
        assert_eq!(
            lien_teams([notes]).as_deref(),
            Some("https://teams.microsoft.com/l/meetup-join/19%3ameeting_xyz/0?context=abc")
        );
        assert_eq!(lien_teams(["Salle B", "voir https://teams.live.com/meet/94."]).as_deref(), Some("https://teams.live.com/meet/94"));
        assert_eq!(lien_teams(["https://exemple.fr/teams.microsoft.com", "Salle B"]), None);
        let b = Brut { lieu: Some("https://teams.microsoft.com/l/x".into()), ..brut("Point", T0, T0 + 60) };
        let e = &proches(&[b], T0)[0];
        assert_eq!((e.lieu.as_deref(), e.lien_teams.as_deref()), (None, Some("https://teams.microsoft.com/l/x")));
    }

    #[test]
    fn le_modele_retire_les_lignes_facultatives_vides() {
        let modele = "# {{titre}}\n\n[Teams]({{lien_teams}})\n\nPrécédente : {{precedente}}\n\n## Notes\n{{inconnue}}\n";
        let sans = appliquer_modele(modele, &[("titre", "Point".into()), ("lien_teams", String::new()), ("precedente", String::new())]);
        assert_eq!(sans, "# Point\n\n## Notes\n{{inconnue}}\n");
        let avec = appliquer_modele(modele, &[("titre", "Point".into()), ("lien_teams", "https://t".into()), ("precedente", String::new())]);
        assert_eq!(avec, "# Point\n\n[Teams](https://t)\n\n## Notes\n{{inconnue}}\n");
    }

    #[test]
    fn cree_la_note_depuis_l_evenement() {
        let d = tempfile::tempdir().unwrap();
        let e = evenement("Comité  sécurité : point / hebdo", "2026-12-09T14:00");
        let chemin = creer(d.path(), Some(&e), quand("2026-12-09T13:58")).unwrap();
        assert_eq!(chemin, "Réunions/2026-12-09 - Comité sécurité point hebdo.md");
        let texte = fs::read_to_string(d.path().join(&chemin)).unwrap();
        assert!(texte.starts_with("---\ndate: 2026-12-09\nheure: \"14:00\"\nparticipants: [\"Alice Martin\", \"Bob \\\"le DBA\\\" Durand\"]\ntype: réunion\n---\n# Comité sécurité : point / hebdo\n\n[Rejoindre la réunion Teams](https://teams.microsoft.com/l/meetup-join/19%3ameeting_abc/0?context=%7b%22Tid%22%7d)\n\n## Ordre du jour\n"), "{texte}");
        assert!(texte.ends_with("## Décisions\n\n## Actions\n\n- [ ] \n"));
        assert!(!texte.contains("précédente"));
    }

    #[test]
    fn sans_evenement_la_note_est_vierge() {
        let d = tempfile::tempdir().unwrap();
        let chemin = creer(d.path(), None, quand("2026-12-09T09:05")).unwrap();
        assert_eq!(chemin, "Réunions/2026-12-09 - Réunion.md");
        let texte = fs::read_to_string(d.path().join(&chemin)).unwrap();
        assert!(texte.starts_with("---\ndate: 2026-12-09\nheure: \"09:05\"\nparticipants: []\ntype: réunion\n---\n# Réunion\n\n## Ordre du jour\n"), "{texte}");
    }

    #[test]
    fn ne_remplace_pas_une_note_existante() {
        let d = tempfile::tempdir().unwrap();
        let e = evenement("Point", "2026-12-09T14:00");
        let chemin = creer(d.path(), Some(&e), quand("2026-12-09T14:00")).unwrap();
        fs::write(d.path().join(&chemin), "mes notes").unwrap();
        assert_eq!(creer(d.path(), Some(&e), quand("2026-12-09T14:30")).unwrap(), chemin);
        assert_eq!(fs::read_to_string(d.path().join(&chemin)).unwrap(), "mes notes");
    }

    #[test]
    fn relie_la_reunion_precedente_du_meme_titre() {
        let d = tempfile::tempdir().unwrap();
        let dossier = d.path().join(DOSSIER);
        fs::create_dir_all(&dossier).unwrap();
        for nom in ["2026-11-25 - Point (hebdo).md", "2026-12-02 - Point (hebdo).md", "2026-12-16 - Point (hebdo).md", "2026-12-08 - Autre.md", "brouillon - Point (hebdo).md"] {
            fs::write(dossier.join(nom), "").unwrap();
        }
        let chemin = creer(d.path(), Some(&evenement("Point (hebdo)", "2026-12-09T10:00")), quand("2026-12-09T10:00")).unwrap();
        let texte = fs::read_to_string(d.path().join(chemin)).unwrap();
        assert!(texte.contains("\nRéunion précédente : [2026-12-02 - Point (hebdo)](2026-12-02%20-%20Point%20%28hebdo%29.md)\n"), "{texte}");
    }

    #[test]
    fn utilise_le_modele_de_l_espace_s_il_existe() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join(".carnet/modeles")).unwrap();
        fs::write(d.path().join(".carnet/modeles/réunion.md"), "# {{titre}} du {{date}} à {{heure}}\n").unwrap();
        let chemin = creer(d.path(), Some(&evenement("Point", "2026-12-09T10:00")), quand("2026-12-09T10:00")).unwrap();
        assert_eq!(fs::read_to_string(d.path().join(chemin)).unwrap(), "# Point du 2026-12-09 à 10:00\n");
    }

    #[test]
    fn en_anglais_la_note_va_dans_meetings_avec_le_modele_anglais() {
        let d = tempfile::tempdir().unwrap();
        let relatif = creer_en(d.path(), None, quand("2026-12-10T09:30"), Langue::En).unwrap();
        assert_eq!(relatif, "Meetings/2026-12-10 - Meeting.md");
        let texte = fs::read_to_string(d.path().join(&relatif)).unwrap();
        assert!(texte.contains("type: meeting") && texte.contains("## Decisions"), "{texte}");
    }

    #[test]
    fn le_dossier_existant_de_l_autre_langue_est_garde() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir(d.path().join(DOSSIER)).unwrap();
        let relatif = creer_en(d.path(), None, quand("2026-12-10T09:30"), Langue::En).unwrap();
        assert!(relatif.starts_with("Réunions/"), "{relatif}");
    }
}
