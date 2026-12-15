//! Modèles de notes : fichiers Markdown de `.carnet/modeles/` des espaces, complétés par les
//! modèles fournis. Un modèle rangé dans un espace sert dans tous : à nom égal, celui de l'espace
//! où l'on se trouve l'emporte, puis le premier dans l'ordre des espaces. Un dossier peut avoir un modèle par défaut, noté dans `.carnet/reglages.json`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::erreur::{Erreur, Resultat};
use crate::liens::cle;

pub const DOSSIER: &str = ".carnet/modeles";

/// Espaces connus (identifiant, dossier), dans l'ordre de la configuration.
#[cfg(not(test))]
static ESPACES: std::sync::RwLock<Vec<(String, PathBuf)>> = std::sync::RwLock::new(Vec::new());
// Dans les tests, chaque test a sa propre liste : ils tournent en parallèle.
#[cfg(test)]
thread_local! {
    static ESPACES: std::cell::RefCell<Vec<(String, PathBuf)>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn espaces() -> Vec<(String, PathBuf)> {
    #[cfg(not(test))]
    return ESPACES.read().map(|e| e.clone()).unwrap_or_default();
    #[cfg(test)]
    return ESPACES.with(|e| e.borrow().clone());
}

/// À appeler quand la liste des espaces change : leurs modèles servent dans tous.
pub fn definir_espaces(espaces: Vec<(String, PathBuf)>) {
    #[cfg(not(test))]
    if let Ok(mut connus) = ESPACES.write() {
        *connus = espaces;
    }
    #[cfg(test)]
    ESPACES.with(|e| *e.borrow_mut() = espaces);
}

fn autres_espaces(racine: &Path) -> Vec<(String, PathBuf)> {
    espaces().into_iter().filter(|(_, chemin)| chemin != racine).collect()
}
const REGLAGES: &str = ".carnet/reglages.json";

pub const NOTE_SIMPLE: &str = "# {{titre}}\n\n";
pub const INCIDENT: &str = "\
---
date: {{date}}
type: incident
tags: [incident]
---
# {{titre}}

## Contexte

## Chronologie

- {{heure}} : 

## Impact

## Cause

## Résolution

## Actions

- [ ] 
";

pub const INCIDENT_EN: &str = "\
---
date: {{date}}
type: incident
tags: [incident]
---
# {{titre}}

## Context

## Timeline

- {{heure}}: 

## Impact

## Cause

## Resolution

## Actions

- [ ] 
";

/// Modèles fournis d'office. Un fichier du même nom dans l'espace les remplace.
pub fn fournis() -> [(&'static str, &'static str); 11] {
    fournis_en(crate::langue::actuelle())
}

/// Modèles fournis dans une langue donnée.
pub fn fournis_en(langue: crate::langue::Langue) -> [(&'static str, &'static str); 11] {
    if langue == crate::langue::Langue::En {
        return [
            ("simple note", NOTE_SIMPLE),
            ("meeting", crate::reunions::MODELE_EN),
            ("incident", INCIDENT_EN),
            ("journal", crate::journal::MODELE),
            ("decision", include_str!("../modeles/en/decision.md")),
            ("release", include_str!("../modeles/en/release.md")),
            ("one-on-one", include_str!("../modeles/en/one-on-one.md")),
            ("post-mortem", include_str!("../modeles/en/post-mortem.md")),
            ("procedure", include_str!("../modeles/en/procedure.md")),
            ("project", include_str!("../modeles/en/project.md")),
            ("weekly review", include_str!("../modeles/en/weekly-review.md")),
        ];
    }
    [
        ("note simple", NOTE_SIMPLE),
        ("réunion", crate::reunions::MODELE),
        ("incident", INCIDENT),
        ("journal", crate::journal::MODELE),
        ("décision", include_str!("../modeles/décision.md")),
        ("mise en production", include_str!("../modeles/mise en production.md")),
        ("point individuel", include_str!("../modeles/point individuel.md")),
        ("post-mortem", include_str!("../modeles/post-mortem.md")),
        ("procédure", include_str!("../modeles/procédure.md")),
        ("projet", include_str!("../modeles/projet.md")),
        ("revue hebdomadaire", include_str!("../modeles/revue hebdomadaire.md")),
    ]
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Modele {
    pub nom: String,
    /// Fait partie des modèles fournis.
    pub fourni: bool,
    /// Un fichier de l'espace le définit (ou remplace le modèle fourni).
    pub personnalise: bool,
    /// Fichier du modèle dans l'espace, s'il en a un.
    pub chemin: Option<String>,
    /// Espace qui range ce fichier, s'il n'est pas celui où l'on se trouve.
    pub espace: Option<String>,
}

/// Fichier d'un modèle : son chemin dans son espace, et cet espace s'il n'est pas celui demandé.
#[derive(Serialize, Debug, PartialEq)]
pub struct Emplacement {
    pub espace: Option<String>,
    pub chemin: String,
}

#[derive(Serialize, Deserialize, Default)]
struct Reglages {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    modeles_par_dossier: BTreeMap<String, String>,
    /// Réglages que cette version ne connaît pas : conservés tels quels.
    #[serde(flatten)]
    autres: serde_json::Map<String, serde_json::Value>,
}

fn lire_reglages(racine: &Path) -> Reglages {
    fs::read_to_string(racine.join(REGLAGES)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn ecrire_reglages(racine: &Path, reglages: &Reglages) -> Resultat<()> {
    crate::fichiers::creer_dossiers(racine, ".carnet")?;
    crate::fichiers::ecrire(racine, REGLAGES, &(serde_json::to_string_pretty(reglages)? + "\n"))
}

/// Fichiers de modèles de l'espace : (nom sans extension, chemin). Un lien symbolique qui sort
/// de l'espace est laissé de côté : son contenu finirait dans une note, puis sur le dépôt distant.
fn fichiers(racine: &Path) -> Vec<(String, PathBuf)> {
    let Ok(dossier) = crate::fichiers::resoudre(racine, DOSSIER) else { return Vec::new() };
    let Ok(entrees) = fs::read_dir(dossier) else { return Vec::new() };
    let mut trouves: Vec<(String, PathBuf)> = entrees
        .filter_map(Result::ok)
        .filter_map(|e| {
            let nom = e.file_name().to_string_lossy().into_owned();
            let base = nom.strip_suffix(".md").filter(|b| !b.starts_with('.'))?;
            let chemin = crate::fichiers::resoudre(racine, &format!("{DOSSIER}/{nom}")).ok()?;
            Some((base.to_string(), chemin))
        })
        .collect();
    trouves.sort();
    trouves
}

/// Fichiers de modèles de tous les espaces, ceux de `racine` d'abord, un seul par nom :
/// (nom, chemin, espace qui le range s'il n'est pas `racine`).
fn tous(racine: &Path) -> Vec<(String, PathBuf, Option<String>)> {
    let mut trouves: Vec<(String, PathBuf, Option<String>)> =
        fichiers(racine).into_iter().map(|(base, chemin)| (base, chemin, None)).collect();
    for (id, autre) in autres_espaces(racine) {
        for (base, chemin) in fichiers(&autre) {
            if !trouves.iter().any(|(connu, _, _)| cle(connu) == cle(&base)) {
                trouves.push((base, chemin, Some(id.clone())));
            }
        }
    }
    trouves
}

fn fichier(racine: &Path, nom: &str) -> Option<(String, PathBuf, Option<String>)> {
    let voulu = cle(nom);
    tous(racine).into_iter().find(|(base, _, _)| cle(base) == voulu)
}

pub fn lister(racine: &Path) -> Vec<Modele> {
    let presents = tous(racine);
    let chemin = |base: &str| format!("{DOSSIER}/{base}.md");
    let mut modeles: Vec<Modele> = fournis()
        .iter()
        .map(|(nom, _)| {
            let fichier = presents.iter().find(|(base, _, _)| cle(base) == cle(nom));
            Modele {
                nom: nom.to_string(),
                fourni: true,
                personnalise: fichier.is_some(),
                chemin: fichier.map(|(base, _, _)| chemin(base)),
                espace: fichier.and_then(|(_, _, espace)| espace.clone()),
            }
        })
        .collect();
    let mut propres: Vec<Modele> = presents
        .into_iter()
        .filter(|(base, _, _)| !fournis().iter().any(|(nom, _)| cle(nom) == cle(base)))
        .map(|(base, _, espace)| Modele { chemin: Some(chemin(&base)), nom: base, fourni: false, personnalise: true, espace })
        .collect();
    propres.sort_by_key(|m| cle(&m.nom));
    modeles.extend(propres);
    modeles
}

/// Texte d'un modèle : le fichier de l'espace, sinon le modèle fourni. Le nom se compare sans
/// casse ni accents (`reunion.md` vaut `réunion.md`).
pub fn lire(racine: &Path, nom: &str) -> Option<String> {
    if let Some((_, chemin, _)) = fichier(racine, nom) {
        if let Ok(texte) = fs::read_to_string(chemin) {
            return Some(texte);
        }
    }
    fournis().iter().find(|(n, _)| cle(n) == cle(nom)).map(|(_, texte)| texte.to_string())
}

/// Texte du modèle d'une nouvelle note : le modèle demandé, sinon celui du dossier. Sans
/// modèle, la note est vide.
pub fn texte_pour(racine: &Path, dossier: &str, modele: Option<&str>) -> Resultat<Option<String>> {
    match modele {
        Some(nom) => {
            Ok(Some(lire(racine, nom).ok_or_else(|| Erreur::message(format!("modèle introuvable : {nom}")))?))
        }
        None => Ok(pour_dossier(racine, dossier).and_then(|nom| lire(racine, &nom))),
    }
}

pub fn associations(racine: &Path) -> BTreeMap<String, String> {
    lire_reglages(racine).modeles_par_dossier
}

/// Modèle par défaut d'un dossier : le sien, sinon celui du dossier parent le plus proche.
pub fn pour_dossier(racine: &Path, dossier: &str) -> Option<String> {
    let associations = associations(racine);
    let mut courant = dossier.trim_matches('/');
    loop {
        if let Some(nom) = associations.get(courant) {
            return Some(nom.clone());
        }
        if courant.is_empty() {
            return None;
        }
        courant = courant.rfind('/').map(|i| &courant[..i]).unwrap_or("");
    }
}

/// Associe un modèle à un dossier (`""` pour tout l'espace), ou retire l'association.
pub fn associer(racine: &Path, dossier: &str, modele: Option<&str>) -> Resultat<()> {
    // Des réglages illisibles ne sont pas écrasés.
    crate::favoris::reglages(racine)?;
    let mut reglages = lire_reglages(racine);
    let dossier = dossier.trim_matches('/').to_string();
    match modele {
        Some(nom) => {
            if lire(racine, nom).is_none() {
                return Err(Erreur::message(format!("modèle introuvable : {nom}")));
            }
            reglages.modeles_par_dossier.insert(dossier, nom.to_string());
        }
        None => {
            if reglages.modeles_par_dossier.remove(&dossier).is_none() {
                return Ok(());
            }
        }
    }
    ecrire_reglages(racine, &reglages)
}

/// Un dossier a été renommé ou déplacé : ses associations, et celles de ses sous-dossiers, suivent.
pub fn suivre(racine: &Path, ancien: &str, nouveau: &str) -> Resultat<()> {
    crate::favoris::reglages(racine)?;
    let mut reglages = lire_reglages(racine);
    let prefixe = format!("{ancien}/");
    let concernes: Vec<String> = reglages
        .modeles_par_dossier
        .keys()
        .filter(|d| d.as_str() == ancien || d.starts_with(&prefixe))
        .cloned()
        .collect();
    if concernes.is_empty() {
        return Ok(());
    }
    for dossier in concernes {
        if let Some(modele) = reglages.modeles_par_dossier.remove(&dossier) {
            reglages.modeles_par_dossier.insert(format!("{nouveau}{}", &dossier[ancien.len()..]), modele);
        }
    }
    ecrire_reglages(racine, &reglages)
}

/// Rend un modèle modifiable : crée son fichier dans l'espace s'il n'existe pas (copie du modèle
/// fourni, ou modèle neuf) et renvoie son chemin dans l'espace.
pub fn preparer(racine: &Path, nom: &str) -> Resultat<Emplacement> {
    if let Some((base, _, espace)) = fichier(racine, nom) {
        return Ok(Emplacement { espace, chemin: format!("{DOSSIER}/{base}.md") });
    }
    let nom = crate::fichiers::valider_nom(nom)?;
    let nom = nom.strip_suffix(".md").unwrap_or(nom);
    let contenu = fournis().iter().find(|(n, _)| cle(n) == cle(nom)).map(|(_, t)| *t).unwrap_or(NOTE_SIMPLE);
    crate::fichiers::creer_dossiers(racine, DOSSIER)?;
    let relatif = format!("{DOSSIER}/{nom}.md");
    crate::fichiers::ecrire(racine, &relatif, contenu)?;
    Ok(Emplacement { espace: None, chemin: relatif })
}

/// Renomme le fichier d'un modèle, où qu'il soit rangé. Les dossiers de tous les espaces qui
/// l'avaient pour modèle par défaut le gardent sous son nouveau nom. Un modèle fourni ne se
/// renomme pas. Renvoie le nouvel emplacement.
pub fn renommer(racine: &Path, nom: &str, nouveau: &str) -> Resultat<Emplacement> {
    let (base, chemin, espace) =
        fichier(racine, nom).ok_or_else(|| Erreur::message(format!("modèle introuvable : {nom}")))?;
    if fournis().iter().any(|(n, _)| cle(n) == cle(&base)) {
        return Err(Erreur::message("un modèle fourni ne se renomme pas"));
    }
    let nouveau = crate::fichiers::valider_nom(nouveau.trim())?;
    let nouveau = nouveau.strip_suffix(".md").unwrap_or(nouveau).trim();
    if nouveau.is_empty() {
        return Err(Erreur::message("le nom du modèle est vide"));
    }
    let relatif = format!("{DOSSIER}/{nouveau}.md");
    if nouveau == base {
        return Ok(Emplacement { espace, chemin: relatif });
    }
    let pris = cle(nouveau) != cle(&base)
        && (fournis().iter().any(|(n, _)| cle(n) == cle(nouveau)) || fichier(racine, nouveau).is_some());
    let cible = chemin.with_file_name(format!("{nouveau}.md"));
    // Sur un disque insensible à la casse, « audit » et « Audit » sont le même fichier.
    if pris || (cible.exists() && cle(nouveau) != cle(&base)) {
        return Err(Erreur::message("un modèle porte déjà ce nom"));
    }
    fs::rename(&chemin, &cible)?;
    let mut racines = vec![racine.to_path_buf()];
    racines.extend(autres_espaces(racine).into_iter().map(|(_, r)| r));
    for r in racines {
        // Des réglages illisibles ne sont pas écrasés.
        if crate::favoris::reglages(&r).is_err() {
            continue;
        }
        let mut reglages = lire_reglages(&r);
        let mut change = false;
        for valeur in reglages.modeles_par_dossier.values_mut().filter(|v| cle(v) == cle(&base)) {
            *valeur = nouveau.to_string();
            change = true;
        }
        if change {
            ecrire_reglages(&r, &reglages)?;
        }
    }
    Ok(Emplacement { espace, chemin: relatif })
}

/// Remplit un modèle pour une note ordinaire. Les variables propres aux réunions sont vides.
pub fn remplir(modele: &str, titre: &str, maintenant: NaiveDateTime) -> String {
    crate::reunions::appliquer_modele(
        modele,
        &[
            ("titre", titre.to_string()),
            ("date", maintenant.format("%Y-%m-%d").to_string()),
            ("heure", maintenant.format("%H:%M").to_string()),
            ("participants", "[]".to_string()),
            ("lien_teams", String::new()),
            ("precedente", String::new()),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quand() -> NaiveDateTime {
        NaiveDateTime::parse_from_str("2026-12-09T14:05", "%Y-%m-%dT%H:%M").unwrap()
    }

    fn noms(racine: &Path) -> Vec<(String, bool, bool)> {
        lister(racine).into_iter().map(|m| (m.nom, m.fourni, m.personnalise)).collect()
    }

    #[test]
    fn propose_les_modeles_fournis_puis_ceux_de_l_espace() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(lister(d.path()).iter().map(|m| m.nom.as_str()).collect::<Vec<_>>(), ["note simple", "réunion", "incident", "journal", "décision", "mise en production", "point individuel", "post-mortem", "procédure", "projet", "revue hebdomadaire"]);
        fs::create_dir_all(d.path().join(DOSSIER)).unwrap();
        fs::write(d.path().join(DOSSIER).join("reunion.md"), "à moi").unwrap();
        fs::write(d.path().join(DOSSIER).join("Audit.md"), "# Audit {{titre}}").unwrap();
        fs::write(d.path().join(DOSSIER).join("notes.txt"), "").unwrap();
        assert_eq!(
            noms(d.path()),
            [
                ("note simple".into(), true, false),
                ("réunion".into(), true, true),
                ("incident".into(), true, false),
                ("journal".into(), true, false),
                ("décision".into(), true, false),
                ("mise en production".into(), true, false),
                ("point individuel".into(), true, false),
                ("post-mortem".into(), true, false),
                ("procédure".into(), true, false),
                ("projet".into(), true, false),
                ("revue hebdomadaire".into(), true, false),
                ("Audit".into(), false, true)
            ]
        );
        assert_eq!(lire(d.path(), "Réunion").as_deref(), Some("à moi"));
        assert_eq!(lire(d.path(), "audit").as_deref(), Some("# Audit {{titre}}"));
        assert_eq!(lire(d.path(), "incident").as_deref(), Some(INCIDENT));
        assert_eq!(lire(d.path(), "absent"), None);
    }

    #[test]
    fn un_modele_d_un_espace_sert_dans_les_autres() {
        let (a, b, c) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        for (d, nom, texte) in [(&a, "audit", "audit de a"), (&b, "Audit", "audit de b"), (&b, "pentest", "pentest de b"), (&b, "réunion", "réunion de b")] {
            fs::create_dir_all(d.path().join(DOSSIER)).unwrap();
            fs::write(d.path().join(DOSSIER).join(format!("{nom}.md")), texte).unwrap();
        }
        definir_espaces(vec![("a".into(), a.path().into()), ("b".into(), b.path().into()), ("c".into(), c.path().into())]);
        // Depuis a : son audit l'emporte, le reste vient de b.
        assert_eq!(lire(a.path(), "audit").as_deref(), Some("audit de a"));
        assert_eq!(lire(a.path(), "pentest").as_deref(), Some("pentest de b"));
        assert_eq!(lire(a.path(), "réunion").as_deref(), Some("réunion de b"));
        let vus: Vec<(String, Option<String>)> = lister(a.path()).into_iter().filter(|m| m.personnalise).map(|m| (m.nom, m.espace)).collect();
        assert_eq!(vus, [("réunion".into(), Some("b".into())), ("audit".into(), None), ("pentest".into(), Some("b".into()))]);
        // Depuis c, qui n'en a aucun : le premier espace qui en a un.
        assert_eq!(lire(c.path(), "audit").as_deref(), Some("audit de a"));
        assert_eq!(preparer(c.path(), "Pentest").unwrap(), Emplacement { espace: Some("b".into()), chemin: format!("{DOSSIER}/pentest.md") });
        // Un modèle neuf est rangé dans l'espace où l'on se trouve.
        assert_eq!(preparer(c.path(), "veille").unwrap(), Emplacement { espace: None, chemin: format!("{DOSSIER}/veille.md") });
        assert!(associer(c.path(), "Tests", Some("pentest")).is_ok());
        definir_espaces(Vec::new());
    }

    #[test]
    fn renommer_un_modele_garde_les_dossiers_qui_s_en_servent() {
        let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        fs::create_dir_all(b.path().join(DOSSIER)).unwrap();
        fs::write(b.path().join(DOSSIER).join("audit.md"), "audit").unwrap();
        fs::write(b.path().join(DOSSIER).join("veille.md"), "veille").unwrap();
        fs::write(b.path().join(DOSSIER).join("réunion.md"), "réunion à moi").unwrap();
        definir_espaces(vec![("a".into(), a.path().into()), ("b".into(), b.path().into())]);
        associer(a.path(), "Audits", Some("Audit")).unwrap();
        associer(b.path(), "Revues", Some("audit")).unwrap();
        associer(b.path(), "Lectures", Some("veille")).unwrap();
        // Depuis a, le modèle rangé chez b change de nom ; les deux espaces suivent.
        let lieu = renommer(a.path(), "Audit", " Audit de base ").unwrap();
        assert_eq!(lieu, Emplacement { espace: Some("b".into()), chemin: format!("{DOSSIER}/Audit de base.md") });
        assert_eq!(lire(a.path(), "audit de base").as_deref(), Some("audit"));
        assert_eq!(lire(a.path(), "audit"), None);
        assert_eq!(pour_dossier(a.path(), "Audits").as_deref(), Some("Audit de base"));
        assert_eq!(pour_dossier(b.path(), "Revues").as_deref(), Some("Audit de base"));
        assert_eq!(pour_dossier(b.path(), "Lectures").as_deref(), Some("veille"));
        // Changer seulement la casse est permis.
        assert!(renommer(b.path(), "audit de base", "AUDIT DE BASE").is_ok());
        assert_eq!(lire(b.path(), "Audit de Base").as_deref(), Some("audit"));
        // Refus : nom pris, nom d'un modèle fourni, modèle fourni, nom dangereux, modèle absent.
        for (nom, nouveau) in [("veille", "audit de base"), ("veille", "Incident"), ("réunion", "point"), ("incident", "x"), ("veille", "../x"), ("veille", "a/b"), ("veille", "  "), ("absent", "x")] {
            assert!(renommer(a.path(), nom, nouveau).is_err(), "{nom} -> {nouveau}");
        }
        assert_eq!(lire(a.path(), "veille").as_deref(), Some("veille"));
        assert_eq!(lire(a.path(), "réunion").as_deref(), Some("réunion à moi"));
        definir_espaces(Vec::new());
    }

    #[test]
    fn remplit_les_variables_d_une_note_ordinaire() {
        let texte = remplir(INCIDENT, "Panne SQL", quand());
        assert!(texte.starts_with("---\ndate: 2026-12-09\ntype: incident\n"));
        assert!(texte.contains("# Panne SQL\n"));
        assert!(texte.contains("- 14:05 : \n"));
        // Le modèle de réunion sert aussi sans réunion : les lignes sans objet disparaissent.
        let reunion = remplir(crate::reunions::MODELE, "Point", quand());
        assert!(reunion.contains("participants: []\n"));
        assert!(!reunion.contains("Teams") && !reunion.contains("précédente") && !reunion.contains("{{"));
    }

    #[test]
    fn le_modele_d_un_dossier_vaut_pour_ses_sous_dossiers() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(pour_dossier(d.path(), "Incidents"), None);
        associer(d.path(), "Incidents", Some("incident")).unwrap();
        assert_eq!(pour_dossier(d.path(), "Incidents").as_deref(), Some("incident"));
        assert_eq!(pour_dossier(d.path(), "Incidents/2026/Prod").as_deref(), Some("incident"));
        assert_eq!(pour_dossier(d.path(), "Incidentsbis"), None);
        associer(d.path(), "", Some("note simple")).unwrap();
        assert_eq!(pour_dossier(d.path(), "Ailleurs").as_deref(), Some("note simple"));
        assert_eq!(pour_dossier(d.path(), "Incidents/x").as_deref(), Some("incident"));
        associer(d.path(), "Incidents", None).unwrap();
        assert_eq!(pour_dossier(d.path(), "Incidents").as_deref(), Some("note simple"));
        assert!(associer(d.path(), "X", Some("absent")).is_err());
    }

    #[test]
    fn les_associations_suivent_un_dossier_renomme_et_gardent_les_autres_reglages() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join(".carnet")).unwrap();
        fs::write(d.path().join(REGLAGES), r#"{"autre": 3}"#).unwrap();
        associer(d.path(), "Incidents", Some("incident")).unwrap();
        associer(d.path(), "Incidents/Prod", Some("réunion")).unwrap();
        suivre(d.path(), "Incidents", "Archives/Pannes").unwrap();
        let attendu: BTreeMap<String, String> = [("Archives/Pannes", "incident"), ("Archives/Pannes/Prod", "réunion")]
            .into_iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect();
        assert_eq!(associations(d.path()), attendu);
        let brut: serde_json::Value = serde_json::from_str(&fs::read_to_string(d.path().join(REGLAGES)).unwrap()).unwrap();
        assert_eq!(brut["autre"], 3);
    }

    #[test]
    fn prepare_un_modele_pour_le_modifier() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(preparer(d.path(), "incident").unwrap().chemin, ".carnet/modeles/incident.md");
        assert_eq!(fs::read_to_string(d.path().join(".carnet/modeles/incident.md")).unwrap(), INCIDENT);
        fs::write(d.path().join(".carnet/modeles/incident.md"), "modifié").unwrap();
        assert_eq!(preparer(d.path(), "Incident").unwrap().chemin, ".carnet/modeles/incident.md");
        assert_eq!(lire(d.path(), "incident").as_deref(), Some("modifié"));
        assert_eq!(preparer(d.path(), "Audit").unwrap().chemin, ".carnet/modeles/Audit.md");
        assert_eq!(lire(d.path(), "audit").as_deref(), Some(NOTE_SIMPLE));
        assert!(preparer(d.path(), "a/b").is_err());
    }

    #[test]
    fn les_modeles_anglais_gardent_les_variables_et_n_ont_plus_de_francais() {
        let francais = fournis_en(crate::langue::Langue::Fr);
        let anglais = fournis_en(crate::langue::Langue::En);
        for ((_, fr), (nom, en)) in francais.iter().zip(anglais.iter()) {
            let variables = |texte: &str| texte.matches("{{").count();
            assert_eq!(variables(fr), variables(en), "{nom}");
            assert!(!en.chars().any(|c| "éèêàùçôî".contains(c)), "{nom}");
            assert_eq!(fr.lines().count(), en.lines().count(), "{nom}");
        }
    }
}
