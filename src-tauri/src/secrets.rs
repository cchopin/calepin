//! Détection de secrets dans les notes avant un commit.
//! Un secret signalé peut être ignoré explicitement : son empreinte (jamais sa valeur)
//! est alors consignée dans `.carnet/secrets-ignores.json`, versionné avec l'espace.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::erreur::Resultat;

pub const FICHIER_IGNORES: &str = ".carnet/secrets-ignores.json";

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Trouvaille {
    pub chemin: String,
    pub ligne: usize,
    pub regle: String,
    /// Début du secret suivi de sa longueur : assez pour le reconnaître, pas pour le réutiliser.
    pub extrait: String,
    pub empreinte: String,
}

struct Regle {
    nom: &'static str,
    motif: Regex,
}

fn regle(nom: &'static str, motif: &str) -> Regle {
    Regle {
        nom,
        motif: Regex::new(motif).expect("motif de secret invalide"),
    }
}

/// Règles précises, de la plus spécifique à la plus générale. La première qui correspond
/// sur une ligne l'emporte. Le groupe 1, s'il existe, isole la valeur du secret.
static REGLES: LazyLock<Vec<Regle>> = LazyLock::new(|| {
    vec![
        regle(
            "Clé privée",
            r"-----BEGIN (?:[A-Z0-9]+ )*PRIVATE KEY(?: BLOCK)?-----",
        ),
        regle(
            "Token GitHub",
            r"\b(gh[pousr]_[A-Za-z0-9]{36,}|github_pat_[A-Za-z0-9_]{40,})",
        ),
        regle("Clé d'accès AWS", r"\b((?:AKIA|ASIA)[0-9A-Z]{16})\b"),
        regle(
            "Clé secrète AWS",
            r#"(?i)aws_?secret_?access_?key["']?\s*[:=]\s*["']?([A-Za-z0-9/+=]{40})"#,
        ),
        regle(
            "Clé de compte de stockage Azure",
            r"(?i)AccountKey\s*=\s*([A-Za-z0-9+/]{40,}={0,2})",
        ),
        regle(
            "Signature d'accès partagé Azure",
            r"(?i)[?&;]sig=([A-Za-z0-9%+/=]{30,})",
        ),
        regle("Jeton Slack", r"\b(xox[baprs]-[A-Za-z0-9-]{10,})"),
        regle("Clé d'API", r"\b(sk-(?:ant-)?[A-Za-z0-9_-]{32,})"),
    ]
});

static CHAINE_CONNEXION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(?:server|data source|addr|address|initial catalog|database|user id|uid)\s*=",
    )
    .unwrap()
});
static MOT_DE_PASSE_CONNEXION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)\b(?:password|pwd)\s*=\s*["'{]?([^;\s"'}]+)"#).unwrap());
static MOT_DE_PASSE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)\b(?:mot de passe|password|passwd|passphrase|mdp|pwd|secret|api[_-]?key|token)\b["']?\s*[:=]\s*["'`]?(\S+)"#,
    )
    .unwrap()
});

/// Vrai si la valeur ressemble à un vrai mot de passe plutôt qu'à du texte ou à un exemple.
fn valeur_plausible(valeur: &str) -> bool {
    let n = valeur.chars().count();
    if n < 8 {
        return false;
    }
    if valeur.starts_with(['<', '{', '$', '%', '[', '('])
        || valeur.contains("...")
        || valeur.contains('…')
    {
        return false;
    }
    let premier = valeur.chars().next().unwrap();
    if valeur.chars().all(|c| c == premier) {
        return false;
    }
    let lettres = valeur.chars().any(char::is_alphabetic);
    let chiffres = valeur.chars().any(|c| c.is_ascii_digit());
    let symboles = valeur.chars().any(|c| !c.is_alphanumeric());
    lettres && (chiffres || symboles)
}

fn nettoyer(valeur: &str) -> &str {
    valeur.trim_end_matches(['"', '\'', '`', ',', ';', ')', '.', '}'])
}

/// Secret éventuel d'une ligne : nom de la règle et valeur.
fn examiner(ligne: &str) -> Option<(&'static str, &str)> {
    for r in REGLES.iter() {
        if let Some(c) = r.motif.captures(ligne) {
            let valeur = c.get(1).or_else(|| c.get(0)).unwrap().as_str();
            return Some((r.nom, valeur));
        }
    }
    if CHAINE_CONNEXION.is_match(ligne) {
        if let Some(c) = MOT_DE_PASSE_CONNEXION.captures(ligne) {
            let valeur = nettoyer(c.get(1).unwrap().as_str());
            if !valeur.is_empty()
                && !valeur.starts_with(['<', '$', '%', '*'])
                && !valeur.contains("...")
            {
                return Some(("Chaîne de connexion avec mot de passe", valeur));
            }
        }
    }
    if let Some(c) = MOT_DE_PASSE.captures(ligne) {
        let valeur = nettoyer(c.get(1).unwrap().as_str());
        if valeur_plausible(valeur) {
            return Some(("Mot de passe", valeur));
        }
    }
    None
}

pub fn empreinte(regle: &str, valeur: &str) -> String {
    let condense = Sha256::digest(format!("{regle}\0{valeur}").as_bytes());
    condense
        .iter()
        .take(16)
        .map(|o| format!("{o:02x}"))
        .collect()
}

fn masquer(valeur: &str) -> String {
    let n = valeur.chars().count();
    let debut: String = valeur.chars().take(4.min(n / 2)).collect();
    format!("{debut}… ({n} caractères)")
}

/// Cherche des secrets dans un texte. Les empreintes ignorées sont écartées.
pub fn analyser(chemin: &str, texte: &str, ignores: &BTreeSet<String>) -> Vec<Trouvaille> {
    texte
        .lines()
        .enumerate()
        .filter_map(|(i, ligne)| {
            let (regle, valeur) = examiner(ligne)?;
            let empreinte = empreinte(regle, valeur);
            (!ignores.contains(&empreinte)).then(|| Trouvaille {
                chemin: chemin.to_string(),
                ligne: i + 1,
                regle: regle.to_string(),
                extrait: masquer(valeur),
                empreinte,
            })
        })
        .collect()
}

#[derive(Serialize, Deserialize, Default)]
struct Ignores {
    #[serde(default)]
    empreintes: BTreeSet<String>,
}

pub fn charger_ignores(racine: &Path) -> BTreeSet<String> {
    fs::read_to_string(racine.join(FICHIER_IGNORES))
        .ok()
        .and_then(|texte| serde_json::from_str::<Ignores>(&texte).ok())
        .map(|i| i.empreintes)
        .unwrap_or_default()
}

/// Ajoute une empreinte à la liste des secrets ignorés de l'espace.
pub fn ignorer(racine: &Path, empreinte: &str) -> Resultat<()> {
    let mut empreintes = charger_ignores(racine);
    empreintes.insert(empreinte.to_string());
    let fichier = racine.join(FICHIER_IGNORES);
    if let Some(parent) = fichier.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(
        fichier,
        serde_json::to_string_pretty(&Ignores { empreintes })? + "\n",
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn regles(texte: &str) -> Vec<(usize, String)> {
        analyser("n.md", texte, &BTreeSet::new())
            .into_iter()
            .map(|t| (t.ligne, t.regle))
            .collect()
    }

    // Les faux secrets sont assemblés à l'exécution pour ne pas déclencher les analyseurs du dépôt.
    fn faux_token() -> String {
        format!(
            "ghp_{}",
            "aB3dE6gH9jK2mN5pQ8sT1vW4yZ7bC0eF3hJ6"
                .chars()
                .take(36)
                .collect::<String>()
        )
    }

    #[test]
    fn detecte_un_token_github() {
        let texte = format!("# Notes\n\nLe token : {}\n", faux_token());
        assert_eq!(regles(&texte), [(3, "Token GitHub".to_string())]);
        let pat = format!("github_pat_{}", "A1b2C3d4E5".repeat(5));
        assert_eq!(regles(&pat), [(1, "Token GitHub".to_string())]);
    }

    #[test]
    fn detecte_les_cles_aws_et_azure() {
        let acces = format!("AKIA{}", "IOSFODNN7EXAMPL2");
        assert_eq!(regles(&acces)[0].1, "Clé d'accès AWS");
        let secrete = format!(
            "aws_secret_access_key = {}",
            "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY"
        );
        assert_eq!(regles(&secrete)[0].1, "Clé secrète AWS");
        let azure = format!(
            "DefaultEndpointsProtocol=https;AccountName=x;AccountKey={}==",
            "Zm9v".repeat(22)
        );
        assert_eq!(regles(&azure)[0].1, "Clé de compte de stockage Azure");
        let sas = format!(
            "https://x.blob.core.windows.net/c?sv=2022-11-02&sig={}",
            "aBcD1234%2F".repeat(4)
        );
        assert_eq!(regles(&sas)[0].1, "Signature d'accès partagé Azure");
    }

    #[test]
    fn detecte_les_cles_privees() {
        for entete in [
            "-----BEGIN PRIVATE KEY-----",
            "-----BEGIN OPENSSH PRIVATE KEY-----",
            "-----BEGIN RSA PRIVATE KEY-----",
        ] {
            assert_eq!(regles(entete), [(1, "Clé privée".to_string())], "{entete}");
        }
        assert!(regles("-----BEGIN PUBLIC KEY-----").is_empty());
        assert!(regles("-----BEGIN CERTIFICATE-----").is_empty());
    }

    #[test]
    fn detecte_les_chaines_de_connexion_sql_server() {
        // Faux secret recomposé ici, pour que les analyseurs de dépôt ne le prennent pas pour un vrai.
        let avec = format!(
            "Server=sql01;Database=ventes;User Id=app;Pass{}=Tr0ub{};",
            "word", "4dor"
        );
        assert_eq!(
            regles(&avec),
            [(1, "Chaîne de connexion avec mot de passe".to_string())]
        );
        assert_eq!(
            regles("Data Source=sql01;uid=sa;pwd=x")[0].1,
            "Chaîne de connexion avec mot de passe"
        );
        assert!(regles("Server=sql01;Database=ventes;Integrated Security=true;").is_empty());
        assert!(regles("Server=sql01;User Id=app;Password=<mot de passe>;").is_empty());
        assert!(regles("Server=sql01;User Id=app;Password=$env:MDP;").is_empty());
    }

    #[test]
    fn detecte_les_mots_de_passe_plausibles_seulement() {
        assert_eq!(
            regles("mot de passe : Soleil-2026!"),
            [(1, "Mot de passe".to_string())]
        );
        assert_eq!(regles("password=hunter2hunter2")[0].1, "Mot de passe");
        assert_eq!(regles("api_key: \"a8f3k2m9x7q1\"")[0].1, "Mot de passe");
        // Du texte courant qui parle de mots de passe n'est pas un secret.
        for anodin in [
            "mot de passe : inchangé",
            "Le mot de passe doit être changé tous les 90 jours.",
            "password: <à demander>",
            "password=********",
            "token: voir le coffre",
            "pwd = $PASSWORD",
            "mdp: xxxxxxxxxx",
        ] {
            assert!(regles(anodin).is_empty(), "{anodin}");
        }
    }

    #[test]
    fn masque_la_valeur_et_ignore_par_empreinte() {
        let texte = faux_token();
        let trouvailles = analyser("n.md", &texte, &BTreeSet::new());
        assert_eq!(trouvailles[0].extrait, "ghp_… (40 caractères)");
        assert!(!trouvailles[0].extrait.contains(&texte[8..]));
        let ignores = BTreeSet::from([trouvailles[0].empreinte.clone()]);
        assert!(analyser("ailleurs.md", &format!("ligne\n{texte}"), &ignores).is_empty());
    }

    #[test]
    fn consigne_les_ignores_sans_la_valeur() {
        let d = tempfile::tempdir().unwrap();
        let e = empreinte("Token GitHub", &faux_token());
        ignorer(d.path(), &e).unwrap();
        ignorer(d.path(), "autre").unwrap();
        assert_eq!(
            charger_ignores(d.path()),
            BTreeSet::from([e, "autre".to_string()])
        );
        let contenu = fs::read_to_string(d.path().join(FICHIER_IGNORES)).unwrap();
        assert!(!contenu.contains("ghp_"));
    }
}
