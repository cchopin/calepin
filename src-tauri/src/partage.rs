//! Partage d'une note par un lien : la note est publiée dans un gist secret de GitHub.
//! Un gist secret n'est pas répertorié, mais toute personne qui a son adresse peut le lire.
//!
//! Le token GitHub est dans le Trousseau. Il est donné à `curl` sur son entrée standard : il
//! n'apparaît ni dans la liste des processus ni dans un fichier. La liste des notes partagées
//! est dans `.carnet/partages.json` : elle suit l'espace d'un Mac à l'autre.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::erreur::{Erreur, Resultat};

/// Adresse de l'API à la place de celle de GitHub, pour les essais.
pub const VARIABLE_API: &str = "CARNET_GITHUB_API_ESSAI";
const API: &str = "https://api.github.com";
/// Pour les essais : où pousser les images, à la place des dépôts Git des gists.
pub const VARIABLE_DEPOTS: &str = "CARNET_GIST_GIT_ESSAI";
const DEPOTS: &str = "https://gist.github.com";
/// Dans le texte reçu de l'interface, adresse de l'image numéro N : `carnet-image://N/`.
const MARQUE_IMAGE: &str = "carnet-image://";
const IMAGE_MAX: u64 = 10 * 1024 * 1024;
const IMAGES_MAX: usize = 30;
const EXTENSIONS_IMAGE: [&str; 8] = ["png", "jpg", "jpeg", "gif", "webp", "svg", "avif", "bmp"];
const REGISTRE: &str = ".carnet/partages.json";
/// Au-delà, GitHub tronque le fichier dans ses réponses.
const TAILLE_MAX: usize = 900 * 1024;

/// Une seule opération de partage à la fois : le registre n'est jamais écrit par deux fils.
static VERROU: Mutex<()> = Mutex::new(());

/// Lien de partage d'une note.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Partage {
    /// Identifiant du gist.
    pub id: String,
    pub url: String,
    /// Nom du fichier dans le gist.
    pub fichier: String,
    /// Dernière publication, `AAAA-MM-JJ HH:MM`.
    pub date: String,
    /// Empreinte de ce qui a été publié : la mise à jour automatique ne renvoie rien d'identique.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub empreinte: Option<String>,
    /// Noms des images jointes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<String>,
    /// Gist à part qui porte les images : la page de la note ne montre que la note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub images_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub images_url: Option<String>,
}

/// Empreinte de ce que montre le lien : titre, nom du fichier et texte.
fn empreinte(titre: &str, fichier: &str, contenu: &str, images: &[Image]) -> String {
    use sha2::{Digest, Sha256};
    // « 2 » : images dans un gist à part. Un lien publié autrement est republié une fois.
    let mut condense = Sha256::new()
        .chain_update(b"2\0")
        .chain_update(titre.as_bytes())
        .chain_update([0])
        .chain_update(fichier.as_bytes())
        .chain_update([0])
        .chain_update(contenu.as_bytes());
    // Le nom d'une image vient de son contenu : une image remplacée change l'empreinte.
    for image in images {
        condense = condense
            .chain_update([0])
            .chain_update(image.nom.as_bytes());
    }
    condense
        .finalize()
        .iter()
        .map(|o| format!("{o:02x}"))
        .collect()
}

// --- Images jointes ---

/// Image de l'espace à joindre au gist, sous un nom tiré de son contenu.
pub struct Image {
    nom: String,
    octets: Vec<u8>,
}

/// Vrai si cette image de l'espace peut être jointe à un lien : sinon la note la mentionne seulement.
pub fn image_partageable(racine: &Path, chemin: &str) -> bool {
    let extension = chemin.rsplit('.').next().unwrap_or("").to_lowercase();
    EXTENSIONS_IMAGE.contains(&extension.as_str())
        && crate::fichiers::resoudre(racine, chemin)
            .ok()
            .and_then(|f| fs::metadata(f).ok())
            .is_some_and(|m| m.is_file() && m.len() <= IMAGE_MAX)
}

/// Lit les images citées par la note. Leur nom dans le gist ne dit rien du nom d'origine.
pub fn lire_images(racine: &Path, chemins: &[String]) -> Resultat<Vec<Image>> {
    use sha2::{Digest, Sha256};
    if chemins.len() > IMAGES_MAX {
        return Err(Erreur::message(format!(
            "cette note a plus de {IMAGES_MAX} images : elle ne peut pas être partagée par un lien"
        )));
    }
    chemins
        .iter()
        .map(|chemin| {
            let extension = chemin.rsplit('.').next().unwrap_or("").to_lowercase();
            if !EXTENSIONS_IMAGE.contains(&extension.as_str()) {
                return Err(Erreur::message(format!(
                    "« {chemin} » n'est pas une image que le lien peut montrer"
                )));
            }
            let fichier = crate::fichiers::resoudre(racine, chemin)?;
            if fs::metadata(&fichier)?.len() > IMAGE_MAX {
                return Err(Erreur::message(format!(
                    "l'image « {chemin} » dépasse 10 Mo : elle ne peut pas être partagée"
                )));
            }
            let octets = fs::read(&fichier)?;
            let condense: String = Sha256::digest(&octets)
                .iter()
                .take(10)
                .map(|o| format!("{o:02x}"))
                .collect();
            Ok(Image {
                nom: format!("image-{condense}.{extension}"),
                octets,
            })
        })
        .collect()
}

/// Adresse d'un fichier du gist, lisible par quiconque a le lien.
fn adresse_image(url: &str, nom: &str) -> String {
    match url.strip_prefix("https://gist.github.com/") {
        Some(reste) if reste.contains('/') => {
            format!("https://gist.githubusercontent.com/{reste}/raw/{nom}")
        }
        _ => format!("{url}/raw/{nom}"),
    }
}

/// Remplace chaque marque `carnet-image://N/` par l'adresse de l'image N dans le gist.
fn avec_adresses(contenu: &str, url: &str, images: &[Image]) -> String {
    let mut texte = contenu.to_string();
    // Du dernier au premier : la marque 1 n'est pas prise dans la marque 10.
    for (n, image) in images.iter().enumerate().rev() {
        texte = texte.replace(
            &format!("{MARQUE_IMAGE}{n}/"),
            &adresse_image(url, &image.nom),
        );
    }
    texte
}

fn noms(images: &[Image]) -> Vec<String> {
    let mut noms: Vec<String> = images.iter().map(|i| i.nom.clone()).collect();
    noms.sort();
    noms.dedup();
    noms
}

/// Dossier de travail effacé à la fin, lisible par l'utilisateur seul.
struct DossierTemporaire(PathBuf);

impl DossierTemporaire {
    fn creer() -> Resultat<Self> {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dossier =
            std::env::temp_dir().join(format!("carnet-gist-{}-{unique}", std::process::id()));
        crate::systeme::creer_dossier_prive(&dossier)?;
        Ok(DossierTemporaire(dossier))
    }
}

impl Drop for DossierTemporaire {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn base64(octets: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut sortie = String::new();
    for bloc in octets.chunks(3) {
        let n = (bloc[0] as u32) << 16
            | (*bloc.get(1).unwrap_or(&0) as u32) << 8
            | *bloc.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= bloc.len() {
                sortie.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                sortie.push('=');
            }
        }
    }
    sortie
}

impl Client {
    /// Git vers le dépôt d'un gist. Le token passe par l'environnement, jamais par les arguments,
    /// et ni la configuration Git de l'utilisateur ni son Trousseau ne sont consultés.
    fn git(&self, dossier: &Path, args: &[&str]) -> Resultat<String> {
        let autorisation = format!(
            "Authorization: Basic {}",
            base64(format!("x-access-token:{}", self.token).as_bytes())
        );
        let sortie = crate::systeme::commande("git")
            .current_dir(dossier)
            .args([
                "-c",
                "user.name=Carnet",
                "-c",
                "user.email=carnet@localhost",
                "-c",
                "core.quotepath=false",
            ])
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_CONFIG_COUNT", "1")
            .env(
                "GIT_CONFIG_KEY_0",
                "http.https://gist.github.com/.extraheader",
            )
            .env("GIT_CONFIG_VALUE_0", autorisation)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| Erreur::message(format!("git introuvable : {e}")))?;
        if !sortie.status.success() {
            let detail = String::from_utf8_lossy(&sortie.stderr).replace(&self.token, "***");
            let lignes = || detail.lines().map(str::trim).filter(|l| !l.is_empty());
            let detail = lignes()
                .find(|l| l.starts_with("fatal:"))
                .or_else(|| lignes().last())
                .unwrap_or("")
                .to_string();
            return Err(Erreur::message(format!(
                "GitHub n'a pas accepté les images de la note ({detail})"
            )));
        }
        Ok(String::from_utf8_lossy(&sortie.stdout).into_owned())
    }

    /// Met dans le gist exactement ces images : ajoute celles qui manquent, retire les anciennes.
    fn pousser_images(&self, id: &str, images: &[Image]) -> Resultat<()> {
        let travail = DossierTemporaire::creer()?;
        let depot = travail.0.join("gist");
        let source = format!("{}/{id}.git", self.depots);
        let cible = depot
            .to_str()
            .ok_or_else(|| Erreur::message("dossier temporaire inutilisable"))?;
        self.git(
            &travail.0,
            &["clone", "--quiet", "--depth", "1", &source, cible],
        )?;
        for entree in fs::read_dir(&depot)? {
            let nom = entree?.file_name().to_string_lossy().into_owned();
            if nom.starts_with("image-") && !images.iter().any(|i| i.nom == nom) {
                fs::remove_file(depot.join(nom))?;
            }
        }
        for image in images {
            fs::write(depot.join(&image.nom), &image.octets)?;
        }
        self.git(&depot, &["add", "--all"])?;
        if self
            .git(&depot, &["status", "--porcelain"])?
            .trim()
            .is_empty()
        {
            return Ok(());
        }
        self.git(&depot, &["commit", "--quiet", "-m", "Images de la note"])?;
        self.git(&depot, &["push", "--quiet", "origin", "HEAD"])?;
        Ok(())
    }
}

type Registre = BTreeMap<String, Partage>;

// --- Registre des notes partagées ---

/// Un registre absent est vide ; un registre illisible est une erreur : il ne sera pas écrasé,
/// sinon les liens déjà créés seraient oubliés sans être supprimés.
fn charger(racine: &Path) -> Resultat<Registre> {
    let texte = match fs::read_to_string(racine.join(REGISTRE)) {
        Ok(texte) => texte,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Registre::new()),
        Err(e) => return Err(e.into()),
    };
    serde_json::from_str(&texte).map_err(|_| {
        Erreur::message(
            "la liste des notes partagées est illisible : corrigez ou supprimez le fichier .carnet/partages.json",
        )
    })
}

fn enregistrer(racine: &Path, registre: &Registre) -> Resultat<()> {
    if registre.is_empty() {
        return match fs::remove_file(racine.join(REGISTRE)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        };
    }
    fs::create_dir_all(racine.join(".carnet"))?;
    crate::fichiers::ecrire(
        racine,
        REGISTRE,
        &(serde_json::to_string_pretty(registre)? + "\n"),
    )
}

/// Une note partagée de l'espace.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Inscrit {
    pub chemin: String,
    #[serde(flatten)]
    pub partage: Partage,
    /// Faux si la note a été supprimée : son lien, lui, existe toujours.
    pub existe: bool,
}

pub fn lister(racine: &Path) -> Resultat<Vec<Inscrit>> {
    Ok(charger(racine)?
        .into_iter()
        .map(|(chemin, partage)| {
            let existe = crate::fichiers::resoudre(racine, &chemin).is_ok_and(|f| f.is_file());
            Inscrit {
                chemin,
                partage,
                existe,
            }
        })
        .collect())
}

pub fn de(racine: &Path, chemin: &str) -> Resultat<Option<Partage>> {
    Ok(charger(racine)?.remove(chemin))
}

/// Après un renommage ou un déplacement, d'une note ou d'un dossier : les liens suivent.
pub fn suivre(racine: &Path, ancien: &str, nouveau: &str) -> Resultat<()> {
    let _garde = VERROU.lock().unwrap_or_else(|e| e.into_inner());
    let avant = charger(racine)?;
    let prefixe = format!("{ancien}/");
    let apres: Registre = avant
        .iter()
        .map(|(chemin, partage)| {
            let chemin = match chemin.strip_prefix(&prefixe) {
                _ if chemin == ancien => nouveau.to_string(),
                Some(reste) => format!("{nouveau}/{reste}"),
                None => chemin.clone(),
            };
            (chemin, partage.clone())
        })
        .collect();
    if apres == avant {
        return Ok(());
    }
    enregistrer(racine, &apres)
}

// --- Token GitHub ---

pub mod token {
    use super::*;

    const SERVICE: &str = "app.carnet.partage";
    const COMPTE: &str = "github";

    fn dossier_essai() -> Option<PathBuf> {
        std::env::var_os(crate::chiffrement::VARIABLE_TROUSSEAU)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    }

    /// Un token GitHub ne contient que des lettres, des chiffres et des tirets bas. Rien d'autre
    /// n'est accepté : il est écrit dans des commandes lues par `security` et par `curl`.
    pub fn valider(token: &str) -> Resultat<&str> {
        let token = token.trim();
        if token.len() < 20
            || token.len() > 255
            || !token.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(Erreur::message(
                "ce texte ne ressemble pas à un token GitHub : il commence par ghp_ ou github_pat_",
            ));
        }
        Ok(token)
    }

    pub fn lire() -> Resultat<Option<String>> {
        lire_dans(dossier_essai().as_deref())
    }

    pub fn ecrire(token: &str) -> Resultat<()> {
        ecrire_dans(dossier_essai().as_deref(), token)
    }

    pub fn supprimer() -> Resultat<()> {
        supprimer_dans(dossier_essai().as_deref())
    }

    fn fichier(dossier: &Path) -> PathBuf {
        dossier.join(format!("{SERVICE}-{COMPTE}"))
    }

    pub(super) fn lire_dans(essai: Option<&Path>) -> Resultat<Option<String>> {
        if let Some(dossier) = essai {
            return Ok(fs::read_to_string(fichier(dossier))
                .ok()
                .map(|s| s.trim().to_string()));
        }
        crate::systeme::coffre::lire(SERVICE, COMPTE)
    }

    pub(super) fn ecrire_dans(essai: Option<&Path>, token: &str) -> Resultat<()> {
        let token = valider(token)?;
        if let Some(dossier) = essai {
            fs::create_dir_all(dossier)?;
            fs::write(fichier(dossier), token)?;
        } else {
            crate::systeme::coffre::ecrire(SERVICE, COMPTE, token)?;
        }
        if lire_dans(essai)?.as_deref() != Some(token) {
            return Err(Erreur::message(format!(
                "le token n'a pas pu être enregistré dans le {}",
                crate::systeme::coffre::NOM
            )));
        }
        Ok(())
    }

    pub(super) fn supprimer_dans(essai: Option<&Path>) -> Resultat<()> {
        if let Some(dossier) = essai {
            let _ = fs::remove_file(fichier(dossier));
        } else {
            crate::systeme::coffre::supprimer(SERVICE, COMPTE);
        }
        Ok(())
    }
}

// --- Appels à GitHub ---

/// De quoi appeler l'API de GitHub.
pub struct Client {
    base: String,
    /// Où sont les dépôts Git des gists.
    depots: String,
    token: String,
}

struct Reponse {
    code: u16,
    entetes: String,
    corps: Value,
}

/// Fichier temporaire lisible par l'utilisateur seul, supprimé dès qu'il ne sert plus.
struct Temporaire(PathBuf);

impl Temporaire {
    fn creer(contenu: &[u8]) -> Resultat<Self> {
        let instant = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let chemin = std::env::temp_dir().join(format!(
            "carnet-partage-{}-{instant}.json",
            std::process::id()
        ));
        let mut fichier =
            crate::systeme::reserver(fs::OpenOptions::new().write(true).create_new(true))
                .open(&chemin)?;
        let garde = Temporaire(chemin);
        fichier.write_all(contenu)?;
        Ok(garde)
    }
}

impl Drop for Temporaire {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Valeur entre guillemets d'un fichier de configuration de `curl`.
fn citer(valeur: &str) -> Resultat<String> {
    if valeur.chars().any(|c| c.is_control()) {
        return Err(Erreur::message("valeur inattendue dans la requête"));
    }
    Ok(format!(
        "\"{}\"",
        valeur.replace('\\', "\\\\").replace('"', "\\\"")
    ))
}

/// Sépare les en-têtes du corps. Une réponse peut commencer par plusieurs blocs d'en-têtes
/// (réponse intermédiaire, mandataire) : seul le dernier est gardé.
fn decouper(mut texte: &str) -> (String, &str) {
    let mut entetes = String::new();
    while texte.starts_with("HTTP/") {
        let Some((bloc, reste)) = texte
            .split_once("\r\n\r\n")
            .or_else(|| texte.split_once("\n\n"))
        else {
            return (texte.to_string(), "");
        };
        entetes = bloc.to_string();
        texte = reste;
    }
    (entetes, texte)
}

fn entete<'a>(entetes: &'a str, nom: &str) -> Option<&'a str> {
    entetes.lines().find_map(|ligne| {
        let (cle, valeur) = ligne.split_once(':')?;
        cle.trim().eq_ignore_ascii_case(nom).then(|| valeur.trim())
    })
}

impl Client {
    /// Client pour GitHub, avec le token du Trousseau.
    pub fn reel() -> Resultat<Self> {
        let token = token::lire()?.ok_or_else(|| {
            Erreur::message(
                "aucun token GitHub pour le partage : donnez-en un dans le dialogue de partage",
            )
        })?;
        Self::avec(&token)
    }

    pub fn avec(token: &str) -> Resultat<Self> {
        let base = std::env::var(VARIABLE_API)
            .ok()
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| API.to_string());
        let depots = std::env::var(VARIABLE_DEPOTS)
            .ok()
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| DEPOTS.to_string());
        Ok(Client {
            base,
            depots,
            token: token::valider(token)?.to_string(),
        })
    }

    fn appeler(&self, methode: &str, chemin: &str, corps: Option<&Value>) -> Resultat<Reponse> {
        let mut config = vec![
            format!("url = {}", citer(&format!("{}{chemin}", self.base))?),
            format!("request = {}", citer(methode)?),
            "max-time = 40".to_string(),
            "connect-timeout = 15".to_string(),
            "include".to_string(),
            "user-agent = \"Carnet\"".to_string(),
            "header = \"Accept: application/vnd.github+json\"".to_string(),
            "header = \"X-GitHub-Api-Version: 2022-11-28\"".to_string(),
            format!(
                "header = {}",
                citer(&format!("Authorization: Bearer {}", self.token))?
            ),
            // Pas de réponse intermédiaire à attendre avant d'envoyer le corps.
            "header = \"Expect:\"".to_string(),
            "write-out = \"\\n%{http_code}\"".to_string(),
        ];
        // Jamais autre chose que https vers GitHub ; seuls les essais passent par http, en local.
        if self.base.starts_with("https://") {
            config.push("proto = \"=https\"".to_string());
        }
        let mut temporaire = None;
        if let Some(corps) = corps {
            let fichier = Temporaire::creer(serde_json::to_string(corps)?.as_bytes())?;
            let chemin = fichier
                .0
                .to_str()
                .ok_or_else(|| Erreur::message("dossier temporaire inutilisable"))?;
            config.push("header = \"Content-Type: application/json\"".to_string());
            config.push(format!("data-binary = {}", citer(&format!("@{chemin}"))?));
            temporaire = Some(fichier);
        }
        // `-q` : le fichier de configuration personnel de curl n'est pas lu.
        let mut enfant = crate::systeme::commande(crate::systeme::curl())
            .args(["-q", "-sS", "-K", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| Erreur::message(format!("curl introuvable : {e}")))?;
        if let Some(mut entree) = enfant.stdin.take() {
            entree.write_all((config.join("\n") + "\n").as_bytes())?;
        }
        let sortie = enfant.wait_with_output()?;
        drop(temporaire);
        if !sortie.status.success() {
            return Err(Erreur::message(
                "GitHub est injoignable : vérifiez la connexion, puis réessayez",
            ));
        }
        let texte = String::from_utf8_lossy(&sortie.stdout);
        let (reste, code) = texte.rsplit_once('\n').unwrap_or(("", &texte));
        let code: u16 = code
            .trim()
            .parse()
            .map_err(|_| Erreur::message("réponse de GitHub incompréhensible"))?;
        let (entetes, corps) = decouper(reste);
        Ok(Reponse {
            code,
            entetes,
            corps: serde_json::from_str(corps.trim()).unwrap_or(Value::Null),
        })
    }

    /// Erreur lisible pour une réponse de refus.
    fn refus(reponse: &Reponse, action: &str) -> Erreur {
        let detail = reponse
            .corps
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        let limite = entete(&reponse.entetes, "x-ratelimit-remaining") == Some("0");
        Erreur::message(match reponse.code {
            401 => "GitHub refuse ce token : il est faux, expiré ou révoqué".to_string(),
            403 | 429 if limite => {
                "GitHub limite le nombre de requêtes : réessayez dans quelques minutes".to_string()
            }
            403 | 404 => {
                format!("GitHub refuse de {action} : le token doit avoir le droit « gist »")
            }
            code if detail.is_empty() => format!("GitHub n'a pas pu {action} (réponse {code})"),
            code => format!("GitHub n'a pas pu {action} (réponse {code} : {detail})"),
        })
    }

    /// Vérifie que le token est accepté et renvoie le nom du compte. Un token classique annonce
    /// ses droits : sans le droit « gist », il est refusé tout de suite.
    pub fn verifier(&self) -> Resultat<String> {
        let reponse = self.appeler("GET", "/user", None)?;
        if reponse.code != 200 {
            return Err(Self::refus(&reponse, "reconnaître ce token"));
        }
        if let Some(droits) = entete(&reponse.entetes, "x-oauth-scopes") {
            if !droits.split(',').any(|d| d.trim() == "gist") {
                return Err(Erreur::message(
                    "ce token n'a pas le droit « gist » : créez-en un qui l'a",
                ));
            }
        }
        Ok(reponse
            .corps
            .get("login")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string())
    }

    fn lu(reponse: &Reponse) -> Resultat<(String, String)> {
        let id = reponse
            .corps
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("");
        let url = reponse
            .corps
            .get("html_url")
            .and_then(Value::as_str)
            .unwrap_or("");
        if !identifiant_valide(id)
            || !url.starts_with("https://gist.github.com/")
            || url.chars().any(char::is_whitespace)
        {
            return Err(Erreur::message("réponse de GitHub incompréhensible"));
        }
        Ok((id.to_string(), url.to_string()))
    }
}

fn identifiant_valide(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric())
}

/// Nom du fichier dans le gist : celui de la note, sans ce que GitHub refuse.
fn nom_de_fichier(chemin: &str) -> String {
    let nom = chemin.rsplit('/').next().unwrap_or(chemin).trim();
    let propre: String = nom
        .chars()
        .map(|c| {
            if c == '/' || c == '\\' || c.is_control() {
                '-'
            } else {
                c
            }
        })
        .collect();
    // GitHub réserve les noms `gistfileN`.
    if propre.is_empty() || propre.to_lowercase().starts_with("gistfile") {
        "note.md".to_string()
    } else {
        propre
    }
}

/// Résultat d'une publication.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Publication {
    pub partage: Partage,
    /// Vrai si un lien vient d'être créé ; faux si le lien existant a été mis à jour.
    pub nouveau: bool,
    /// Vrai si l'ancien lien avait disparu de GitHub : celui-ci le remplace.
    pub remplace: bool,
}

/// Ce qu'une note doit respecter pour sortir du Mac. `ignores` : empreintes des secrets acceptés.
fn verifier_note(
    racine: &Path,
    chemin: &str,
    contenu: &str,
    ignores: &BTreeSet<String>,
) -> Resultat<()> {
    if !chemin.to_lowercase().ends_with(".md")
        || !crate::fichiers::resoudre(racine, chemin)?.is_file()
    {
        return Err(Erreur::message("seule une note peut être partagée"));
    }
    if contenu.trim().is_empty() {
        return Err(Erreur::message(
            "cette note est vide : il n'y a rien à partager",
        ));
    }
    if contenu.len() > TAILLE_MAX {
        return Err(Erreur::message(
            "cette note est trop longue pour être partagée par un lien",
        ));
    }
    if let Some(secret) = crate::secrets::analyser(chemin, contenu, ignores).first() {
        return Err(Erreur::message(format!(
            "la ligne {} contient ce qui ressemble à un secret ({}) : retirez-le avant de partager la note",
            secret.ligne, secret.regle
        )));
    }
    Ok(())
}

fn description_de(titre: &str) -> String {
    titre
        .chars()
        .filter(|c| !c.is_control())
        .take(200)
        .collect()
}

/// Issue de la mise à jour automatique d'un lien.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Actualisation {
    /// La note n'a pas de lien : rien n'est jamais créé sans geste.
    NonPartagee,
    /// Le lien montre déjà ce texte.
    Inchangee,
    /// Aucun token dans le Trousseau de ce Mac.
    SansToken,
    Publiee,
    /// Le gist a été supprimé sur GitHub : il n'est pas recréé sans geste.
    Disparue,
}

/// Ce qui part dans le gist.
struct Envoi<'a> {
    description: String,
    fichier: String,
    contenu: &'a str,
    images: &'a [Image],
    date: &'a str,
}

/// Gist à part qui porte les images d'une note.
#[derive(Clone)]
struct DepotImages {
    id: String,
    url: String,
}

impl Envoi<'_> {
    fn empreinte(&self) -> String {
        empreinte(&self.description, &self.fichier, self.contenu, self.images)
    }

    fn partage(&self, id: String, url: String, depot: Option<&DepotImages>) -> Partage {
        Partage {
            id,
            url,
            fichier: self.fichier.clone(),
            date: self.date.to_string(),
            empreinte: Some(self.empreinte()),
            images: if depot.is_some() {
                noms(self.images)
            } else {
                Vec::new()
            },
            images_id: depot.map(|d| d.id.clone()),
            images_url: depot.map(|d| d.url.clone()),
        }
    }
}

impl Partage {
    fn depot_images(&self) -> Option<DepotImages> {
        let id = self.images_id.clone().filter(|id| identifiant_valide(id))?;
        Some(DepotImages {
            id,
            url: self.images_url.clone()?,
        })
    }
}

impl Client {
    /// Supprime un gist. Vrai s'il n'existe plus après l'appel.
    fn supprimer(&self, id: &str) -> Resultat<bool> {
        let reponse = self.appeler("DELETE", &format!("/gists/{id}"), None)?;
        Ok(reponse.code == 204 || reponse.code == 404)
    }

    fn creer_depot_images(&self, envoi: &Envoi) -> Resultat<DepotImages> {
        let corps = json!({
            "description": format!("Images de : {}", envoi.description),
            "public": false,
            "files": { "Images.md": { "content": "Images d'une note partagée depuis Carnet.\n" } },
        });
        let reponse = self.appeler("POST", "/gists", Some(&corps))?;
        if reponse.code != 201 {
            return Err(Client::refus(&reponse, "joindre les images"));
        }
        let (id, url) = Client::lu(&reponse)?;
        Ok(DepotImages { id, url })
    }

    /// Met les images de la note dans leur gist. Renvoie ce gist (aucun sans image), et vrai
    /// s'il vient d'être créé.
    fn placer_images(
        &self,
        existant: &Partage,
        envoi: &Envoi,
    ) -> Resultat<(Option<DepotImages>, bool)> {
        if envoi.images.is_empty() {
            return Ok((None, false));
        }
        if let Some(depot) = existant.depot_images() {
            if noms(envoi.images) == existant.images {
                return Ok((Some(depot), false));
            }
            match self.pousser_images(&depot.id, envoi.images) {
                Ok(()) => return Ok((Some(depot), false)),
                Err(e) => {
                    // Supprimé sur GitHub : un nouveau le remplace. Tout autre échec remonte.
                    if self
                        .appeler("GET", &format!("/gists/{}", depot.id), None)?
                        .code
                        != 404
                    {
                        return Err(e);
                    }
                }
            }
        }
        let depot = self.creer_depot_images(envoi)?;
        if let Err(e) = self.pousser_images(&depot.id, envoi.images) {
            let _ = self.supprimer(&depot.id);
            return Err(e);
        }
        Ok((Some(depot), true))
    }
}

/// Met à jour un gist existant : les images si elles ont changé, puis le texte qui les cite.
/// `None` : le gist n'existe plus sur GitHub.
fn remplacer(client: &Client, existant: &Partage, envoi: &Envoi) -> Resultat<Option<Partage>> {
    // Les images d'abord : le lien ne montre jamais un texte dont les images manquent.
    let (depot, cree) = client.placer_images(existant, envoi)?;
    let abandonner = || {
        if let Some(depot) = depot.as_ref().filter(|_| cree) {
            let _ = client.supprimer(&depot.id);
        }
    };
    let contenu = match &depot {
        Some(depot) => avec_adresses(envoi.contenu, &depot.url, envoi.images),
        None => envoi.contenu.to_string(),
    };
    // Le fichier garde sa place dans le gist, même si la note a changé de nom.
    let note = json!({ "filename": envoi.fichier, "content": contenu });
    let mut fichiers = json!({ existant.fichier.as_str(): note.clone() });
    // Un lien d'avant gardait ses images à côté de la note : elles en sortent.
    let anciennes = existant.images_id.is_none() && !existant.images.is_empty();
    if anciennes {
        for nom in &existant.images {
            fichiers[nom.as_str()] = Value::Null;
        }
    }
    let appel = |fichiers: &Value| {
        let corps = json!({ "description": envoi.description, "files": fichiers });
        client.appeler("PATCH", &format!("/gists/{}", existant.id), Some(&corps))
    };
    let mut reponse = appel(&fichiers).inspect_err(|_| abandonner())?;
    if reponse.code == 422 && anciennes {
        // Ces images n'y étaient déjà plus.
        reponse =
            appel(&json!({ existant.fichier.as_str(): note })).inspect_err(|_| abandonner())?;
    }
    match reponse.code {
        200 => {
            let (id, url) = Client::lu(&reponse).inspect_err(|_| abandonner())?;
            let mut partage = envoi.partage(id, url, depot.as_ref());
            // Plus d'image dans la note : leur gist disparaît. S'il résiste, il reste inscrit
            // pour être supprimé à l'arrêt du partage.
            if let (None, Some(ancien)) = (&depot, existant.depot_images()) {
                if !client.supprimer(&ancien.id).unwrap_or(false) {
                    partage.images_id = Some(ancien.id);
                    partage.images_url = Some(ancien.url);
                }
            }
            Ok(Some(partage))
        }
        404 => {
            abandonner();
            Ok(None)
        }
        _ => {
            abandonner();
            Err(Client::refus(&reponse, "mettre à jour le lien"))
        }
    }
}

/// Met à jour le lien d'une note déjà partagée, seulement si ce qu'il montre a changé.
/// `client` n'est demandé (et le Trousseau lu) que s'il y a quelque chose à envoyer.
#[allow(clippy::too_many_arguments)]
pub fn actualiser(
    client: impl FnOnce() -> Resultat<Option<Client>>,
    racine: &Path,
    chemin: &str,
    titre: &str,
    contenu: &str,
    images: &[Image],
    ignores: &BTreeSet<String>,
    date: &str,
) -> Resultat<Actualisation> {
    let _garde = VERROU.lock().unwrap_or_else(|e| e.into_inner());
    let mut registre = charger(racine)?;
    let Some(existant) = registre
        .get(chemin)
        .filter(|p| identifiant_valide(&p.id))
        .cloned()
    else {
        return Ok(Actualisation::NonPartagee);
    };
    let envoi = Envoi {
        description: description_de(titre),
        fichier: nom_de_fichier(chemin),
        contenu,
        images,
        date,
    };
    if existant.empreinte == Some(envoi.empreinte()) {
        return Ok(Actualisation::Inchangee);
    }
    verifier_note(racine, chemin, contenu, ignores)?;
    let Some(client) = client()? else {
        return Ok(Actualisation::SansToken);
    };
    match remplacer(&client, &existant, &envoi)? {
        Some(partage) => {
            registre.insert(chemin.to_string(), partage);
            enregistrer(racine, &registre)?;
            Ok(Actualisation::Publiee)
        }
        None => Ok(Actualisation::Disparue),
    }
}

/// Publie la note, ou met à jour son lien. `ignores` : empreintes des secrets acceptés.
#[allow(clippy::too_many_arguments)]
pub fn publier(
    client: &Client,
    racine: &Path,
    chemin: &str,
    titre: &str,
    contenu: &str,
    images: &[Image],
    ignores: &BTreeSet<String>,
    date: &str,
) -> Resultat<Publication> {
    verifier_note(racine, chemin, contenu, ignores)?;
    let _garde = VERROU.lock().unwrap_or_else(|e| e.into_inner());
    let mut registre = charger(racine)?;
    let envoi = Envoi {
        description: description_de(titre),
        fichier: nom_de_fichier(chemin),
        contenu,
        images,
        date,
    };

    let mut remplace = false;
    if let Some(existant) = registre
        .get(chemin)
        .filter(|p| identifiant_valide(&p.id))
        .cloned()
    {
        match remplacer(client, &existant, &envoi)? {
            Some(partage) => {
                registre.insert(chemin.to_string(), partage.clone());
                enregistrer(racine, &registre)?;
                return Ok(Publication {
                    partage,
                    nouveau: false,
                    remplace: false,
                });
            }
            // Le gist a été supprimé sur GitHub : un nouveau lien le remplace, images comprises.
            None => {
                remplace = true;
                if let Some(depot) = existant.depot_images() {
                    let _ = client.supprimer(&depot.id);
                }
            }
        }
    }
    let vierge = envoi.partage(String::new(), String::new(), None);
    let (depot, _) = client.placer_images(&vierge, &envoi)?;
    // Un gist que Carnet ne connaîtrait pas ne pourrait plus être supprimé d'ici.
    let abandonner = |note: Option<&str>| {
        for id in note
            .into_iter()
            .chain(depot.as_ref().map(|d| d.id.as_str()))
        {
            let _ = client.supprimer(id);
        }
    };
    let contenu = match &depot {
        Some(depot) => avec_adresses(contenu, &depot.url, images),
        None => contenu.to_string(),
    };
    let corps = json!({
        "description": envoi.description,
        "public": false,
        "files": { envoi.fichier.as_str(): { "content": contenu } },
    });
    let reponse = client
        .appeler("POST", "/gists", Some(&corps))
        .inspect_err(|_| abandonner(None))?;
    if reponse.code != 201 {
        abandonner(None);
        return Err(Client::refus(&reponse, "créer le lien"));
    }
    let (id, url) = Client::lu(&reponse).inspect_err(|_| abandonner(None))?;
    let partage = envoi.partage(id.clone(), url, depot.as_ref());
    registre.insert(chemin.to_string(), partage.clone());
    enregistrer(racine, &registre).inspect_err(|_| abandonner(Some(&id)))?;
    Ok(Publication {
        partage,
        nouveau: true,
        remplace,
    })
}

/// Supprime le lien de partage : le gist disparaît de GitHub, et celui de ses images avec lui.
pub fn arreter(client: &Client, racine: &Path, chemin: &str) -> Resultat<()> {
    let _garde = VERROU.lock().unwrap_or_else(|e| e.into_inner());
    let mut registre = charger(racine)?;
    let Some(partage) = registre.get(chemin) else {
        return Ok(());
    };
    if identifiant_valide(&partage.id) {
        let reponse = client.appeler("DELETE", &format!("/gists/{}", partage.id), None)?;
        // 404 : déjà supprimé sur GitHub.
        if reponse.code != 204 && reponse.code != 404 {
            return Err(Client::refus(&reponse, "supprimer le lien"));
        }
    }
    if let Some(depot) = partage.depot_images() {
        let reponse = client.appeler("DELETE", &format!("/gists/{}", depot.id), None)?;
        if reponse.code != 204 && reponse.code != 404 {
            return Err(Client::refus(&reponse, "supprimer les images du lien"));
        }
    }
    registre.remove(chemin);
    enregistrer(racine, &registre)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read};
    use std::net::TcpListener;
    use std::process::Command;
    use std::sync::Arc;

    const TOKEN: &str = "ghp_jetonDessaiPourLesTests0123456789";

    #[derive(Debug, Clone)]
    struct Requete {
        methode: String,
        chemin: String,
        autorisation: String,
        agent: String,
        corps: String,
    }

    /// Faux GitHub : répond à chaque requête par ce que décide `repondre` (code, en-têtes, corps).
    struct Serveur {
        base: String,
        recues: Arc<Mutex<Vec<Requete>>>,
        /// Dépôts Git des gists, pour les images.
        dossier: tempfile::TempDir,
        depots: String,
    }

    impl Serveur {
        fn lancer(
            repondre: impl Fn(&Requete) -> (u16, &'static str, String) + Send + 'static,
        ) -> Self {
            let ecoute = TcpListener::bind("127.0.0.1:0").unwrap();
            let base = format!("http://{}", ecoute.local_addr().unwrap());
            let recues = Arc::new(Mutex::new(Vec::new()));
            let journal = recues.clone();
            std::thread::spawn(move || {
                for flux in ecoute.incoming() {
                    let Ok(mut flux) = flux else { continue };
                    let mut lecteur = BufReader::new(flux.try_clone().unwrap());
                    let mut premiere = String::new();
                    if lecteur.read_line(&mut premiere).unwrap_or(0) == 0 {
                        continue;
                    }
                    let mut mots = premiere.split_whitespace();
                    let mut requete = Requete {
                        methode: mots.next().unwrap_or("").to_string(),
                        chemin: mots.next().unwrap_or("").to_string(),
                        autorisation: String::new(),
                        agent: String::new(),
                        corps: String::new(),
                    };
                    let mut taille = 0;
                    loop {
                        let mut ligne = String::new();
                        if lecteur.read_line(&mut ligne).unwrap_or(0) == 0
                            || ligne.trim().is_empty()
                        {
                            break;
                        }
                        if let Some((cle, valeur)) = ligne.split_once(':') {
                            match cle.to_lowercase().as_str() {
                                "content-length" => taille = valeur.trim().parse().unwrap_or(0),
                                "authorization" => requete.autorisation = valeur.trim().to_string(),
                                "user-agent" => requete.agent = valeur.trim().to_string(),
                                _ => {}
                            }
                        }
                    }
                    let mut corps = vec![0; taille];
                    lecteur.read_exact(&mut corps).unwrap();
                    requete.corps = String::from_utf8(corps).unwrap();
                    let (code, entetes, corps) = repondre(&requete);
                    journal.lock().unwrap().push(requete);
                    let _ = write!(
                        flux,
                        "HTTP/1.1 {code} X\r\nContent-Length: {}\r\nConnection: close\r\n{entetes}\r\n{corps}",
                        corps.len()
                    );
                }
            });
            let dossier = tempfile::tempdir().unwrap();
            let depots = format!("file://{}", dossier.path().display());
            Serveur {
                base,
                recues,
                dossier,
                depots,
            }
        }

        fn client(&self) -> Client {
            Client {
                base: self.base.clone(),
                depots: self.depots.clone(),
                token: TOKEN.to_string(),
            }
        }

        fn recues(&self) -> Vec<Requete> {
            self.recues.lock().unwrap().clone()
        }
    }

    fn gist(id: &str) -> String {
        json!({ "id": id, "html_url": format!("https://gist.github.com/quelquun/{id}") })
            .to_string()
    }

    /// Faux GitHub qui tient ses gists : création, mise à jour, suppression.
    fn github() -> Serveur {
        let compteur = Mutex::new(0);
        let vivants = Mutex::new(BTreeSet::<String>::new());
        Serveur::lancer(move |r| {
            let id = r.chemin.strip_prefix("/gists/").unwrap_or("").to_string();
            match (r.methode.as_str(), r.chemin.as_str()) {
                ("POST", "/gists") => {
                    let mut n = compteur.lock().unwrap();
                    *n += 1;
                    let id = format!("abc{n}");
                    vivants.lock().unwrap().insert(id.clone());
                    (201, "", gist(&id))
                }
                ("PATCH" | "GET", _) if vivants.lock().unwrap().contains(&id) => {
                    (200, "", gist(&id))
                }
                ("DELETE", _) if vivants.lock().unwrap().remove(&id) => (204, "", String::new()),
                _ => (404, "", json!({ "message": "Not Found" }).to_string()),
            }
        })
    }

    fn espace() -> tempfile::TempDir {
        let dossier = tempfile::tempdir().unwrap();
        fs::create_dir_all(dossier.path().join("projets")).unwrap();
        fs::write(dossier.path().join("projets/Plan.md"), "# Plan\n").unwrap();
        dossier
    }

    fn publier_simple(
        client: &Client,
        racine: &Path,
        chemin: &str,
        contenu: &str,
    ) -> Resultat<Publication> {
        publier(
            client,
            racine,
            chemin,
            "Plan",
            contenu,
            &[],
            &BTreeSet::new(),
            "2026-12-10 09:00",
        )
    }

    #[test]
    fn une_note_est_publiee_dans_un_gist_secret() {
        let serveur = github();
        let espace = espace();
        // Tout ce qui pourrait casser une requête mal construite : guillemets, barres obliques
        // inverses, arobase en tête, accents, sauts de ligne, texte long.
        let contenu = format!(
            "@début \"cité\" \\n réel\n\tété 日本 %{{http_code}}\n{}\n",
            "ligne longue ".repeat(20_000)
        );
        let publication = publier_simple(
            &serveur.client(),
            espace.path(),
            "projets/Plan.md",
            &contenu,
        )
        .unwrap();
        assert!(publication.nouveau && !publication.remplace);
        assert_eq!(
            publication.partage.url,
            "https://gist.github.com/quelquun/abc1"
        );
        assert_eq!(publication.partage.fichier, "Plan.md");

        let recues = serveur.recues();
        assert_eq!(recues.len(), 1);
        assert_eq!(
            (recues[0].methode.as_str(), recues[0].chemin.as_str()),
            ("POST", "/gists")
        );
        assert_eq!(recues[0].autorisation, format!("Bearer {TOKEN}"));
        assert_eq!(recues[0].agent, "Carnet");
        let corps: Value = serde_json::from_str(&recues[0].corps).unwrap();
        assert_eq!(corps["public"], json!(false));
        assert_eq!(corps["description"], json!("Plan"));
        assert_eq!(corps["files"]["Plan.md"]["content"], json!(contenu));

        assert_eq!(
            de(espace.path(), "projets/Plan.md").unwrap(),
            Some(publication.partage)
        );
    }

    fn actualiser_simple(
        serveur: &Serveur,
        racine: &Path,
        contenu: &str,
    ) -> Resultat<Actualisation> {
        let client = serveur.client();
        actualiser(
            || Ok(Some(client)),
            racine,
            "projets/Plan.md",
            "Plan",
            contenu,
            &[],
            &BTreeSet::new(),
            "2026-12-11 10:00",
        )
    }

    #[test]
    fn la_mise_a_jour_automatique_n_envoie_que_ce_qui_a_change() {
        let serveur = github();
        let espace = espace();
        publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v1\n").unwrap();

        // Même texte : rien ne part, et le Trousseau n'est même pas lu.
        let issue = actualiser(
            || panic!("le token ne doit pas être demandé"),
            espace.path(),
            "projets/Plan.md",
            "Plan",
            "v1\n",
            &[],
            &BTreeSet::new(),
            "2026-12-11 10:00",
        )
        .unwrap();
        assert_eq!(issue, Actualisation::Inchangee);
        assert_eq!(serveur.recues().len(), 1);

        assert_eq!(
            actualiser_simple(&serveur, espace.path(), "v2\n").unwrap(),
            Actualisation::Publiee
        );
        let recues = serveur.recues();
        assert_eq!(
            (recues[1].methode.as_str(), recues[1].chemin.as_str()),
            ("PATCH", "/gists/abc1")
        );
        let corps: Value = serde_json::from_str(&recues[1].corps).unwrap();
        assert_eq!(corps["files"]["Plan.md"]["content"], json!("v2\n"));
        assert_eq!(
            de(espace.path(), "projets/Plan.md").unwrap().unwrap().date,
            "2026-12-11 10:00"
        );

        // Une fois publiée, la nouvelle version n'est pas renvoyée.
        assert_eq!(
            actualiser_simple(&serveur, espace.path(), "v2\n").unwrap(),
            Actualisation::Inchangee
        );
        assert_eq!(serveur.recues().len(), 2);
    }

    #[test]
    fn un_titre_change_suffit_a_mettre_le_lien_a_jour() {
        let serveur = github();
        let espace = espace();
        publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v1\n").unwrap();
        let client = serveur.client();
        let issue = actualiser(
            || Ok(Some(client)),
            espace.path(),
            "projets/Plan.md",
            "Plan B",
            "v1\n",
            &[],
            &BTreeSet::new(),
            "d",
        )
        .unwrap();
        assert_eq!(issue, Actualisation::Publiee);
    }

    #[test]
    fn un_lien_cree_avant_les_empreintes_est_republie_une_fois() {
        let serveur = github();
        let espace = espace();
        publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v1\n").unwrap();
        let mut registre = charger(espace.path()).unwrap();
        registre.get_mut("projets/Plan.md").unwrap().empreinte = None;
        enregistrer(espace.path(), &registre).unwrap();
        assert!(!fs::read_to_string(espace.path().join(REGISTRE))
            .unwrap()
            .contains("empreinte"));

        assert_eq!(
            actualiser_simple(&serveur, espace.path(), "v1\n").unwrap(),
            Actualisation::Publiee
        );
        assert_eq!(
            actualiser_simple(&serveur, espace.path(), "v1\n").unwrap(),
            Actualisation::Inchangee
        );
    }

    #[test]
    fn la_mise_a_jour_automatique_ne_cree_jamais_de_lien() {
        let serveur = github();
        let espace = espace();
        // Note jamais partagée.
        assert_eq!(
            actualiser_simple(&serveur, espace.path(), "v1\n").unwrap(),
            Actualisation::NonPartagee
        );
        assert!(serveur.recues().is_empty());

        // Gist supprimé sur GitHub : pas de nouveau lien, et le registre garde l'ancien.
        let publie =
            publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v1\n").unwrap();
        serveur
            .client()
            .appeler("DELETE", "/gists/abc1", None)
            .unwrap();
        assert_eq!(
            actualiser_simple(&serveur, espace.path(), "v2\n").unwrap(),
            Actualisation::Disparue
        );
        assert!(serveur
            .recues()
            .iter()
            .all(|r| r.methode != "POST" || r.corps.contains("v1")));
        assert_eq!(
            de(espace.path(), "projets/Plan.md").unwrap(),
            Some(publie.partage)
        );
    }

    #[test]
    fn la_mise_a_jour_automatique_retient_un_secret_et_se_passe_de_token() {
        let serveur = github();
        let espace = espace();
        publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v1\n").unwrap();

        let secret = format!("cle : ghp_{}\n", "a1B2c3D4e5".repeat(4));
        let erreur = actualiser_simple(&serveur, espace.path(), &secret).unwrap_err();
        assert!(erreur.to_string().contains("secret"), "{erreur}");

        let issue = actualiser(
            || Ok(None),
            espace.path(),
            "projets/Plan.md",
            "Plan",
            "v2\n",
            &[],
            &BTreeSet::new(),
            "d",
        )
        .unwrap();
        assert_eq!(issue, Actualisation::SansToken);

        // Refus de GitHub : l'erreur remonte, l'empreinte ne bouge pas, le prochain essai renvoie.
        let refus = Serveur::lancer(|_| (500, "", String::new()));
        assert!(actualiser_simple(&refus, espace.path(), "v2\n").is_err());
        assert_eq!(
            actualiser_simple(&serveur, espace.path(), "v2\n").unwrap(),
            Actualisation::Publiee
        );
        assert_eq!(serveur.recues().len(), 2);
    }

    // --- Images ---

    fn git_essai(dossier: &Path, args: &[&str]) -> String {
        let sortie = Command::new("git")
            .current_dir(dossier)
            .args([
                "-c",
                "user.name=Essai",
                "-c",
                "user.email=essai@localhost",
                "-c",
                "init.defaultBranch=main",
            ])
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert!(
            sortie.status.success(),
            "git {args:?} : {}",
            String::from_utf8_lossy(&sortie.stderr)
        );
        String::from_utf8_lossy(&sortie.stdout).into_owned()
    }

    /// Dépôt Git du gist `id`, comme GitHub en tient un : déjà un commit, avec la note.
    fn depot_du_gist(serveur: &Serveur, id: &str) -> PathBuf {
        let nu = serveur.dossier.path().join(format!("{id}.git"));
        let travail = serveur.dossier.path().join(format!("{id}-travail"));
        fs::create_dir_all(&travail).unwrap();
        git_essai(&travail, &["init", "-q"]);
        fs::write(travail.join("Plan.md"), "provisoire\n").unwrap();
        git_essai(&travail, &["add", "--all"]);
        git_essai(&travail, &["commit", "-q", "-m", "gist"]);
        git_essai(
            serveur.dossier.path(),
            &[
                "clone",
                "-q",
                "--bare",
                travail.to_str().unwrap(),
                nu.to_str().unwrap(),
            ],
        );
        nu
    }

    fn fichiers_du_gist(depot: &Path) -> Vec<String> {
        git_essai(depot, &["ls-tree", "--name-only", "HEAD"])
            .lines()
            .map(str::to_string)
            .collect()
    }

    fn avec_images(espace: &Path, images: &[(&str, &[u8])]) -> Vec<Image> {
        fs::create_dir_all(espace.join("assets")).unwrap();
        let chemins: Vec<String> = images
            .iter()
            .map(|(nom, octets)| {
                fs::write(espace.join("assets").join(nom), octets).unwrap();
                format!("assets/{nom}")
            })
            .collect();
        lire_images(espace, &chemins).unwrap()
    }

    fn publier_images(
        serveur: &Serveur,
        racine: &Path,
        contenu: &str,
        images: &[Image],
    ) -> Resultat<Publication> {
        publier(
            &serveur.client(),
            racine,
            "projets/Plan.md",
            "Plan",
            contenu,
            images,
            &BTreeSet::new(),
            "2026-12-10 09:00",
        )
    }

    fn methodes(serveur: &Serveur) -> Vec<String> {
        serveur
            .recues()
            .iter()
            .map(|r| format!("{} {}", r.methode, r.chemin))
            .collect()
    }

    fn tries(mut noms: Vec<String>) -> Vec<String> {
        noms.sort();
        noms
    }

    #[test]
    fn les_images_partent_dans_un_gist_a_part_et_la_note_les_cite() {
        let serveur = github();
        // Le premier gist créé porte les images, le second la note.
        let depot = depot_du_gist(&serveur, "abc1");
        let espace = espace();
        // Octets quelconques, dont des nuls : une image n'est pas du texte.
        let images = avec_images(
            espace.path(),
            &[
                ("Capture d'écran.PNG", b"\x89PNG\0\0\xff un"),
                ("b.jpg", b"deux"),
            ],
        );
        let contenu = "![un](carnet-image://0/) et ![deux](carnet-image://1/ \"titre\") puis ![un](carnet-image://0/)\n";
        let publication = publier_images(&serveur, espace.path(), contenu, &images).unwrap();
        assert!(publication.nouveau);
        let partage = publication.partage;
        assert_eq!(partage.url, "https://gist.github.com/quelquun/abc2");
        assert_eq!(partage.images_id.as_deref(), Some("abc1"));

        // Le nom dans le gist vient du contenu : il ne révèle pas le nom d'origine.
        assert_eq!(partage.images.len(), 2);
        assert!(partage
            .images
            .iter()
            .all(|n| n.starts_with("image-") && !n.contains("Capture")));
        let png = partage.images.iter().find(|n| n.ends_with(".png")).unwrap();
        let jpg = partage.images.iter().find(|n| n.ends_with(".jpg")).unwrap();

        // La note n'est créée qu'une fois, complète, et son gist ne contient qu'elle.
        assert_eq!(methodes(&serveur), ["POST /gists", "POST /gists"]);
        let recues = serveur.recues();
        let des_images: Value = serde_json::from_str(&recues[0].corps).unwrap();
        assert_eq!(des_images["public"], json!(false));
        assert!(!recues[0].corps.contains("![un]"));
        let de_la_note: Value = serde_json::from_str(&recues[1].corps).unwrap();
        let base = "https://gist.githubusercontent.com/quelquun/abc1/raw";
        assert_eq!(de_la_note["files"].as_object().unwrap().len(), 1);
        assert_eq!(
            de_la_note["files"]["Plan.md"]["content"],
            json!(format!(
                "![un]({base}/{png}) et ![deux]({base}/{jpg} \"titre\") puis ![un]({base}/{png})\n"
            ))
        );

        assert_eq!(
            tries(fichiers_du_gist(&depot)),
            tries(vec!["Plan.md".to_string(), jpg.clone(), png.clone()])
        );
        let pousse = Command::new("git")
            .current_dir(&depot)
            .args(["show", &format!("HEAD:{png}")])
            .output()
            .unwrap();
        assert_eq!(pousse.stdout, b"\x89PNG\0\0\xff un");
    }

    #[test]
    fn les_images_ne_sont_repoussees_que_si_elles_changent() {
        let serveur = github();
        let depot = depot_du_gist(&serveur, "abc1");
        let espace = espace();
        let images = avec_images(espace.path(), &[("a.png", b"un"), ("b.png", b"deux")]);
        let contenu = "![a](carnet-image://0/) ![b](carnet-image://1/)\n";
        publier_images(&serveur, espace.path(), contenu, &images).unwrap();
        let avant = git_essai(&depot, &["rev-parse", "HEAD"]);
        let actualise = |texte: &str, images: &[Image]| {
            let client = serveur.client();
            actualiser(
                || Ok(Some(client)),
                espace.path(),
                "projets/Plan.md",
                "Plan",
                texte,
                images,
                &BTreeSet::new(),
                "d",
            )
            .unwrap()
        };

        // Texte modifié, mêmes images : leur gist n'est pas touché.
        let plus = format!("{contenu}suite\n");
        assert_eq!(actualise(&plus, &images), Actualisation::Publiee);
        assert_eq!(git_essai(&depot, &["rev-parse", "HEAD"]), avant);
        assert_eq!(methodes(&serveur).last().unwrap(), "PATCH /gists/abc2");

        // Rien de changé : rien ne part.
        let n = serveur.recues().len();
        let issue = actualiser(
            || panic!("pas de token"),
            espace.path(),
            "projets/Plan.md",
            "Plan",
            &plus,
            &images,
            &BTreeSet::new(),
            "d",
        );
        assert_eq!(issue.unwrap(), Actualisation::Inchangee);
        assert_eq!(serveur.recues().len(), n);

        // Une image remplacée sous le même nom de fichier, l'autre retirée de la note.
        let images = avec_images(espace.path(), &[("a.png", b"un autre")]);
        assert_eq!(
            actualise("![a](carnet-image://0/)\n", &images),
            Actualisation::Publiee
        );
        let partage = de(espace.path(), "projets/Plan.md").unwrap().unwrap();
        assert_eq!(
            tries(fichiers_du_gist(&depot)),
            ["Plan.md".to_string(), partage.images[0].clone()]
        );
        assert_eq!(partage.images_id.as_deref(), Some("abc1"));

        // Plus aucune image : leur gist disparaît, la note reste.
        assert_eq!(actualise("sans image\n", &[]), Actualisation::Publiee);
        assert_eq!(methodes(&serveur).last().unwrap(), "DELETE /gists/abc1");
        let partage = de(espace.path(), "projets/Plan.md").unwrap().unwrap();
        assert!(
            partage.images.is_empty()
                && partage.images_id.is_none()
                && partage.images_url.is_none()
        );
        assert_eq!(partage.id, "abc2");
    }

    #[test]
    fn si_les_images_ne_partent_pas_rien_n_est_publie() {
        let serveur = github();
        let espace = espace();
        // Aucun dépôt pour le gist des images : le clone échoue.
        let images = avec_images(espace.path(), &[("a.png", b"un")]);
        let texte = "![a](carnet-image://0/)\n";
        let erreur = publier_images(&serveur, espace.path(), texte, &images).unwrap_err();
        assert!(erreur.to_string().contains("images"), "{erreur}");
        assert!(!erreur.to_string().contains(TOKEN));
        // Le gist des images, créé pour rien, est supprimé ; la note n'est jamais partie.
        assert_eq!(methodes(&serveur), ["POST /gists", "DELETE /gists/abc1"]);
        assert_eq!(de(espace.path(), "projets/Plan.md").unwrap(), None);

        // Sur un lien existant : l'erreur remonte, le texte ne part pas, la suite réessaie.
        publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v1\n").unwrap();
        let n = serveur.recues().len();
        let client = serveur.client();
        assert!(actualiser(
            || Ok(Some(client)),
            espace.path(),
            "projets/Plan.md",
            "Plan",
            texte,
            &images,
            &BTreeSet::new(),
            "d"
        )
        .is_err());
        assert!(
            methodes(&serveur)[n..]
                .iter()
                .all(|m| !m.starts_with("PATCH")),
            "{:?}",
            methodes(&serveur)
        );
        assert_eq!(
            de(espace.path(), "projets/Plan.md")
                .unwrap()
                .unwrap()
                .images_id,
            None
        );

        let depot = depot_du_gist(&serveur, "abc4");
        let client = serveur.client();
        let issue = actualiser(
            || Ok(Some(client)),
            espace.path(),
            "projets/Plan.md",
            "Plan",
            texte,
            &images,
            &BTreeSet::new(),
            "d",
        );
        assert_eq!(issue.unwrap(), Actualisation::Publiee);
        assert_eq!(fichiers_du_gist(&depot).len(), 2);
        assert_eq!(
            de(espace.path(), "projets/Plan.md")
                .unwrap()
                .unwrap()
                .images_id
                .as_deref(),
            Some("abc4")
        );
    }

    #[test]
    fn arreter_supprime_aussi_le_gist_des_images() {
        let serveur = github();
        depot_du_gist(&serveur, "abc1");
        let espace = espace();
        let images = avec_images(espace.path(), &[("a.png", b"un")]);
        publier_images(
            &serveur,
            espace.path(),
            "![a](carnet-image://0/)\n",
            &images,
        )
        .unwrap();
        arreter(&serveur.client(), espace.path(), "projets/Plan.md").unwrap();
        let faites = methodes(&serveur);
        assert_eq!(
            &faites[faites.len() - 2..],
            ["DELETE /gists/abc2", "DELETE /gists/abc1"]
        );
        assert_eq!(de(espace.path(), "projets/Plan.md").unwrap(), None);
    }

    #[test]
    fn un_gist_d_images_disparu_est_recree() {
        let serveur = github();
        depot_du_gist(&serveur, "abc1");
        let espace = espace();
        let images = avec_images(espace.path(), &[("a.png", b"un")]);
        publier_images(
            &serveur,
            espace.path(),
            "![a](carnet-image://0/)\n",
            &images,
        )
        .unwrap();
        serveur
            .client()
            .appeler("DELETE", "/gists/abc1", None)
            .unwrap();
        fs::remove_dir_all(serveur.dossier.path().join("abc1.git")).unwrap();

        let depot = depot_du_gist(&serveur, "abc3");
        let images = avec_images(espace.path(), &[("a.png", b"un autre")]);
        let client = serveur.client();
        let texte = "![a](carnet-image://0/)\n";
        let issue = actualiser(
            || Ok(Some(client)),
            espace.path(),
            "projets/Plan.md",
            "Plan",
            texte,
            &images,
            &BTreeSet::new(),
            "d",
        );
        assert_eq!(issue.unwrap(), Actualisation::Publiee);
        let partage = de(espace.path(), "projets/Plan.md").unwrap().unwrap();
        assert_eq!(
            (partage.id.as_str(), partage.images_id.as_deref()),
            ("abc2", Some("abc3"))
        );
        assert_eq!(fichiers_du_gist(&depot).len(), 2);
        assert!(serveur
            .recues()
            .last()
            .unwrap()
            .corps
            .contains("/quelquun/abc3/raw/image-"));
    }

    #[test]
    fn un_lien_qui_gardait_ses_images_a_cote_de_la_note_est_remis_en_ordre() {
        let serveur = github();
        let espace = espace();
        publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v1\n").unwrap();
        let images = avec_images(espace.path(), &[("a.png", b"un")]);
        // Comme l'écrivait la version précédente : images dans le gist de la note.
        let mut registre = charger(espace.path()).unwrap();
        registre.get_mut("projets/Plan.md").unwrap().images = noms(&images);
        enregistrer(espace.path(), &registre).unwrap();

        let depot = depot_du_gist(&serveur, "abc2");
        let client = serveur.client();
        let texte = "![a](carnet-image://0/)\n";
        let issue = actualiser(
            || Ok(Some(client)),
            espace.path(),
            "projets/Plan.md",
            "Plan",
            texte,
            &images,
            &BTreeSet::new(),
            "d",
        );
        assert_eq!(issue.unwrap(), Actualisation::Publiee);
        let corps: Value = serde_json::from_str(&serveur.recues().last().unwrap().corps).unwrap();
        // L'image quitte le gist de la note, qui la cite désormais dans l'autre.
        assert_eq!(corps["files"][noms(&images)[0].as_str()], Value::Null);
        assert!(corps["files"]["Plan.md"]["content"]
            .as_str()
            .unwrap()
            .contains("/quelquun/abc2/raw/image-"));
        assert_eq!(fichiers_du_gist(&depot).len(), 2);
    }

    #[test]
    fn un_gist_disparu_n_est_pas_recree_meme_avec_des_images() {
        let serveur = github();
        let espace = espace();
        publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v1\n").unwrap();
        serveur
            .client()
            .appeler("DELETE", "/gists/abc1", None)
            .unwrap();
        let images = avec_images(espace.path(), &[("a.png", b"un")]);
        depot_du_gist(&serveur, "abc2");
        let client = serveur.client();
        let texte = "![a](carnet-image://0/)\n";
        let issue = actualiser(
            || Ok(Some(client)),
            espace.path(),
            "projets/Plan.md",
            "Plan",
            texte,
            &images,
            &BTreeSet::new(),
            "d",
        );
        assert_eq!(issue.unwrap(), Actualisation::Disparue);
        // Le gist d'images préparé pour rien est supprimé, et la note n'est pas recréée.
        let faites = methodes(&serveur);
        assert_eq!(
            &faites[faites.len() - 3..],
            ["POST /gists", "PATCH /gists/abc1", "DELETE /gists/abc2"]
        );

        // À la main, un nouveau lien le remplace, images comprises.
        // Deux gists d'images sont créés : le premier pour l'ancien lien, qui se révèle disparu.
        depot_du_gist(&serveur, "abc3");
        let depot = depot_du_gist(&serveur, "abc4");
        let publication = publier_images(&serveur, espace.path(), texte, &images).unwrap();
        assert!(publication.nouveau && publication.remplace);
        assert_eq!(publication.partage.images_id.as_deref(), Some("abc4"));
        assert_eq!(fichiers_du_gist(&depot).len(), 2);
    }

    #[test]
    fn seules_de_vraies_images_de_l_espace_sont_jointes() {
        let espace = espace();
        fs::write(espace.path().join("secret.txt"), "x").unwrap();
        assert!(lire_images(espace.path(), &["secret.txt".to_string()]).is_err());
        fs::write(espace.path().join("vue.PNG"), "x").unwrap();
        assert!(image_partageable(espace.path(), "vue.PNG"));
        assert!(!image_partageable(espace.path(), "secret.txt"));
        assert!(!image_partageable(espace.path(), "absente.png"));
        assert!(!image_partageable(espace.path(), "../ailleurs.png"));
        assert!(!image_partageable(espace.path(), "projets"));
        assert!(lire_images(espace.path(), &["../ailleurs.png".to_string()]).is_err());
        assert!(lire_images(espace.path(), &["absente.png".to_string()]).is_err());
        let trop: Vec<String> = (0..=IMAGES_MAX).map(|n| format!("{n}.png")).collect();
        assert!(lire_images(espace.path(), &trop).is_err());
        // Deux fichiers identiques ne font qu'une image dans le gist.
        let images = avec_images(espace.path(), &[("a.png", b"meme"), ("b.png", b"meme")]);
        assert_eq!(noms(&images).len(), 1);
    }

    #[test]
    fn les_adresses_et_l_encodage_sont_justes() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(
            adresse_image("https://gist.github.com/qui/abc", "i.png"),
            "https://gist.githubusercontent.com/qui/abc/raw/i.png"
        );
        assert_eq!(
            adresse_image("https://gist.github.com/abc", "i.png"),
            "https://gist.github.com/abc/raw/i.png"
        );
        // La marque 1 n'est pas prise dans la marque 10.
        let images: Vec<Image> = (0..11)
            .map(|n| Image {
                nom: format!("image-{n}.png"),
                octets: Vec::new(),
            })
            .collect();
        let texte = avec_adresses(
            "carnet-image://1/ carnet-image://10/",
            "https://gist.github.com/q/a",
            &images,
        );
        assert!(
            texte.contains("/raw/image-1.png ") && texte.ends_with("/raw/image-10.png"),
            "{texte}"
        );
    }

    #[test]
    fn republier_met_a_jour_le_meme_lien() {
        let serveur = github();
        let espace = espace();
        let premier =
            publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v1\n").unwrap();
        let second = publier(
            &serveur.client(),
            espace.path(),
            "projets/Plan.md",
            "Plan",
            "v2\n",
            &[],
            &BTreeSet::new(),
            "2026-12-11 10:00",
        )
        .unwrap();
        assert!(!second.nouveau && !second.remplace);
        assert_eq!(second.partage.url, premier.partage.url);
        assert_eq!(second.partage.date, "2026-12-11 10:00");
        let recues = serveur.recues();
        assert_eq!(
            (recues[1].methode.as_str(), recues[1].chemin.as_str()),
            ("PATCH", "/gists/abc1")
        );
        let corps: Value = serde_json::from_str(&recues[1].corps).unwrap();
        assert_eq!(
            corps["files"]["Plan.md"],
            json!({ "filename": "Plan.md", "content": "v2\n" })
        );
        assert!(corps.get("public").is_none());
    }

    #[test]
    fn le_lien_suit_la_note_renommee_et_le_fichier_du_gist_aussi() {
        let serveur = github();
        let espace = espace();
        publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v1\n").unwrap();
        fs::rename(
            espace.path().join("projets/Plan.md"),
            espace.path().join("projets/Feuille de route.md"),
        )
        .unwrap();
        suivre(
            espace.path(),
            "projets/Plan.md",
            "projets/Feuille de route.md",
        )
        .unwrap();
        assert_eq!(de(espace.path(), "projets/Plan.md").unwrap(), None);

        // Puis le dossier entier change de nom.
        fs::rename(
            espace.path().join("projets"),
            espace.path().join("archives"),
        )
        .unwrap();
        suivre(espace.path(), "projets", "archives").unwrap();
        let chemin = "archives/Feuille de route.md";
        assert_eq!(de(espace.path(), chemin).unwrap().unwrap().id, "abc1");

        let suite = publier_simple(&serveur.client(), espace.path(), chemin, "v2\n").unwrap();
        assert!(!suite.nouveau);
        assert_eq!(suite.partage.fichier, "Feuille de route.md");
        let corps: Value = serde_json::from_str(&serveur.recues()[1].corps).unwrap();
        assert_eq!(
            corps["files"]["Plan.md"]["filename"],
            json!("Feuille de route.md")
        );
        // Un renommage sans rapport ne touche à rien.
        suivre(espace.path(), "archives/Feuille", "ailleurs").unwrap();
        assert!(de(espace.path(), chemin).unwrap().is_some());
    }

    #[test]
    fn un_gist_supprime_sur_github_est_remplace_par_un_nouveau_lien() {
        let serveur = github();
        let espace = espace();
        let premier =
            publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v1\n").unwrap();
        // Supprimé à la main sur GitHub.
        serveur
            .client()
            .appeler("DELETE", "/gists/abc1", None)
            .unwrap();
        let second =
            publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v2\n").unwrap();
        assert!(second.nouveau && second.remplace);
        assert_ne!(second.partage.url, premier.partage.url);
        assert_eq!(
            de(espace.path(), "projets/Plan.md").unwrap().unwrap().id,
            "abc2"
        );
    }

    #[test]
    fn arreter_supprime_le_gist_et_l_oublie() {
        let serveur = github();
        let espace = espace();
        publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v1\n").unwrap();
        arreter(&serveur.client(), espace.path(), "projets/Plan.md").unwrap();
        let recues = serveur.recues();
        assert_eq!(
            (recues[1].methode.as_str(), recues[1].chemin.as_str()),
            ("DELETE", "/gists/abc1")
        );
        assert_eq!(de(espace.path(), "projets/Plan.md").unwrap(), None);
        assert!(!espace.path().join(REGISTRE).exists());
        // Rien à arrêter : aucune requête.
        arreter(&serveur.client(), espace.path(), "projets/Plan.md").unwrap();
        assert_eq!(serveur.recues().len(), 2);
    }

    #[test]
    fn arreter_un_lien_deja_disparu_reussit_mais_un_refus_garde_le_lien() {
        let espace = espace();
        let serveur = github();
        publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v1\n").unwrap();
        // GitHub refuse la suppression : le lien reste connu, pour réessayer.
        let refus = Serveur::lancer(|_| (500, "", json!({ "message": "panne" }).to_string()));
        let erreur = arreter(&refus.client(), espace.path(), "projets/Plan.md")
            .unwrap_err()
            .to_string();
        assert!(
            erreur.contains("supprimer le lien") && erreur.contains("panne"),
            "{erreur}"
        );
        assert!(de(espace.path(), "projets/Plan.md").unwrap().is_some());
        // Déjà supprimé sur GitHub : c'est réglé.
        let absent = Serveur::lancer(|_| (404, "", String::new()));
        arreter(&absent.client(), espace.path(), "projets/Plan.md").unwrap();
        assert_eq!(de(espace.path(), "projets/Plan.md").unwrap(), None);
    }

    #[test]
    fn la_note_supprimee_reste_dans_la_liste_pour_arreter_son_lien() {
        let serveur = github();
        let espace = espace();
        publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v1\n").unwrap();
        assert!(lister(espace.path()).unwrap()[0].existe);
        fs::remove_file(espace.path().join("projets/Plan.md")).unwrap();
        let liste = lister(espace.path()).unwrap();
        assert_eq!(liste.len(), 1);
        assert!(!liste[0].existe);
        arreter(&serveur.client(), espace.path(), "projets/Plan.md").unwrap();
        assert!(lister(espace.path()).unwrap().is_empty());
    }

    #[test]
    fn les_refus_de_github_sont_expliques() {
        let espace = espace();
        let cas: [(u16, &'static str, &str); 5] = [
            (401, "", "faux, expiré ou révoqué"),
            (403, "", "droit « gist »"),
            (404, "", "droit « gist »"),
            (
                403,
                "X-RateLimit-Remaining: 0\r\n",
                "limite le nombre de requêtes",
            ),
            (422, "", "réponse 422 : Validation Failed"),
        ];
        for (code, entetes, attendu) in cas {
            let serveur = Serveur::lancer(move |_| {
                (
                    code,
                    entetes,
                    json!({ "message": "Validation Failed" }).to_string(),
                )
            });
            let erreur =
                publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v1\n")
                    .unwrap_err()
                    .to_string();
            assert!(erreur.contains(attendu), "{code} : {erreur}");
            assert!(!erreur.contains(TOKEN));
        }
        assert!(!espace.path().join(REGISTRE).exists());
    }

    #[test]
    fn une_reponse_inattendue_ne_cree_pas_de_lien() {
        let espace = espace();
        let reponses = [
            "pas du json".to_string(),
            json!({ "id": "abc", "html_url": "https://ailleurs.example/abc" }).to_string(),
            json!({ "id": "../x", "html_url": "https://gist.github.com/q/x" }).to_string(),
            json!({ "html_url": "https://gist.github.com/q/x" }).to_string(),
            String::new(),
        ];
        for reponse in reponses {
            let serveur = Serveur::lancer(move |_| (201, "", reponse.clone()));
            let erreur =
                publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v1\n")
                    .unwrap_err()
                    .to_string();
            assert!(erreur.contains("incompréhensible"), "{erreur}");
        }
        assert!(!espace.path().join(REGISTRE).exists());
    }

    #[test]
    fn sans_reseau_l_erreur_est_claire() {
        let espace = espace();
        // Un port où plus personne n'écoute.
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let client = Client {
            base: format!("http://127.0.0.1:{port}"),
            depots: String::new(),
            token: TOKEN.to_string(),
        };
        let erreur = publier_simple(&client, espace.path(), "projets/Plan.md", "v1\n")
            .unwrap_err()
            .to_string();
        assert!(erreur.contains("injoignable"), "{erreur}");
    }

    #[test]
    fn ce_qui_ne_doit_pas_partir_ne_part_pas() {
        let serveur = github();
        let espace = espace();
        let client = serveur.client();
        let racine = espace.path();
        let faux_secret = format!("cle = {}{}", "AKIA", "IOSFODNN7EXAMPLE");
        assert!(
            publier_simple(&client, racine, "projets/Plan.md", &faux_secret)
                .unwrap_err()
                .to_string()
                .contains("secret")
        );
        assert!(
            publier_simple(&client, racine, "projets/Plan.md", " \n\t\n")
                .unwrap_err()
                .to_string()
                .contains("vide")
        );
        let enorme = "a".repeat(TAILLE_MAX + 1);
        assert!(publier_simple(&client, racine, "projets/Plan.md", &enorme)
            .unwrap_err()
            .to_string()
            .contains("trop longue"));
        assert!(publier_simple(&client, racine, "projets/Absente.md", "x").is_err());
        assert!(publier_simple(&client, racine, "../ailleurs.md", "x").is_err());
        fs::write(racine.join("image.png"), "x").unwrap();
        assert!(publier_simple(&client, racine, "image.png", "x").is_err());
        assert!(publier_simple(&client, racine, "projets", "x").is_err());
        assert!(serveur.recues().is_empty());
    }

    #[test]
    fn un_secret_accepte_par_l_utilisateur_ne_bloque_pas() {
        let serveur = github();
        let espace = espace();
        let faux_secret = format!("cle = {}{}", "AKIA", "IOSFODNN7EXAMPLE");
        let trouve = crate::secrets::analyser("projets/Plan.md", &faux_secret, &BTreeSet::new());
        let ignores: BTreeSet<String> = trouve.into_iter().map(|t| t.empreinte).collect();
        assert!(!ignores.is_empty());
        publier(
            &serveur.client(),
            espace.path(),
            "projets/Plan.md",
            "Plan",
            &faux_secret,
            &[],
            &ignores,
            "d",
        )
        .unwrap();
    }

    #[test]
    fn un_registre_illisible_n_est_pas_ecrase() {
        let serveur = github();
        let espace = espace();
        fs::create_dir_all(espace.path().join(".carnet")).unwrap();
        fs::write(espace.path().join(REGISTRE), "<<<<<<< conflit").unwrap();
        assert!(
            publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v1\n").is_err()
        );
        assert!(arreter(&serveur.client(), espace.path(), "projets/Plan.md").is_err());
        assert!(suivre(espace.path(), "projets/Plan.md", "x.md").is_err());
        assert!(lister(espace.path()).is_err());
        assert_eq!(
            fs::read_to_string(espace.path().join(REGISTRE)).unwrap(),
            "<<<<<<< conflit"
        );
        assert!(serveur.recues().is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn si_le_registre_ne_peut_pas_etre_ecrit_le_gist_cree_est_supprime() {
        let serveur = github();
        let espace = espace();
        use std::os::unix::fs::PermissionsExt;
        // `.carnet` est en lecture seule : le registre ne peut pas y être écrit.
        let carnet = espace.path().join(".carnet");
        fs::create_dir(&carnet).unwrap();
        fs::set_permissions(&carnet, fs::Permissions::from_mode(0o555)).unwrap();
        let resultat = publier_simple(&serveur.client(), espace.path(), "projets/Plan.md", "v1\n");
        fs::set_permissions(&carnet, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(resultat.is_err());
        let recues = serveur.recues();
        assert_eq!(recues.len(), 2);
        assert_eq!(
            (recues[1].methode.as_str(), recues[1].chemin.as_str()),
            ("DELETE", "/gists/abc1")
        );
    }

    #[test]
    fn le_token_est_verifie_avec_ses_droits() {
        let bon = Serveur::lancer(|_| {
            (
                200,
                "X-OAuth-Scopes: repo, gist\r\n",
                json!({ "login": "quelquun" }).to_string(),
            )
        });
        assert_eq!(bon.client().verifier().unwrap(), "quelquun");
        assert_eq!(bon.recues()[0].chemin, "/user");
        // Token à droits fins : GitHub n'annonce pas ses droits, il est accepté.
        let fin = Serveur::lancer(|_| (200, "", json!({ "login": "quelquun" }).to_string()));
        assert!(fin.client().verifier().is_ok());
        let sans = Serveur::lancer(|_| {
            (
                200,
                "x-oauth-scopes: repo, read:org\r\n",
                json!({ "login": "q" }).to_string(),
            )
        });
        assert!(sans
            .client()
            .verifier()
            .unwrap_err()
            .to_string()
            .contains("droit « gist »"));
        let vide = Serveur::lancer(|_| {
            (
                200,
                "X-OAuth-Scopes: \r\n",
                json!({ "login": "q" }).to_string(),
            )
        });
        assert!(vide.client().verifier().is_err());
        let faux =
            Serveur::lancer(|_| (401, "", json!({ "message": "Bad credentials" }).to_string()));
        assert!(faux
            .client()
            .verifier()
            .unwrap_err()
            .to_string()
            .contains("refuse ce token"));
    }

    #[test]
    fn seul_un_vrai_token_est_accepte() {
        assert_eq!(token::valider(&format!("  {TOKEN}\n")).unwrap(), TOKEN);
        assert!(token::valider(&format!("github_pat_{}", "A1b2".repeat(20))).is_ok());
        for faux in [
            "",
            "court",
            "ghp_avec espace au milieu 0123456789",
            "ghp_guillemet\"0123456789012345",
            "ghp_saut\n-w autre 0123456789012",
            &"a".repeat(300),
        ] {
            assert!(token::valider(faux).is_err(), "{faux}");
        }
        assert!(Client::avec("pas un token").is_err());
    }

    #[test]
    fn le_token_va_dans_le_trousseau_et_en_sort() {
        let dossier = tempfile::tempdir().unwrap();
        let essai = Some(dossier.path());
        assert_eq!(token::lire_dans(essai).unwrap(), None);
        token::ecrire_dans(essai, &format!(" {TOKEN} ")).unwrap();
        assert_eq!(token::lire_dans(essai).unwrap().as_deref(), Some(TOKEN));
        assert!(token::ecrire_dans(essai, "n'importe quoi").is_err());
        assert_eq!(token::lire_dans(essai).unwrap().as_deref(), Some(TOKEN));
        token::supprimer_dans(essai).unwrap();
        assert_eq!(token::lire_dans(essai).unwrap(), None);
    }

    #[test]
    fn les_reponses_a_plusieurs_blocs_d_en_tetes_sont_lues() {
        let (entetes, corps) = decouper(
            "HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 201 Created\r\nX-A: b\r\n\r\n{\"id\":1}",
        );
        assert_eq!(entete(&entetes, "x-a"), Some("b"));
        assert_eq!(corps, "{\"id\":1}");
        assert_eq!(
            decouper("HTTP/2 204 \r\nserver: x\r\n\r\n"),
            ("HTTP/2 204 \r\nserver: x".to_string(), "")
        );
        assert_eq!(decouper("sans en-tête").1, "sans en-tête");
        // Un corps qui commence comme une ligne d'état n'existe pas en JSON ; un bloc sans fin ne boucle pas.
        assert_eq!(decouper("HTTP/1.1 200 OK\r\nX: y").1, "");
    }

    #[test]
    fn les_noms_de_fichier_du_gist_sont_acceptables() {
        assert_eq!(nom_de_fichier("a/b/Ma note.md"), "Ma note.md");
        assert_eq!(nom_de_fichier("gistfile1.md"), "note.md");
        assert_eq!(nom_de_fichier("GistFile2.txt"), "note.md");
        assert_eq!(nom_de_fichier(""), "note.md");
        assert_eq!(nom_de_fichier("dossier/"), "note.md");
        assert_eq!(nom_de_fichier("été \\ 日本.md"), "été - 日本.md");
    }

    #[test]
    fn les_valeurs_de_configuration_sont_citees() {
        assert_eq!(citer("a \"b\" \\n").unwrap(), "\"a \\\"b\\\" \\\\n\"");
        assert!(citer("ligne\nautre").is_err());
        assert!(citer("retour\rchariot").is_err());
    }

    #[test]
    fn le_fichier_temporaire_est_prive_et_disparait() {
        let chemin = {
            let fichier = Temporaire::creer(b"corps").unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                assert_eq!(
                    fs::metadata(&fichier.0).unwrap().permissions().mode() & 0o777,
                    0o600
                );
            }
            fichier.0.clone()
        };
        assert!(!chemin.exists());
    }

    #[test]
    fn aucun_fichier_temporaire_ne_reste_apres_un_appel() {
        let serveur = github();
        let espace = espace();
        publier_simple(
            &serveur.client(),
            espace.path(),
            "projets/Plan.md",
            "contenu-temoin-7f3a\n",
        )
        .unwrap();
        let prefixe = format!("carnet-partage-{}-", std::process::id());
        let restes: Vec<_> = fs::read_dir(std::env::temp_dir())
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with(&prefixe))
            .filter(|e| {
                fs::read_to_string(e.path()).is_ok_and(|t| t.contains("contenu-temoin-7f3a"))
            })
            .collect();
        assert!(restes.is_empty(), "{restes:?}");
    }
}
