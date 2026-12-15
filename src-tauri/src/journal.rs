//! Journal quotidien (`Journal/AAAA/AAAA-MM-JJ.md`) et capture rapide vers `Inbox.md`.

use std::fs;
use std::io::Write;
use std::path::Path;

use chrono::{Datelike, NaiveDate, NaiveDateTime};

use crate::erreur::{Erreur, Resultat};
use crate::langue::{self, Langue};
use crate::reunions::appliquer_modele;

const JOURS: [&str; 7] = ["Lundi", "Mardi", "Mercredi", "Jeudi", "Vendredi", "Samedi", "Dimanche"];
const MOIS: [&str; 12] = [
    "janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre",
    "décembre",
];

const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November",
    "December",
];

pub const MODELE: &str = "# {{titre}}\n\n";
pub const BOITE: &str = "Inbox.md";

/// « Mercredi 9 décembre 2026 », ou « Wednesday 9 December 2026 » en anglais.
pub fn date_longue(date: NaiveDate, langue: Langue) -> String {
    let (jours, mois) = match langue {
        Langue::Fr => (JOURS, MOIS),
        Langue::En => (DAYS, MONTHS),
    };
    let jour = if date.day() == 1 && langue == Langue::Fr { "1er".to_string() } else { date.day().to_string() };
    format!(
        "{} {} {} {}",
        jours[date.weekday().num_days_from_monday() as usize],
        jour,
        mois[date.month0() as usize],
        date.year()
    )
}

/// Chemin de la note du jour, créée depuis le modèle si elle n'existe pas encore.
pub fn ouvrir(racine: &Path, maintenant: NaiveDateTime) -> Resultat<String> {
    ouvrir_a(racine, maintenant.date(), maintenant)
}

/// Comme `ouvrir_a`, pour une date écrite AAAA-MM-JJ, ou pour aujourd'hui sans date.
pub fn ouvrir_au(racine: &Path, date: Option<&str>, maintenant: NaiveDateTime) -> Resultat<String> {
    let jour = match date {
        Some(texte) => NaiveDate::parse_from_str(texte, "%Y-%m-%d")
            .map_err(|_| Erreur::message(format!("date de journal invalide : {texte}")))?,
        None => maintenant.date(),
    };
    ouvrir_a(racine, jour, maintenant)
}

/// Chemin de la note du journal pour `date`, passée ou à venir, créée depuis le modèle si elle
/// n'existe pas encore. La variable `{{heure}}` du modèle reste l'heure de la création.
pub fn ouvrir_a(racine: &Path, date: NaiveDate, maintenant: NaiveDateTime) -> Resultat<String> {
    let dossier = format!("Journal/{}", date.format("%Y"));
    let relatif = format!("{dossier}/{}.md", date.format("%Y-%m-%d"));
    let chemin = racine.join(&relatif);
    if chemin.exists() {
        return Ok(relatif);
    }
    crate::fichiers::creer_dossiers(racine, &dossier)?;
    let modele = crate::modeles::lire(racine, "journal").unwrap_or_else(|| MODELE.to_string());
    let contenu = appliquer_modele(
        &modele,
        &[
            ("titre", date_longue(date, langue::actuelle())),
            ("date", date.format("%Y-%m-%d").to_string()),
            ("heure", maintenant.format("%H:%M").to_string()),
        ],
    );
    let mut fichier = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&chemin)
        .map_err(|e| Erreur::message(format!("note du jour non créée : {e}")))?;
    fichier.write_all(contenu.as_bytes())?;
    // Dans un dossier rangé à la main, la note prend sa place parmi les dates au lieu d'aller à la fin.
    let _ = crate::ordre::inserer_a_sa_place(racine, &relatif);
    Ok(relatif)
}

/// Ajoute une saisie rapide à la fin de `Inbox.md`, datée, sans toucher au reste du fichier.
pub fn capturer(racine: &Path, texte: &str, maintenant: NaiveDateTime) -> Resultat<()> {
    let lignes: Vec<&str> = texte.trim().lines().map(str::trim_end).collect();
    if lignes.is_empty() {
        return Err(Erreur::message("rien à ajouter"));
    }
    // Une puce par capture ; les lignes suivantes restent dans la puce.
    let mut entree = format!("- {} : {}\n", maintenant.format("%Y-%m-%d %H:%M"), lignes[0]);
    for ligne in &lignes[1..] {
        entree.push_str(if ligne.is_empty() { "" } else { "  " });
        entree.push_str(ligne);
        entree.push('\n');
    }
    let chemin = racine.join(BOITE);
    let existant = match fs::read_to_string(&chemin) {
        Ok(texte) => texte,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => "# Inbox\n\n".to_string(),
        Err(e) => return Err(e.into()),
    };
    let separateur = if existant.is_empty() || existant.ends_with('\n') { "" } else { "\n" };
    crate::fichiers::ecrire(racine, BOITE, &format!("{existant}{separateur}{entree}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quand(texte: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(texte, "%Y-%m-%dT%H:%M").unwrap()
    }

    #[test]
    fn ecrit_la_date_en_toutes_lettres() {
        assert_eq!(date_longue(NaiveDate::from_ymd_opt(2026, 12, 9).unwrap(), Langue::Fr), "Mercredi 9 décembre 2026");
        assert_eq!(date_longue(NaiveDate::from_ymd_opt(2027, 8, 1).unwrap(), Langue::Fr), "Dimanche 1er août 2027");
        assert_eq!(date_longue(NaiveDate::from_ymd_opt(2026, 12, 9).unwrap(), Langue::En), "Wednesday 9 December 2026");
        assert_eq!(date_longue(NaiveDate::from_ymd_opt(2027, 8, 1).unwrap(), Langue::En), "Sunday 1 August 2027");
    }

    #[test]
    fn cree_la_note_du_jour_une_seule_fois() {
        let d = tempfile::tempdir().unwrap();
        let chemin = ouvrir(d.path(), quand("2026-12-09T08:30")).unwrap();
        assert_eq!(chemin, "Journal/2026/2026-12-09.md");
        assert_eq!(fs::read_to_string(d.path().join(&chemin)).unwrap(), "# Mercredi 9 décembre 2026\n\n");
        fs::write(d.path().join(&chemin), "mes notes").unwrap();
        assert_eq!(ouvrir(d.path(), quand("2026-12-09T17:00")).unwrap(), chemin);
        assert_eq!(fs::read_to_string(d.path().join(&chemin)).unwrap(), "mes notes");
        assert_eq!(ouvrir(d.path(), quand("2027-01-01T00:05")).unwrap(), "Journal/2027/2027-01-01.md");
    }

    #[test]
    fn cree_la_note_d_une_autre_date() {
        let d = tempfile::tempdir().unwrap();
        let hier = NaiveDate::from_ymd_opt(2025, 11, 30).unwrap();
        let chemin = ouvrir_a(d.path(), hier, quand("2026-12-09T08:30")).unwrap();
        assert_eq!(chemin, "Journal/2025/2025-11-30.md");
        assert_eq!(fs::read_to_string(d.path().join(&chemin)).unwrap(), "# Dimanche 30 novembre 2025\n\n");
        // Une note déjà écrite n'est pas touchée.
        fs::write(d.path().join(&chemin), "déjà là").unwrap();
        assert_eq!(ouvrir_a(d.path(), hier, quand("2026-12-10T08:30")).unwrap(), chemin);
        assert_eq!(fs::read_to_string(d.path().join(&chemin)).unwrap(), "déjà là");
    }

    #[test]
    fn une_date_rattrapee_se_range_parmi_les_autres() {
        let d = tempfile::tempdir().unwrap();
        for jour in ["2026-12-01", "2026-12-05", "2026-12-09"] {
            ouvrir_a(d.path(), NaiveDate::parse_from_str(jour, "%Y-%m-%d").unwrap(), quand("2026-12-09T08:30")).unwrap();
        }
        // Le dossier est rangé à la main : le 9 est placé avant le 5.
        crate::ordre::placer(d.path(), "Journal/2026/2026-12-09.md", "Journal/2026/2026-12-05.md", false).unwrap();
        ouvrir_a(d.path(), NaiveDate::from_ymd_opt(2026, 12, 3).unwrap(), quand("2026-12-09T08:30")).unwrap();
        let mut arbre = crate::fichiers::lister(d.path()).unwrap();
        crate::ordre::appliquer(d.path(), &mut arbre);
        let noms: Vec<&str> = arbre[0].enfants[0].enfants.iter().map(|n| n.nom.as_str()).collect();
        assert_eq!(noms, ["2026-12-01.md", "2026-12-03.md", "2026-12-09.md", "2026-12-05.md"]);
    }

    #[test]
    fn le_journal_suit_le_modele_de_l_espace() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join(".carnet/modeles")).unwrap();
        fs::write(d.path().join(".carnet/modeles/journal.md"), "# {{date}}\n\n## Fait\n").unwrap();
        let chemin = ouvrir(d.path(), quand("2026-12-09T08:30")).unwrap();
        assert_eq!(fs::read_to_string(d.path().join(chemin)).unwrap(), "# 2026-12-09\n\n## Fait\n");
    }

    #[test]
    fn la_capture_s_ajoute_a_la_fin_de_la_boite() {
        let d = tempfile::tempdir().unwrap();
        capturer(d.path(), "  rappeler Paul  \n", quand("2026-12-09T09:05")).unwrap();
        assert_eq!(fs::read_to_string(d.path().join(BOITE)).unwrap(), "# Inbox\n\n- 2026-12-09 09:05 : rappeler Paul\n");
        capturer(d.path(), "idée\n\nsur deux paragraphes", quand("2026-12-09T09:10")).unwrap();
        assert_eq!(
            fs::read_to_string(d.path().join(BOITE)).unwrap(),
            "# Inbox\n\n- 2026-12-09 09:05 : rappeler Paul\n- 2026-12-09 09:10 : idée\n\n  sur deux paragraphes\n"
        );
        assert!(capturer(d.path(), "  \n ", quand("2026-12-09T09:11")).is_err());
    }

    #[test]
    fn la_capture_respecte_une_boite_sans_saut_de_ligne_final() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join(BOITE), "déjà là").unwrap();
        capturer(d.path(), "suite", quand("2026-12-09T09:05")).unwrap();
        assert_eq!(fs::read_to_string(d.path().join(BOITE)).unwrap(), "déjà là\n- 2026-12-09 09:05 : suite\n");
    }
}
