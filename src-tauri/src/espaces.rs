//! Gestion des espaces : ajout, retrait, préparation du dossier.

use std::fs;
use std::path::{Path, PathBuf};

use crate::config::{Config, Espace};
use crate::erreur::{Erreur, Resultat};

/// Espaces proposés au premier lancement, dans la langue de l'interface.
pub fn par_defaut(langue: crate::langue::Langue) -> [&'static str; 3] {
    match langue {
        crate::langue::Langue::Fr => ["pro", "perso", "autres"],
        crate::langue::Langue::En => ["work", "personal", "other"],
    }
}

/// Vrai pour l'espace du travail des espaces par défaut, « pro » ou « work » : sans réglage, les
/// notes de réunion y vont. Les deux noms valent dans les deux langues, la langue pouvant changer.
pub fn est_espace_de_travail(nom: &str) -> bool {
    nom.eq_ignore_ascii_case("pro") || nom.eq_ignore_ascii_case("work")
}

const GITIGNORE: &str = "\
# Fichiers système macOS
.DS_Store
.AppleDouble
.LSOverride
._*
.Spotlight-V100
.Trashes
.fseventsd
";

/// Remplace un `~` initial par le dossier personnel.
pub fn developper(chemin: &str, domicile: &Path) -> PathBuf {
    let chemin = chemin.trim();
    if chemin == "~" {
        domicile.to_path_buf()
    } else if let Some(reste) = chemin.strip_prefix("~/").or_else(|| chemin.strip_prefix("~\\")) {
        domicile.join(reste)
    } else {
        PathBuf::from(chemin)
    }
}

fn identifiant(nom: &str, config: &Config) -> String {
    let mut base: String = nom
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    base = base.trim_matches('-').to_string();
    if base.is_empty() {
        base = "espace".into();
    }
    let mut id = base.clone();
    let mut n = 2;
    while config.espaces.iter().any(|e| e.id == id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

/// Crée le dossier de l'espace s'il manque, avec `.carnet/` et un `.gitignore`.
pub fn preparer_dossier(chemin: &Path) -> Resultat<()> {
    fs::create_dir_all(chemin)?;
    crate::fichiers::creer_dossiers(chemin, ".carnet")?;
    // Un lien symbolique déjà présent est laissé tel quel, même si sa cible manque.
    if chemin.join(".gitignore").symlink_metadata().is_err() {
        crate::fichiers::ecrire(chemin, ".gitignore", GITIGNORE)?;
    }
    Ok(())
}

/// Vérifie qu'un espace de ce nom peut être ajouté dans ce dossier, sans rien créer.
pub fn verifier(config: &Config, nom: &str, chemin: &Path) -> Resultat<()> {
    let nom = nom.trim();
    if nom.is_empty() {
        return Err(Erreur::message("le nom de l'espace est vide"));
    }
    if !chemin.is_absolute() {
        return Err(Erreur::message("le chemin de l'espace doit être absolu"));
    }
    if chemin.is_file() {
        return Err(Erreur::message("ce chemin désigne un fichier, pas un dossier"));
    }
    if config.espaces.iter().any(|e| e.chemin == *chemin) {
        return Err(Erreur::message("ce dossier est déjà un espace"));
    }
    if config.espaces.iter().any(|e| e.nom.eq_ignore_ascii_case(nom)) {
        return Err(Erreur::message("un espace porte déjà ce nom"));
    }
    Ok(())
}

pub fn ajouter(config: &mut Config, nom: &str, chemin: &str, domicile: &Path) -> Resultat<Espace> {
    let nom = nom.trim();
    let chemin = developper(chemin, domicile);
    verifier(config, nom, &chemin)?;
    preparer_dossier(&chemin)?;
    let espace = Espace { id: identifiant(nom, config), nom: nom.to_string(), chemin, distant: None, icone: None };
    config.espaces.push(espace.clone());
    if config.espace_actif.is_none() {
        config.espace_actif = Some(espace.id.clone());
    }
    Ok(espace)
}

/// Retire l'espace de la liste. Les fichiers restent sur le disque.
pub fn retirer(config: &mut Config, id: &str) -> Resultat<()> {
    config.espace(id)?;
    config.espaces.retain(|e| e.id != id);
    if config.espace_actif.as_deref() == Some(id) {
        config.espace_actif = config.espaces.first().map(|e| e.id.clone());
    }
    Ok(())
}

/// Change le nom affiché d'un espace. L'identifiant, le dossier et le dépôt ne bougent pas.
/// Renvoie l'ancien nom.
pub fn renommer(config: &mut Config, id: &str, nom: &str) -> Resultat<String> {
    let nom = nom.trim();
    let ancien = config.espace(id)?.nom.clone();
    if nom.is_empty() {
        return Err(Erreur::message("le nom de l'espace est vide"));
    }
    if nom.contains(':') || nom.contains('/') {
        return Err(Erreur::message("le nom d'un espace ne peut contenir ni « : » ni « / »"));
    }
    let cle = crate::liens::cle(nom);
    // Un lien `[[nom:Titre]]` cherche d'abord un identifiant : le nom ne doit pas en imiter un autre.
    if config.espaces.iter().any(|e| e.id != id && (crate::liens::cle(&e.nom) == cle || crate::liens::cle(&e.id) == cle)) {
        return Err(Erreur::message("un autre espace porte déjà ce nom"));
    }
    // Les notes de réunion allaient d'office dans l'espace nommé « pro » ou « work » : elles y restent.
    if config.espace_reunions.is_none() && est_espace_de_travail(&ancien) && !est_espace_de_travail(nom) {
        config.espace_reunions = Some(id.to_string());
    }
    config.espaces.iter_mut().find(|e| e.id == id).expect("espace vérifié").nom = nom.to_string();
    Ok(ancien)
}

/// Un nom d'icône est un mot simple : l'interface décide du dessin, et ignore un nom inconnu.
pub fn icone_valide(nom: &str) -> bool {
    (1..=24).contains(&nom.len()) && nom.chars().all(|c| c.is_ascii_lowercase() || c == '-')
}

/// Donne une icône à l'espace, ou la retire pour revenir à l'initiale.
pub fn definir_icone(config: &mut Config, id: &str, icone: Option<&str>) -> Resultat<()> {
    config.espace(id)?;
    let icone = icone.map(str::trim).filter(|i| !i.is_empty());
    if icone.is_some_and(|i| !icone_valide(i)) {
        return Err(Erreur::message("cette icône n'existe pas"));
    }
    config.espaces.iter_mut().find(|e| e.id == id).expect("espace vérifié").icone = icone.map(str::to_string);
    Ok(())
}

// --- Espaces d'un dépôt partagé ---
//
// Un dépôt peut contenir plusieurs espaces, un par dossier. Leur liste est dans le dépôt
// (`.carnet/espaces.json` à sa racine) : un autre Mac qui clone le dépôt retrouve les mêmes
// espaces, avec leurs noms, sans les recréer à la main.

const DECLARATION: &str = ".carnet/espaces.json";

/// Espace d'un dépôt, tel que le dépôt le déclare.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct Declare {
    pub id: String,
    pub nom: String,
    /// Dossier de l'espace dans le dépôt.
    pub dossier: String,
    /// Icône de l'espace, pour qu'elle suive sur les autres ordinateurs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icone: Option<String>,
}

/// Espaces déclarés par le dépôt. `None` : pas de déclaration, ou illisible.
pub fn declares(racine: &Path) -> Option<Vec<Declare>> {
    let texte = fs::read_to_string(racine.join(DECLARATION)).ok()?;
    let declares: Vec<Declare> = serde_json::from_str(&texte).ok()?;
    // Un dossier déclaré ne sort jamais du dépôt.
    let sain = |d: &Declare| {
        let dossier = Path::new(&d.dossier);
        !d.dossier.is_empty()
            && !d.nom.trim().is_empty()
            && dossier.components().all(|c| matches!(c, std::path::Component::Normal(_)))
    };
    Some(declares.into_iter().filter(sain).collect())
}

/// Espaces locaux rangés dans un dossier de ce dépôt.
fn locaux(config: &Config, racine: &Path) -> Vec<Declare> {
    let mut trouves: Vec<Declare> = config
        .espaces
        .iter()
        .filter_map(|e| {
            let depot = crate::git::depot_de(&e.chemin);
            (depot.racine == *racine && !depot.prefixe.is_empty())
                .then(|| Declare { id: e.id.clone(), nom: e.nom.clone(), dossier: depot.prefixe, icone: e.icone.clone() })
        })
        .collect();
    trouves.sort_by(|a, b| a.dossier.cmp(&b.dossier));
    trouves
}

/// Racine du dépôt partagé qui contient cet espace, s'il est dans un dossier d'un tel dépôt.
pub fn depot_partage(chemin: &Path) -> Option<PathBuf> {
    let depot = crate::git::depot_de(chemin);
    (!depot.prefixe.is_empty()).then_some(depot.racine)
}

/// Dépôt partagé où ranger un nouvel espace pour qu'il soit synchronisé avec les autres et
/// retrouvé par les autres Mac : celui de l'espace affiché, sinon le premier trouvé.
pub fn depot_des_espaces(config: &Config) -> Option<PathBuf> {
    let actif = config.espace_actif.as_deref();
    let mut espaces: Vec<&Espace> = config.espaces.iter().collect();
    espaces.sort_by_key(|e| Some(e.id.as_str()) != actif);
    espaces.into_iter().find_map(|e| depot_partage(&e.chemin))
}

/// Écrit dans le dépôt la liste de ses espaces telle qu'elle est sur ce Mac. À appeler après
/// un ajout, un retrait ou un renommage voulu par l'utilisateur.
pub fn declarer(config: &Config, racine: &Path) -> Resultat<()> {
    let liste = locaux(config, racine);
    if declares(racine).as_ref() == Some(&liste) {
        return Ok(());
    }
    crate::fichiers::creer_dossiers(racine, ".carnet")?;
    crate::fichiers::ecrire(racine, DECLARATION, &(serde_json::to_string_pretty(&liste)? + "\n"))
}

/// Un dépôt partagé qui n'a pas encore de déclaration reçoit celle de ce Mac.
pub fn declarer_les_absentes(config: &Config) {
    let racines: std::collections::BTreeSet<PathBuf> = config.espaces.iter().filter_map(|e| depot_partage(&e.chemin)).collect();
    for racine in racines {
        if !racine.join(DECLARATION).exists() {
            if let Err(e) = declarer(config, &racine) {
                eprintln!("espaces du dépôt {} non déclarés : {e}", racine.display());
            }
        }
    }
}

fn meme_dossier(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Met la liste des espaces de ce Mac en accord avec ce que déclarent les dépôts : ajoute les
/// espaces déclarés, reprend leurs noms, retire ceux qui ne le sont plus et l'espace posé sur
/// la racine d'un dépôt qui en contient d'autres. Aucun fichier n'est touché. Vrai si la liste change.
pub fn rapprocher(config: &mut Config) -> bool {
    let avant = config.clone();
    let racines: std::collections::BTreeSet<PathBuf> =
        config.espaces.iter().map(|e| crate::git::depot_de(&e.chemin).racine).collect();
    for racine in racines {
        let Some(declares) = declares(&racine).filter(|d| !d.is_empty()) else { continue };
        // Seuls les dossiers présents comptent : la déclaration peut précéder le reste du dépôt.
        // Un lien symbolique du dépôt ne fait pas sortir un espace du dépôt.
        let dedans = |d: &Declare| {
            let dossier = racine.join(&d.dossier);
            dossier.is_dir() && matches!((dossier.canonicalize(), racine.canonicalize()), (Ok(d), Ok(r)) if d.starts_with(&r))
        };
        let declares: Vec<Declare> = declares.into_iter().filter(dedans).collect();
        if declares.is_empty() {
            continue;
        }
        let voulu = |chemin: &Path| declares.iter().any(|d| meme_dossier(&racine.join(&d.dossier), chemin));
        let a_retirer: Vec<String> = config
            .espaces
            .iter()
            .filter(|e| crate::git::depot_de(&e.chemin).racine == racine && !voulu(&e.chemin))
            .map(|e| e.id.clone())
            .collect();
        for id in a_retirer {
            let _ = retirer(config, &id);
        }
        for declare in &declares {
            let chemin = racine.join(&declare.dossier);
            let nom = declare.nom.trim();
            let pris = |config: &Config, sauf: Option<&str>| {
                config.espaces.iter().any(|e| Some(e.id.as_str()) != sauf && e.nom.eq_ignore_ascii_case(nom))
            };
            if let Some(i) = config.espaces.iter().position(|e| meme_dossier(&e.chemin, &chemin)) {
                let id = config.espaces[i].id.clone();
                if config.espaces[i].nom != nom && !pris(config, Some(&id)) {
                    config.espaces[i].nom = nom.to_string();
                }
                config.espaces[i].icone = declare.icone.clone().filter(|i| icone_valide(i));
                continue;
            }
            if pris(config, None) {
                continue;
            }
            let libre = !declare.id.is_empty() && !config.espaces.iter().any(|e| e.id == declare.id);
            let id = if libre { declare.id.clone() } else { identifiant(nom, config) };
            config.espaces.push(Espace { id, nom: nom.to_string(), chemin, distant: None, icone: declare.icone.clone().filter(|i| icone_valide(i)) });
        }
    }
    // L'espace affiché le reste s'il existe encore, même remplacé par son homonyme déclaré.
    if avant.espace_actif.as_ref().is_some_and(|actif| config.espaces.iter().any(|e| e.id == *actif)) {
        config.espace_actif = avant.espace_actif.clone();
    }
    if config.espace_actif.as_ref().is_none_or(|actif| !config.espaces.iter().any(|e| e.id == *actif)) {
        config.espace_actif = config.espaces.first().map(|e| e.id.clone());
    }
    *config != avant
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dépôt Carnet avec des dossiers d'espaces, et la configuration d'un Mac qui les connaît tous.
    fn depot_partage_essai(dossiers: &[(&str, &str)]) -> (tempfile::TempDir, PathBuf, Config) {
        let d = tempfile::tempdir().unwrap();
        let racine = d.path().canonicalize().unwrap();
        assert!(std::process::Command::new("git").current_dir(&racine).args(["init", "-q"]).status().unwrap().success());
        fs::create_dir_all(racine.join(".carnet")).unwrap();
        let mut config = Config::default();
        for (dossier, nom) in dossiers {
            fs::create_dir_all(racine.join(dossier)).unwrap();
            config.espaces.push(Espace { id: dossier.to_string(), nom: nom.to_string(), chemin: racine.join(dossier), distant: None, icone: None });
        }
        config.espace_actif = config.espaces.first().map(|e| e.id.clone());
        (d, racine, config)
    }

    #[test]
    fn un_autre_mac_retrouve_les_espaces_du_depot_avec_leurs_noms() {
        let (_d, racine, mac_a) = depot_partage_essai(&[("pro", "Adoria"), ("perso", "Personnel"), ("query-store", "Query Store")]);
        declarer_les_absentes(&mac_a);
        assert_eq!(declares(&racine).unwrap().len(), 3);

        // Sur l'autre Mac, le dépôt a été relié à un seul espace, posé sur sa racine.
        let mut mac_b = Config::default();
        mac_b.espaces.push(Espace { id: "pro".into(), nom: "pro".into(), chemin: racine.clone(), distant: Some("git@exemple:d.git".into()), icone: None });
        mac_b.espace_actif = Some("pro".into());
        mac_b.espace_reunions = Some("pro".into());
        assert!(rapprocher(&mut mac_b));
        let vus: Vec<(&str, &str, PathBuf)> = mac_b.espaces.iter().map(|e| (e.id.as_str(), e.nom.as_str(), e.chemin.clone())).collect();
        assert_eq!(
            vus,
            [
                ("perso", "Personnel", racine.join("perso")),
                ("pro", "Adoria", racine.join("pro")),
                ("query-store", "Query Store", racine.join("query-store")),
            ]
        );
        assert_eq!(mac_b.espace_actif.as_deref(), Some("pro"));
        // Une fois d'accord, plus rien ne change, et la déclaration n'est pas réécrite.
        assert!(!rapprocher(&mut mac_b));
        let avant = fs::read_to_string(racine.join(DECLARATION)).unwrap();
        declarer(&mac_b, &racine).unwrap();
        assert_eq!(fs::read_to_string(racine.join(DECLARATION)).unwrap(), avant);
    }

    #[test]
    fn ajouts_renommages_et_retraits_suivent_la_declaration() {
        let (_d, racine, mut mac_a) = depot_partage_essai(&[("pro", "Adoria"), ("perso", "Personnel")]);
        declarer(&mac_a, &racine).unwrap();
        let mut mac_b = mac_a.clone();
        // Espace sans rapport avec ce dépôt : jamais touché.
        let ailleurs = tempfile::tempdir().unwrap();
        mac_b.espaces.push(Espace { id: "labo".into(), nom: "Labo".into(), chemin: ailleurs.path().to_path_buf(), distant: None, icone: None });

        // Le premier Mac renomme un espace, en ajoute un et en retire un.
        renommer(&mut mac_a, "pro", "Travail").unwrap();
        fs::create_dir_all(racine.join("veille")).unwrap();
        mac_a.espaces.push(Espace { id: "veille".into(), nom: "Veille".into(), chemin: racine.join("veille"), distant: None, icone: None });
        retirer(&mut mac_a, "perso").unwrap();
        declarer(&mac_a, &racine).unwrap();

        assert!(rapprocher(&mut mac_b));
        let vus: Vec<(&str, &str)> = mac_b.espaces.iter().map(|e| (e.id.as_str(), e.nom.as_str())).collect();
        assert_eq!(vus, [("pro", "Travail"), ("labo", "Labo"), ("veille", "Veille")]);
        // Le dossier de l'espace retiré est toujours là.
        assert!(racine.join("perso").is_dir());
    }

    #[test]
    fn un_nouvel_espace_est_propose_dans_le_depot_partage() {
        let (_d, racine, mut c) = depot_partage_essai(&[("pro", "Adoria"), ("perso", "Personnel")]);
        assert_eq!(depot_des_espaces(&c), Some(racine.clone()));
        // Un espace seul dans son dépôt, ou sans dépôt : rien à proposer.
        let seul = tempfile::tempdir().unwrap();
        c.espaces.insert(0, Espace { id: "labo".into(), nom: "Labo".into(), chemin: seul.path().canonicalize().unwrap(), distant: None, icone: None });
        c.espace_actif = Some("labo".into());
        assert_eq!(depot_des_espaces(&c), Some(racine.clone()));
        c.espaces.truncate(1);
        assert_eq!(depot_des_espaces(&c), None);
        assert_eq!(depot_des_espaces(&Config::default()), None);
        // Un espace ajouté dans ce dépôt y est déclaré, un espace ajouté ailleurs ne l'est pas.
        let (_d, racine, mut c) = depot_partage_essai(&[("pro", "Adoria")]);
        let domicile = racine.clone();
        let altima = ajouter(&mut c, "Altima", &racine.join("altima").to_string_lossy(), &domicile).unwrap();
        assert_eq!(depot_partage(&altima.chemin), Some(racine.clone()));
        declarer(&c, &racine).unwrap();
        let ailleurs = tempfile::tempdir().unwrap();
        let dehors = ajouter(&mut c, "Dehors", &ailleurs.path().join("dehors").to_string_lossy(), &domicile).unwrap();
        assert_eq!(depot_partage(&dehors.chemin), None);
        declarer(&c, &racine).unwrap();
        let noms: Vec<String> = declares(&racine).unwrap().into_iter().map(|d| d.nom).collect();
        assert_eq!(noms, ["Altima", "Adoria"]);
    }

    #[test]
    fn retrait_et_renommage_arrivent_ensemble() {
        let (_d, racine, mut c) = depot_partage_essai(&[("pro", "Adoria"), ("perso", "Personnel"), ("query-store", "Query Store")]);
        fs::write(racine.join(DECLARATION), r#"[{"id":"pro","nom":"Adoria","dossier":"pro"},{"id":"query-store","nom":"QueryStore","dossier":"query-store"}]"#).unwrap();
        assert!(rapprocher(&mut c));
        let vus: Vec<(&str, &str)> = c.espaces.iter().map(|e| (e.id.as_str(), e.nom.as_str())).collect();
        assert_eq!(vus, [("pro", "Adoria"), ("query-store", "QueryStore")]);
    }

    #[test]
    fn une_declaration_douteuse_ne_fait_rien_de_dangereux() {
        let (_d, racine, mut config) = depot_partage_essai(&[("pro", "Adoria")]);
        let avant = config.clone();
        // Illisible, vide, ou qui ne désigne aucun dossier présent : la liste locale reste.
        #[cfg(unix)]
        std::os::unix::fs::symlink(std::env::temp_dir(), racine.join("dehors")).unwrap();
        fs::write(racine.join("fichier"), "").unwrap();
        for texte in [
            "pas du json",
            "",
            "null",
            "[]",
            r#"{"id":"x","nom":"X","dossier":"pro"}"#,
            r#"[{"id":1,"nom":"X","dossier":"pro"}]"#,
            r#"[{"nom":"X"}]"#,
            r#"[{"id":"x","nom":"X","dossier":"absent"}]"#,
            r#"[{"id":"x","nom":"X","dossier":"fichier"}]"#,
            r#"[{"id":"x","nom":"X","dossier":"dehors"}]"#,
            r#"[{"id":"x","nom":"X","dossier":"."}]"#,
            r#"[{"id":"x","nom":"   ","dossier":"pro"}]"#,
            r#"[{"id":"x","nom":"X","dossier":"pro/../.."}]"#,
        ] {
            fs::write(racine.join(DECLARATION), texte).unwrap();
            assert!(!rapprocher(&mut config), "{texte}");
            assert_eq!(config, avant);
        }
        // Un dossier hors du dépôt, absolu ou vide n'est jamais suivi.
        fs::write(
            racine.join(DECLARATION),
            r#"[{"id":"a","nom":"A","dossier":"../ailleurs"},{"id":"b","nom":"B","dossier":"/tmp"},{"id":"c","nom":"C","dossier":""},{"id":"pro","nom":"Adoria","dossier":"pro"}]"#,
        )
        .unwrap();
        assert_eq!(declares(&racine).unwrap().len(), 1);
        assert!(!rapprocher(&mut config));

        // Un nom déjà porté par un autre espace n'est pas repris, et un identifiant pris est remplacé.
        let ailleurs = tempfile::tempdir().unwrap();
        config.espaces.push(Espace { id: "veille".into(), nom: "Labo".into(), chemin: ailleurs.path().to_path_buf(), distant: None, icone: None });
        fs::create_dir_all(racine.join("veille")).unwrap();
        fs::create_dir_all(racine.join("labo")).unwrap();
        fs::write(
            racine.join(DECLARATION),
            r#"[{"id":"pro","nom":"Adoria","dossier":"pro"},{"id":"veille","nom":"Veille","dossier":"veille"},{"id":"labo","nom":"labo","dossier":"labo"}]"#,
        )
        .unwrap();
        assert!(rapprocher(&mut config));
        let vus: Vec<(&str, &str)> = config.espaces.iter().map(|e| (e.id.as_str(), e.nom.as_str())).collect();
        assert_eq!(vus, [("pro", "Adoria"), ("veille", "Labo"), ("veille-2", "Veille")]);
    }

    #[test]
    fn renomme_un_espace_sans_toucher_au_reste() {
        let d = tempfile::tempdir().unwrap();
        let mut config = Config::default();
        ajouter(&mut config, "pro", &d.path().join("pro").to_string_lossy(), d.path()).unwrap();
        ajouter(&mut config, "perso", &d.path().join("perso").to_string_lossy(), d.path()).unwrap();
        let chemin = config.espaces[0].chemin.clone();

        assert_eq!(renommer(&mut config, "pro", "  Travail ").unwrap(), "pro");
        assert_eq!(config.espaces[0].nom, "Travail");
        assert_eq!(config.espaces[0].id, "pro");
        assert_eq!(config.espaces[0].chemin, chemin);
        // L'espace « pro » recevait les notes de réunion : c'est maintenant dit en toutes lettres.
        assert_eq!(config.espace_reunions.as_deref(), Some("pro"));

        // Changer seulement la casse de son propre nom est permis.
        renommer(&mut config, "pro", "travail").unwrap();
        for refuse in ["", "  ", "Perso", "perso", "a:b", "a/b"] {
            assert!(renommer(&mut config, "pro", refuse).is_err(), "{refuse}");
        }
        assert!(renommer(&mut config, "absent", "x").is_err());
        // Le nom d'un espace ne peut pas imiter l'identifiant d'un autre.
        assert!(renommer(&mut config, "perso", "pro").is_err());
        assert_eq!(config.espaces[0].nom, "travail");
    }

    #[test]
    fn developpe_le_tilde() {
        let d = Path::new("/Users/x");
        assert_eq!(developper("~/Carnet/pro", d), PathBuf::from("/Users/x/Carnet/pro"));
        assert_eq!(developper("~", d), PathBuf::from("/Users/x"));
        assert_eq!(developper("/a/b", d), PathBuf::from("/a/b"));
    }

    #[test]
    fn ajoute_et_prepare_le_dossier() {
        let d = tempfile::tempdir().unwrap();
        let mut config = Config::default();
        let chemin = d.path().join("pro");
        let e = ajouter(&mut config, " Pro ", chemin.to_str().unwrap(), d.path()).unwrap();
        assert_eq!(e.id, "pro");
        assert_eq!(e.nom, "Pro");
        assert!(chemin.join(".carnet").is_dir());
        assert!(fs::read_to_string(chemin.join(".gitignore")).unwrap().contains(".DS_Store"));
        assert_eq!(config.espace_actif.as_deref(), Some("pro"));
    }

    #[test]
    fn ne_remplace_pas_un_gitignore_existant() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join(".gitignore"), "perso\n").unwrap();
        preparer_dossier(d.path()).unwrap();
        assert_eq!(fs::read_to_string(d.path().join(".gitignore")).unwrap(), "perso\n");
    }

    #[test]
    fn refuse_doublons_et_chemins_relatifs() {
        let d = tempfile::tempdir().unwrap();
        let mut config = Config::default();
        let a = d.path().join("a");
        ajouter(&mut config, "a", a.to_str().unwrap(), d.path()).unwrap();
        assert!(ajouter(&mut config, "b", a.to_str().unwrap(), d.path()).is_err());
        assert!(ajouter(&mut config, "A", d.path().join("c").to_str().unwrap(), d.path()).is_err());
        assert!(ajouter(&mut config, "c", "relatif/c", d.path()).is_err());
        assert!(ajouter(&mut config, "  ", "/tmp/x", d.path()).is_err());
    }

    #[test]
    fn retirer_change_l_espace_actif() {
        let d = tempfile::tempdir().unwrap();
        let mut config = Config::default();
        ajouter(&mut config, "a", d.path().join("a").to_str().unwrap(), d.path()).unwrap();
        ajouter(&mut config, "b", d.path().join("b").to_str().unwrap(), d.path()).unwrap();
        retirer(&mut config, "a").unwrap();
        assert_eq!(config.espace_actif.as_deref(), Some("b"));
        assert!(d.path().join("a").is_dir());
        assert!(retirer(&mut config, "a").is_err());
    }

    #[test]
    fn l_icone_se_pose_se_retire_et_suit_la_declaration() {
        let (_d, racine, mut mac_a) = depot_partage_essai(&[("pro", "Pro"), ("perso", "Perso")]);
        let mut mac_b = mac_a.clone();
        definir_icone(&mut mac_a, "pro", Some("mallette")).unwrap();
        assert!(definir_icone(&mut mac_a, "pro", Some("<svg>")).is_err());
        assert!(definir_icone(&mut mac_a, "absent", Some("maison")).is_err());
        assert_eq!(mac_a.espace("pro").unwrap().icone.as_deref(), Some("mallette"));
        declarer(&mac_a, &racine).unwrap();
        // L'autre ordinateur la reprend, puis la perd quand elle est retirée.
        assert!(rapprocher(&mut mac_b));
        assert_eq!(mac_b.espace("pro").unwrap().icone.as_deref(), Some("mallette"));
        assert_eq!(mac_b.espace("perso").unwrap().icone, None);
        definir_icone(&mut mac_a, "pro", None).unwrap();
        declarer(&mac_a, &racine).unwrap();
        assert!(rapprocher(&mut mac_b));
        assert_eq!(mac_b.espace("pro").unwrap().icone, None);
    }

    #[test]
    fn les_espaces_par_defaut_suivent_la_langue() {
        use crate::langue::Langue;
        assert_eq!(par_defaut(Langue::Fr), ["pro", "perso", "autres"]);
        assert_eq!(par_defaut(Langue::En), ["work", "personal", "other"]);
        // Dans chaque langue, le premier espace est celui des notes de réunion.
        assert!(est_espace_de_travail(par_defaut(Langue::Fr)[0]) && est_espace_de_travail(par_defaut(Langue::En)[0]));
        assert!(est_espace_de_travail("Work") && !est_espace_de_travail("perso") && !est_espace_de_travail("personal"));
    }

    #[test]
    fn renommer_l_espace_work_y_garde_les_notes_de_reunion() {
        let d = tempfile::tempdir().unwrap();
        let mut config = Config::default();
        ajouter(&mut config, "work", &d.path().join("work").to_string_lossy(), d.path()).unwrap();
        renommer(&mut config, "work", "Job").unwrap();
        assert_eq!(config.espace_reunions.as_deref(), Some("work"));
    }
}
