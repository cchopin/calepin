//! Extraction des actions ouvertes : les cases non cochées des notes,
//! au format `- [ ] @personne tâche (AAAA-MM-JJ)`.

use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use chrono::NaiveDate;
use regex::Regex;
use serde::Serialize;

use crate::erreur::Resultat;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Action {
    pub chemin: String,
    /// Numéro de ligne dans la note, à partir de 1.
    pub ligne: usize,
    /// Texte de l'action, sans la case ni l'échéance.
    pub texte: String,
    pub personnes: Vec<String>,
    /// Échéance au format AAAA-MM-JJ.
    pub echeance: Option<String>,
}

static CASE_VIDE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(?:>\s*)*(?:[-*+]|\d+[.)])\s+\[ \]\s+(.*\S)\s*$").unwrap());
// L'arobase doit ouvrir un mot : une adresse de courriel ne désigne personne.
static PERSONNE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|[\s(,;])@([\p{L}\p{N}][\p{L}\p{N}_.-]*)").unwrap());
static ECHEANCE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s*\((\d{4}-\d{2}-\d{2})\)").unwrap());

/// Action portée par une ligne, s'il y en a une.
fn analyser_ligne(ligne: &str) -> Option<(String, Vec<String>, Option<String>)> {
    let contenu = CASE_VIDE.captures(ligne)?.get(1)?.as_str();
    // Dernière date valide entre parenthèses.
    let echeance = ECHEANCE
        .captures_iter(contenu)
        .filter(|c| NaiveDate::parse_from_str(&c[1], "%Y-%m-%d").is_ok())
        .last();
    let (texte, date) = match echeance {
        Some(c) => {
            let tout = c.get(0).unwrap();
            let texte = format!("{}{}", &contenu[..tout.start()], &contenu[tout.end()..]);
            (texte.trim().to_string(), Some(c[1].to_string()))
        }
        None => (contenu.to_string(), None),
    };
    if texte.is_empty() {
        return None;
    }
    let mut personnes: Vec<String> = Vec::new();
    for c in PERSONNE.captures_iter(&texte) {
        let nom = c[1].trim_end_matches(['.', '-']).to_string();
        if !nom.is_empty() && !personnes.contains(&nom) {
            personnes.push(nom);
        }
    }
    Some((texte, personnes, date))
}

/// Actions ouvertes d'une note. L'en-tête YAML et les blocs de code sont ignorés.
pub fn extraire(chemin: &str, texte: &str) -> Vec<Action> {
    let mut actions = Vec::new();
    let mut cloture: Option<char> = None;
    let mut entete = false;
    for (i, ligne) in texte.lines().enumerate() {
        let nue = ligne.trim();
        if i == 0 && nue == "---" {
            entete = true;
            continue;
        }
        if entete {
            entete = nue != "---" && nue != "...";
            continue;
        }
        let marque = ["```", "~~~"]
            .iter()
            .find(|m| nue.starts_with(**m))
            .map(|m| m.chars().next().unwrap());
        match (cloture, marque) {
            (None, Some(m)) => {
                cloture = Some(m);
                continue;
            }
            (Some(ouvert), Some(m)) if ouvert == m => {
                cloture = None;
                continue;
            }
            (Some(_), _) => continue,
            (None, None) => {}
        }
        if let Some((texte, personnes, echeance)) = analyser_ligne(ligne) {
            actions.push(Action {
                chemin: chemin.to_string(),
                ligne: i + 1,
                texte,
                personnes,
                echeance,
            });
        }
    }
    actions
}

const TAILLE_MAX: u64 = 2 * 1024 * 1024;

fn parcourir(racine: &Path, dossier: &Path, actions: &mut Vec<Action>) -> Resultat<()> {
    let mut entrees: Vec<_> = fs::read_dir(dossier)?.filter_map(Result::ok).collect();
    entrees.sort_by_key(|e| e.file_name());
    for entree in entrees {
        let nom = entree.file_name().to_string_lossy().into_owned();
        if nom.starts_with('.') {
            continue;
        }
        let chemin = entree.path();
        let Ok(genre) = entree.file_type() else {
            continue;
        };
        if genre.is_dir() {
            if nom != "assets" {
                parcourir(racine, &chemin, actions)?;
            }
        } else if genre.is_file() && nom.to_lowercase().ends_with(".md") {
            if entree
                .metadata()
                .map(|m| m.len() > TAILLE_MAX)
                .unwrap_or(true)
            {
                continue;
            }
            // Une note illisible (encodage) est laissée de côté sans interrompre le relevé.
            if let Ok(texte) = fs::read_to_string(&chemin) {
                let relatif = crate::fichiers::relatif(racine, &chemin);
                actions.extend(extraire(&relatif, &texte));
            }
        }
    }
    Ok(())
}

/// Actions ouvertes de toutes les notes d'un espace.
pub fn lister(racine: &Path) -> Resultat<Vec<Action>> {
    let mut actions = Vec::new();
    parcourir(racine, racine, &mut actions)?;
    Ok(actions)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn une(ligne: &str) -> Option<Action> {
        extraire("n.md", ligne).into_iter().next()
    }

    #[test]
    fn lit_le_format_complet() {
        let a = une("- [ ] @claire vérifier les sauvegardes (2026-12-15)").unwrap();
        assert_eq!(a.texte, "@claire vérifier les sauvegardes");
        assert_eq!(a.personnes, ["claire"]);
        assert_eq!(a.echeance.as_deref(), Some("2026-12-15"));
        assert_eq!(a.ligne, 1);
    }

    #[test]
    fn personne_et_echeance_sont_facultatives() {
        let a = une("* [ ] relancer l'éditeur").unwrap();
        assert_eq!(
            (a.texte.as_str(), a.personnes.len(), a.echeance),
            ("relancer l'éditeur", 0, None)
        );
        assert_eq!(
            une("1. [ ] @jean-marc et @zoé : plan de reprise")
                .unwrap()
                .personnes,
            ["jean-marc", "zoé"]
        );
        assert_eq!(une("  - [ ] sous-tâche @Léa.").unwrap().personnes, ["Léa"]);
        assert_eq!(
            une("> - [ ] dans une citation").unwrap().texte,
            "dans une citation"
        );
    }

    #[test]
    fn ignore_les_cases_cochees_et_les_cases_vides() {
        assert!(une("- [x] fait").is_none());
        assert!(une("- [X] fait").is_none());
        assert!(une("- [ ] ").is_none());
        assert!(une("- [ ]").is_none());
        assert!(une("- [ ] (2026-12-15)").is_none());
        assert!(une("texte avec [ ] au milieu").is_none());
    }

    #[test]
    fn une_adresse_de_courriel_n_est_pas_une_personne() {
        assert!(une("- [ ] écrire à support@exemple.fr")
            .unwrap()
            .personnes
            .is_empty());
        assert_eq!(
            une("- [ ] @paul écrit à a@b.fr, @paul relance")
                .unwrap()
                .personnes,
            ["paul"]
        );
    }

    #[test]
    fn seule_une_date_valide_est_une_echeance() {
        let a = une("- [ ] migrer (voir ticket 42) (2026-13-45)").unwrap();
        assert_eq!(
            (a.texte.as_str(), a.echeance),
            ("migrer (voir ticket 42) (2026-13-45)", None)
        );
        let b = une("- [ ] livrer (2026-01-10) puis recetter (2026-02-01)").unwrap();
        assert_eq!(
            (b.texte.as_str(), b.echeance.as_deref()),
            ("livrer (2026-01-10) puis recetter", Some("2026-02-01"))
        );
    }

    #[test]
    fn ignore_l_entete_et_les_blocs_de_code() {
        let texte = "---\ntitre: x\n- [ ] dans l'en-tête\n---\n# Note\n\n- [ ] vraie\n\n```md\n- [ ] dans du code\n```\n\n~~~\n- [ ] encore du code\n```\n~~~\n- [ ] seconde\n";
        let actions = extraire("n.md", texte);
        assert_eq!(
            actions
                .iter()
                .map(|a| (a.ligne, a.texte.as_str()))
                .collect::<Vec<_>>(),
            [(7, "vraie"), (17, "seconde")]
        );
    }

    #[test]
    fn releve_les_notes_d_un_espace() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("Réunions/assets")).unwrap();
        fs::create_dir_all(d.path().join(".carnet/modeles")).unwrap();
        fs::write(d.path().join("Réunions/a.md"), "- [ ] @x un\n- [x] deux\n").unwrap();
        fs::write(d.path().join("b.md"), "- [ ] trois (2026-01-02)\n").unwrap();
        fs::write(d.path().join("Réunions/assets/c.md"), "- [ ] masquée\n").unwrap();
        fs::write(d.path().join(".carnet/modeles/m.md"), "- [ ] modèle\n").unwrap();
        fs::write(d.path().join("notes.txt"), "- [ ] pas une note\n").unwrap();
        let actions = lister(d.path()).unwrap();
        assert_eq!(
            actions
                .iter()
                .map(|a| a.chemin.as_str())
                .collect::<Vec<_>>(),
            ["Réunions/a.md", "b.md"]
        );
    }
}
