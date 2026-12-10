//! Chiffrement d'un espace avec age, façon git-crypt : les notes restent en clair sur le disque,
//! et un filtre Git (clean/smudge) les chiffre dans le dépôt, donc sur GitHub.
//!
//! - La clé publique (destinataire) est dans `.carnet/chiffrement.json`, envoyé en clair.
//! - La clé secrète est dans le Trousseau macOS, rangée sous l'empreinte de la clé publique.
//! - Les clés sont celles d'age résistantes à l'ordinateur quantique (ML-KEM-768 et X25519) :
//!   ce qui est envoyé aujourd'hui doit rester illisible longtemps.
//! - Le filtre est ce même programme, lancé par Git avec l'argument `filtre`.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Stdio};
use std::sync::{LazyLock, Mutex, OnceLock};

use age::secrecy::ExposeSecret;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::erreur::{Erreur, Resultat};

pub const FICHIER: &str = ".carnet/chiffrement.json";
pub const ATTRIBUTS: &str = ".gitattributes";
/// Fichiers qui restent lisibles dans le dépôt : Git et Carnet en ont besoin avant toute clé.
pub const EN_CLAIR: [&str; 3] = [ATTRIBUTS, ".gitignore", FICHIER];
pub const BLOC_ATTRIBUTS: &str = "\
# Chiffrement Carnet : le contenu est chiffré dans le dépôt, les noms de fichiers restent visibles.
* filter=carnet diff=carnet merge=carnet
.gitattributes !filter !diff !merge
.gitignore !filter !diff !merge
.carnet/chiffrement.json !filter !diff !merge
";
/// Destinataire transmis par Carnet au filtre quand le fichier de réglage n'est pas encore sur le disque.
pub const VARIABLE_DESTINATAIRE: &str = "CARNET_DESTINATAIRE";
/// Pour les essais : dossier de fichiers qui remplace le Trousseau. Les clés y sont en clair.
pub const VARIABLE_TROUSSEAU: &str = "CARNET_TROUSSEAU_ESSAI";

const MAGIE: &[u8] = b"age-encryption.org/v1\n";
const SERVICE: &str = "app.carnet.chiffrement";

// --- Clés et chiffrement ---

pub fn est_chiffre(octets: &[u8]) -> bool {
    octets.starts_with(MAGIE)
}

fn identite(secret: &str) -> Resultat<age::pq::Identity> {
    secret.trim().parse().map_err(|_| {
        Erreur::message("clé de chiffrement invalide : elle commence par AGE-SECRET-KEY-PQ-1")
    })
}

fn destinataire_valide(texte: &str) -> Resultat<age::pq::Recipient> {
    texte
        .trim()
        .parse()
        .map_err(|_| Erreur::message("clé publique de chiffrement invalide"))
}

/// Nouvelle paire de clés : (secrète, publique).
pub fn generer() -> (String, String) {
    let identite = age::pq::Identity::generate();
    (
        identite.to_string().expose_secret().to_string(),
        identite.to_public().to_string(),
    )
}

/// Empreinte courte d'une clé publique : nom de la clé secrète dans le Trousseau.
pub fn empreinte(destinataire: &str) -> String {
    Sha256::digest(destinataire.trim().as_bytes())
        .iter()
        .take(16)
        .map(|o| format!("{o:02x}"))
        .collect()
}

pub fn public_de(secret: &str) -> Resultat<String> {
    Ok(identite(secret)?.to_public().to_string())
}

pub fn chiffrer(clair: &[u8], destinataire: &str) -> Resultat<Vec<u8>> {
    age::encrypt(&destinataire_valide(destinataire)?, clair)
        .map_err(|e| Erreur::message(format!("chiffrement impossible : {e}")))
}

pub fn dechiffrer(chiffre: &[u8], secret: &str) -> Resultat<Vec<u8>> {
    age::decrypt(&identite(secret)?, chiffre)
        .map_err(|e| Erreur::message(format!("déchiffrement impossible : {e}")))
}

/// Clé secrète contenue dans un texte collé ou un fichier d'export (les autres lignes sont ignorées).
pub fn extraire_cle(texte: &str) -> Option<String> {
    texte
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("AGE-SECRET-KEY-"))
        .map(str::to_string)
}

/// Fichier de sauvegarde de la clé, utilisable tel quel par l'outil `age` (`age -d -i`).
pub fn fichier_export(nom_espace: &str, destinataire: &str, secret: &str) -> String {
    format!(
        "# Clé de chiffrement Carnet de l'espace {nom_espace}\n\
         # Clé publique : {destinataire}\n\
         # Gardez ce fichier en lieu sûr : sans cette clé, la copie de vos notes sur GitHub est illisible.\n\
         {secret}\n"
    )
}

// --- Trousseau ---

pub mod trousseau {
    use super::*;

    fn dossier_essai() -> Option<PathBuf> {
        std::env::var_os(VARIABLE_TROUSSEAU)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    }

    /// Clé secrète rangée sous cette clé publique, si elle est dans le Trousseau.
    pub fn lire(destinataire: &str) -> Resultat<Option<String>> {
        destinataire_valide(destinataire)?;
        if let Some(dossier) = dossier_essai() {
            return Ok(fs::read_to_string(dossier.join(empreinte(destinataire)))
                .ok()
                .map(|s| s.trim().to_string()));
        }
        crate::systeme::coffre::lire(SERVICE, &empreinte(destinataire))
    }

    pub fn ecrire(destinataire: &str, secret: &str) -> Resultat<()> {
        let secret = secret.trim();
        if public_de(secret)? != destinataire {
            return Err(Erreur::message(
                "cette clé secrète ne correspond pas à la clé publique",
            ));
        }
        // La clé passe dans une ligne de commande lue par `security` : rien d'autre que des
        // lettres, des chiffres et des tirets ne doit s'y trouver.
        if !secret
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return Err(Erreur::message("clé de chiffrement au format inattendu"));
        }
        let compte = empreinte(destinataire);
        if let Some(dossier) = dossier_essai() {
            fs::create_dir_all(&dossier)?;
            fs::write(dossier.join(&compte), secret)?;
        } else {
            crate::systeme::coffre::ecrire(SERVICE, &compte, secret)?;
        }
        if lire(destinataire)?.as_deref() != Some(secret) {
            return Err(Erreur::message(format!(
                "la clé n'a pas pu être enregistrée dans le {}",
                crate::systeme::coffre::NOM
            )));
        }
        PRESENTES.lock().unwrap().insert(destinataire.to_string());
        Ok(())
    }

    pub fn supprimer(destinataire: &str) -> Resultat<()> {
        destinataire_valide(destinataire)?;
        PRESENTES.lock().unwrap().remove(destinataire);
        if let Some(dossier) = dossier_essai() {
            let _ = fs::remove_file(dossier.join(empreinte(destinataire)));
        } else {
            crate::systeme::coffre::supprimer(SERVICE, &empreinte(destinataire));
        }
        Ok(())
    }
}

/// Clés déjà vues dans le Trousseau : évite de l'interroger à chaque commande Git.
static PRESENTES: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Mutex::default);

pub fn cle_disponible(destinataire: &str) -> bool {
    if PRESENTES.lock().unwrap().contains(destinataire) {
        return true;
    }
    let presente = matches!(trousseau::lire(destinataire), Ok(Some(_)));
    if presente {
        PRESENTES.lock().unwrap().insert(destinataire.to_string());
    }
    presente
}

// --- Réglage de l'espace ---

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Reglage {
    pub version: u32,
    pub destinataire: String,
}

pub fn lire_reglage(texte: &str) -> Option<Reglage> {
    let reglage: Reglage = serde_json::from_str(texte).ok()?;
    destinataire_valide(&reglage.destinataire).ok()?;
    Some(reglage)
}

/// Réglage de chiffrement présent dans le dossier de l'espace.
pub fn reglage(racine: &Path) -> Option<Reglage> {
    lire_reglage(&fs::read_to_string(racine.join(FICHIER)).ok()?)
}

/// Destinataires appris du dépôt distant, avant que le réglage n'arrive sur le disque.
static ANNONCES: Mutex<Option<HashMap<PathBuf, String>>> = Mutex::new(None);

pub fn annoncer(racine: &Path, destinataire: &str) {
    ANNONCES
        .lock()
        .unwrap()
        .get_or_insert_with(HashMap::new)
        .insert(racine.to_path_buf(), destinataire.to_string());
}

pub fn destinataire(racine: &Path) -> Option<String> {
    reglage(racine).map(|r| r.destinataire).or_else(|| {
        ANNONCES
            .lock()
            .unwrap()
            .as_ref()
            .and_then(|a| a.get(racine).cloned())
    })
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Etat {
    /// Pas de chiffrement.
    #[default]
    Clair,
    /// Chiffré, clé présente dans le Trousseau.
    Actif,
    /// Chiffré, mais la clé manque sur ce Mac.
    Verrouille,
}

pub fn etat(racine: &Path) -> Etat {
    match destinataire(racine) {
        None => Etat::Clair,
        Some(d) if cle_disponible(&d) => Etat::Actif,
        Some(_) => Etat::Verrouille,
    }
}

// --- Branchement dans Git ---

static BINAIRE: OnceLock<PathBuf> = OnceLock::new();

/// Programme que Git lance comme filtre. Par défaut, l'application elle-même.
pub fn definir_binaire(chemin: PathBuf) {
    let _ = BINAIRE.set(chemin);
}

fn binaire() -> Option<PathBuf> {
    BINAIRE
        .get()
        .cloned()
        .or_else(|| std::env::current_exe().ok())
}

/// Réglages Git du filtre : (nom, valeur).
pub fn configuration() -> Vec<(&'static str, String)> {
    let Some(binaire) = binaire() else {
        return Vec::new();
    };
    let programme = format!(
        "'{}'",
        crate::systeme::pour_git(&binaire).replace('\'', "'\\''")
    );
    vec![
        (
            "filter.carnet.process",
            format!("{programme} filtre process"),
        ),
        (
            "filter.carnet.clean",
            format!("{programme} filtre clean %f"),
        ),
        (
            "filter.carnet.smudge",
            format!("{programme} filtre smudge %f"),
        ),
        ("filter.carnet.required", "true".to_string()),
        (
            "diff.carnet.textconv",
            format!("{programme} filtre textconv"),
        ),
        (
            "merge.carnet.name",
            "fusion des notes chiffrées".to_string(),
        ),
        (
            "merge.carnet.driver",
            format!("{programme} filtre fusion %O %A %B %P"),
        ),
    ]
}

/// Destinataire de l'espace si le filtre peut travailler (clé disponible), sinon `None` :
/// un espace verrouillé est alors manipulé tel quel, sans filtre.
pub fn destinataire_utilisable(racine: &Path) -> Option<String> {
    destinataire(racine).filter(|d| cle_disponible(d))
}

/// Remet en clair, sur place, les fichiers de l'espace restés chiffrés sur le disque (après un
/// clonage sans clé). Renvoie leurs chemins.
pub fn dechiffrer_sur_place(racine: &Path, secret: &str) -> Resultat<Vec<PathBuf>> {
    fn parcourir(dossier: &Path, secret: &str, faits: &mut Vec<PathBuf>) -> Resultat<()> {
        for entree in fs::read_dir(dossier)?.filter_map(Result::ok) {
            let chemin = entree.path();
            let Ok(genre) = entree.file_type() else {
                continue;
            };
            if genre.is_dir() {
                if entree.file_name() != ".git" {
                    parcourir(&chemin, secret, faits)?;
                }
            } else if genre.is_file() {
                let mut debut = [0u8; 22];
                let lu = fs::File::open(&chemin)
                    .and_then(|mut f| f.read(&mut debut))
                    .unwrap_or(0);
                if !est_chiffre(&debut[..lu]) {
                    continue;
                }
                if let Ok(clair) = dechiffrer(&fs::read(&chemin)?, secret) {
                    fs::write(&chemin, clair)?;
                    faits.push(chemin);
                }
            }
        }
        Ok(())
    }
    let mut faits = Vec::new();
    parcourir(racine, secret, &mut faits)?;
    Ok(faits)
}

// --- Filtre lancé par Git ---

pub mod filtre {
    use super::*;

    const TAILLE_PAQUET: usize = 65516;

    /// Version du fichier dans l'index, lue par un `git cat-file --batch` gardé ouvert.
    struct Lecteur {
        _enfant: Child,
        entree: ChildStdin,
        sortie: BufReader<ChildStdout>,
    }

    impl Lecteur {
        fn ouvrir() -> Option<Self> {
            let mut enfant = crate::systeme::commande("git")
                .args(["cat-file", "--batch"])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .ok()?;
            let entree = enfant.stdin.take()?;
            let sortie = BufReader::new(enfant.stdout.take()?);
            Some(Lecteur {
                _enfant: enfant,
                entree,
                sortie,
            })
        }

        /// Contenu d'un objet : `:chemin` pour la version de l'index, ou un identifiant.
        fn lire(&mut self, objet: &str) -> Option<Vec<u8>> {
            if objet.contains('\n') {
                return None;
            }
            writeln!(self.entree, "{objet}").ok()?;
            self.entree.flush().ok()?;
            let mut entete = String::new();
            self.sortie.read_line(&mut entete).ok()?;
            let mut champs = entete.trim_end().rsplitn(3, ' ');
            let taille: usize = champs.next()?.parse().ok()?; // « missing » n'est pas un nombre
            if champs.next()? != "blob" {
                return None;
            }
            let mut contenu = vec![0u8; taille + 1];
            self.sortie.read_exact(&mut contenu).ok()?;
            contenu.pop();
            Some(contenu)
        }
    }

    /// Mémoire locale du dépôt (`.git/carnet/chiffres`) : pour chaque contenu en clair déjà vu
    /// à un chemin, l'objet Git chiffré qui lui correspond. age ne donne jamais deux fois le
    /// même chiffré ; sans cette mémoire, Git croirait modifiée une note qui ne l'est pas.
    /// Elle ne contient que des empreintes, aucun contenu.
    struct Memoire {
        fichier: PathBuf,
        sha256: bool,
        connus: HashMap<String, String>,
    }

    impl Memoire {
        fn ouvrir() -> Option<Self> {
            let sortie = crate::systeme::commande("git")
                .args(["rev-parse", "--absolute-git-dir", "--show-object-format"])
                .stderr(Stdio::null())
                .output()
                .ok()?;
            if !sortie.status.success() {
                return None;
            }
            let texte = String::from_utf8_lossy(&sortie.stdout).into_owned();
            let mut lignes = texte.lines();
            let dossier = PathBuf::from(lignes.next()?).join("carnet");
            let sha256 = lignes.next()? == "sha256";
            fs::create_dir_all(&dossier).ok()?;
            let fichier = dossier.join("chiffres");
            let mut connus = HashMap::new();
            let mut lues = 0usize;
            for ligne in fs::read_to_string(&fichier).unwrap_or_default().lines() {
                lues += 1;
                if let Some((cle, objet)) = ligne.split_once(' ') {
                    connus.insert(cle.to_string(), objet.to_string());
                }
            }
            // Le fichier ne fait que s'allonger : il est réécrit quand il a trop de lignes périmées.
            if lues > 2 * connus.len() + 1000 {
                let contenu: String = connus
                    .iter()
                    .map(|(cle, objet)| format!("{cle} {objet}\n"))
                    .collect();
                let temporaire = dossier.join(format!("chiffres.{}", std::process::id()));
                if fs::write(&temporaire, contenu).is_ok() {
                    let _ = fs::rename(&temporaire, &fichier);
                }
            }
            Some(Memoire {
                fichier,
                sha256,
                connus,
            })
        }

        fn cle(destinataire: &str, chemin: &str, clair: &[u8]) -> String {
            let mut condense = Sha256::new();
            condense.update(destinataire.as_bytes());
            condense.update([0]);
            condense.update(chemin.as_bytes());
            condense.update([0]);
            condense.update(clair);
            hexa(&condense.finalize())
        }

        /// Identifiant que Git donne à ce contenu.
        fn objet(&self, contenu: &[u8]) -> String {
            let entete = format!("blob {}\0", contenu.len());
            if self.sha256 {
                hexa(
                    &Sha256::new()
                        .chain_update(&entete)
                        .chain_update(contenu)
                        .finalize(),
                )
            } else {
                hexa(
                    &sha1::Sha1::new()
                        .chain_update(&entete)
                        .chain_update(contenu)
                        .finalize(),
                )
            }
        }

        fn retenir(&mut self, cle: String, chiffre: &[u8]) {
            let objet = self.objet(chiffre);
            if self.connus.get(&cle) == Some(&objet) {
                return;
            }
            // Une ligne courte ajoutée d'un seul appel : plusieurs filtres peuvent écrire à la fois.
            if let Ok(mut f) = fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.fichier)
            {
                let _ = f.write_all(format!("{cle} {objet}\n").as_bytes());
            }
            self.connus.insert(cle, objet);
        }
    }

    fn hexa(octets: &[u8]) -> String {
        octets.iter().map(|o| format!("{o:02x}")).collect()
    }

    struct Contexte {
        destinataire: String,
        secret: Option<String>,
        lecteur: Option<Lecteur>,
        memoire: Option<Memoire>,
    }

    impl Contexte {
        fn nouveau() -> Resultat<Self> {
            let destinataire = std::env::var(VARIABLE_DESTINATAIRE)
                .ok()
                .filter(|d| !d.is_empty())
                .or_else(|| reglage(Path::new(".")).map(|r| r.destinataire))
                .ok_or_else(|| {
                    Erreur::message("espace sans réglage de chiffrement (.carnet/chiffrement.json)")
                })?;
            let secret = trousseau::lire(&destinataire)?;
            Ok(Contexte {
                destinataire,
                secret,
                lecteur: Lecteur::ouvrir(),
                memoire: Memoire::ouvrir(),
            })
        }

        fn secret(&self) -> Resultat<&str> {
            self.secret.as_deref().ok_or_else(|| {
                Erreur::message(format!(
                    "la clé de chiffrement de cet espace n'est pas dans le {} : importez-la dans Carnet",
                    crate::systeme::coffre::NOM
                ))
            })
        }

        /// Vers le dépôt : chiffre. Si ce contenu est déjà connu à ce chemin, son chiffré est
        /// repris tel quel, sans quoi Git verrait une modification à chaque passage. Le chiffré
        /// repris est toujours déchiffré et comparé avant de servir.
        fn nettoyer(&mut self, chemin: &str, clair: Vec<u8>) -> Resultat<Vec<u8>> {
            if est_chiffre(&clair) {
                return Ok(clair);
            }
            let cle = Memoire::cle(&self.destinataire, chemin, &clair);
            if let (Some(secret), Some(lecteur)) = (self.secret.as_deref(), self.lecteur.as_mut()) {
                // D'abord la mémoire, puis la version de l'index (dépôt récupéré sans la clé).
                let retenu = self
                    .memoire
                    .as_ref()
                    .and_then(|m| m.connus.get(&cle).cloned());
                for objet in retenu.into_iter().chain([format!(":{chemin}")]) {
                    let Some(ancien) = lecteur.lire(&objet) else {
                        continue;
                    };
                    if est_chiffre(&ancien) && dechiffrer(&ancien, secret).is_ok_and(|c| c == clair)
                    {
                        if let Some(memoire) = self.memoire.as_mut() {
                            memoire.retenir(cle, &ancien);
                        }
                        return Ok(ancien);
                    }
                }
            }
            let chiffre = chiffrer(&clair, &self.destinataire)?;
            if let Some(memoire) = self.memoire.as_mut() {
                memoire.retenir(cle, &chiffre);
            }
            Ok(chiffre)
        }

        /// Vers le disque : déchiffre. Un contenu qui n'est pas chiffré passe tel quel.
        fn salir(&mut self, chemin: &str, contenu: Vec<u8>) -> Resultat<Vec<u8>> {
            if !est_chiffre(&contenu) {
                return Ok(contenu);
            }
            let clair = dechiffrer(&contenu, self.secret()?)?;
            if let Some(memoire) = self.memoire.as_mut() {
                memoire.retenir(Memoire::cle(&self.destinataire, chemin, &clair), &contenu);
            }
            Ok(clair)
        }
    }

    // Protocole « long running filter process » de Git : paquets précédés de leur taille sur
    // quatre chiffres hexadécimaux, « 0000 » pour marquer la fin d'une liste.

    fn lire_paquet(entree: &mut impl Read) -> io::Result<Option<Vec<u8>>> {
        let mut taille = [0u8; 4];
        entree.read_exact(&mut taille)?;
        let invalide = || io::Error::new(io::ErrorKind::InvalidData, "paquet Git invalide");
        let n = usize::from_str_radix(std::str::from_utf8(&taille).map_err(|_| invalide())?, 16)
            .map_err(|_| invalide())?;
        if n == 0 {
            return Ok(None);
        }
        if n < 4 {
            return Err(invalide());
        }
        let mut donnees = vec![0u8; n - 4];
        entree.read_exact(&mut donnees)?;
        Ok(Some(donnees))
    }

    fn ecrire_paquet(sortie: &mut impl Write, donnees: &[u8]) -> io::Result<()> {
        write!(sortie, "{:04x}", donnees.len() + 4)?;
        sortie.write_all(donnees)
    }

    fn fin(sortie: &mut impl Write) -> io::Result<()> {
        sortie.write_all(b"0000")?;
        sortie.flush()
    }

    fn lire_lignes(entree: &mut impl Read) -> io::Result<Vec<String>> {
        let mut lignes = Vec::new();
        while let Some(paquet) = lire_paquet(entree)? {
            lignes.push(
                String::from_utf8_lossy(&paquet)
                    .trim_end_matches('\n')
                    .to_string(),
            );
        }
        Ok(lignes)
    }

    fn lire_contenu(entree: &mut impl Read) -> io::Result<Vec<u8>> {
        let mut contenu = Vec::new();
        while let Some(paquet) = lire_paquet(entree)? {
            contenu.extend_from_slice(&paquet);
        }
        Ok(contenu)
    }

    fn ecrire_contenu(sortie: &mut impl Write, contenu: &[u8]) -> io::Result<()> {
        for morceau in contenu.chunks(TAILLE_PAQUET) {
            ecrire_paquet(sortie, morceau)?;
        }
        fin(sortie)
    }

    /// Sert les demandes de Git jusqu'à la fermeture de l'entrée.
    pub fn servir(entree: &mut impl Read, sortie: &mut impl Write) -> Resultat<()> {
        let accueil = lire_lignes(entree)?;
        if accueil.first().map(String::as_str) != Some("git-filter-client")
            || !accueil.iter().any(|l| l == "version=2")
        {
            return Err(Erreur::message("dialogue de filtre Git inattendu"));
        }
        ecrire_paquet(sortie, b"git-filter-server\n")?;
        ecrire_paquet(sortie, b"version=2\n")?;
        fin(sortie)?;
        lire_lignes(entree)?; // capacités proposées par Git
        ecrire_paquet(sortie, b"capability=clean\n")?;
        ecrire_paquet(sortie, b"capability=smudge\n")?;
        fin(sortie)?;

        let mut contexte: Option<Contexte> = None;
        loop {
            let demande = match lire_lignes(entree) {
                Ok(lignes) => lignes,
                Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(()),
                Err(e) => return Err(e.into()),
            };
            let valeur = |cle: &str| {
                demande
                    .iter()
                    .find_map(|l| l.strip_prefix(cle).map(str::to_string))
            };
            let commande = valeur("command=").unwrap_or_default();
            let chemin = valeur("pathname=").unwrap_or_default();
            let contenu = lire_contenu(entree)?;
            let resultat = (|| -> Resultat<Vec<u8>> {
                if contexte.is_none() {
                    contexte = Some(Contexte::nouveau()?);
                }
                let contexte = contexte.as_mut().expect("contexte créé");
                match commande.as_str() {
                    "clean" => contexte.nettoyer(&chemin, contenu),
                    "smudge" => contexte.salir(&chemin, contenu),
                    autre => Err(Erreur::message(format!(
                        "commande de filtre inconnue : {autre}"
                    ))),
                }
            })();
            match resultat {
                Ok(octets) => {
                    ecrire_paquet(sortie, b"status=success\n")?;
                    fin(sortie)?;
                    ecrire_contenu(sortie, &octets)?;
                    fin(sortie)?; // pas de changement d'état après le contenu
                }
                Err(e) => {
                    eprintln!("carnet : {chemin} : {e}");
                    ecrire_paquet(sortie, b"status=error\n")?;
                    fin(sortie)?;
                }
            }
        }
    }

    fn une_fois(mode: &str, argument: Option<&str>) -> Resultat<()> {
        let mut entree = Vec::new();
        let sortie = match mode {
            "clean" => {
                io::stdin().lock().read_to_end(&mut entree)?;
                Contexte::nouveau()?.nettoyer(argument.unwrap_or(""), entree)?
            }
            "smudge" => {
                io::stdin().lock().read_to_end(&mut entree)?;
                Contexte::nouveau()?.salir(argument.unwrap_or(""), entree)?
            }
            // Pour `git diff` et `git log -p` dans un terminal : montre le texte en clair.
            "textconv" => {
                let contenu =
                    fs::read(argument.ok_or_else(|| Erreur::message("fichier manquant"))?)?;
                if est_chiffre(&contenu) {
                    dechiffrer(&contenu, Contexte::nouveau()?.secret()?)?
                } else {
                    contenu
                }
            }
            autre => return Err(Erreur::message(format!("mode de filtre inconnu : {autre}"))),
        };
        let mut stdout = io::stdout().lock();
        stdout.write_all(&sortie)?;
        stdout.flush()?;
        Ok(())
    }

    /// Pilote de fusion : Git donne trois versions chiffrées d'un fichier (l'ancêtre commun et
    /// les deux côtés). Elles sont déchiffrées, fusionnées ligne à ligne, et le résultat rechiffré
    /// remplace la deuxième. En cas de conflit, rien n'est écrit et Git garde les deux versions.
    fn fusionner(arguments: &[String]) -> Resultat<bool> {
        let [ancetre, notre, leur, chemin] = arguments else {
            return Err(Erreur::message("fusion : arguments inattendus"));
        };
        let mut contexte = Contexte::nouveau()?;
        let secret = contexte.secret()?.to_string();
        let clair = |fichier: &String| -> Resultat<Vec<u8>> {
            let contenu = fs::read(fichier)?;
            if est_chiffre(&contenu) {
                dechiffrer(&contenu, &secret)
            } else {
                Ok(contenu)
            }
        };
        let versions = [clair(notre)?, clair(ancetre)?, clair(leur)?];

        // Les versions en clair ne quittent pas un dossier temporaire réservé à l'utilisateur.
        let horloge = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dossier =
            std::env::temp_dir().join(format!("carnet-fusion-{}-{horloge}", std::process::id()));
        {
            crate::systeme::creer_dossier_prive(&dossier)?;
        }
        let fusion = (|| -> Resultat<Option<Vec<u8>>> {
            let mut fichiers = Vec::new();
            for (nom, contenu) in ["notre", "ancetre", "leur"].iter().zip(&versions) {
                let fichier = dossier.join(nom);
                fs::write(&fichier, contenu)?;
                fichiers.push(fichier);
            }
            let sortie = crate::systeme::commande("git")
                .args(["merge-file", "-p", "--"])
                .args(&fichiers)
                .stderr(Stdio::null())
                .output()?;
            Ok((sortie.status.code() == Some(0)).then_some(sortie.stdout))
        })();
        let _ = fs::remove_dir_all(&dossier);
        match fusion? {
            Some(resultat) => {
                fs::write(notre, contexte.nettoyer(chemin, resultat)?)?;
                Ok(true)
            }
            None => Ok(false),
        }
    }

    /// Si le programme est lancé par Git comme filtre (`carnet filtre ...`), fait ce travail et
    /// renvoie le code de sortie. Sinon `None` : l'application démarre normalement.
    pub fn lancer_si_demande() -> Option<i32> {
        let arguments: Vec<String> = std::env::args().collect();
        if arguments.get(1).map(String::as_str) != Some("filtre") {
            return None;
        }
        let mode = arguments.get(2).map(String::as_str).unwrap_or("");
        let resultat = if mode == "process" {
            servir(
                &mut io::stdin().lock(),
                &mut io::BufWriter::new(io::stdout().lock()),
            )
        } else if mode == "fusion" {
            // Code 1 : conflit, à régler dans Carnet.
            match fusionner(&arguments[3..]) {
                Ok(true) => Ok(()),
                Ok(false) => return Some(1),
                Err(e) => Err(e),
            }
        } else {
            une_fois(mode, arguments.get(3).map(String::as_str))
        };
        Some(match resultat {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("carnet : {e}");
                1
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chiffre_et_dechiffre_avec_une_paire_de_cles() {
        let (secret, public) = generer();
        // Préfixe recomposé ici, pour que les analyseurs de dépôt ne le prennent pas pour une clé.
        let prefixe = ["AGE", "SECRET", "KEY", "PQ", "1"].join("-");
        assert!(secret.starts_with(&prefixe) && public.starts_with("age1pq1"));
        assert_eq!(empreinte(&public).len(), 32);
        assert_eq!(public_de(&secret).unwrap(), public);
        let chiffre = chiffrer("note secrète\n".as_bytes(), &public).unwrap();
        assert!(est_chiffre(&chiffre));
        assert!(!chiffre.windows(6).any(|f| f == b"secret"));
        assert_eq!(
            dechiffrer(&chiffre, &secret).unwrap(),
            "note secrète\n".as_bytes()
        );
        // Un fichier vide donne tout de même un fichier chiffré.
        assert!(est_chiffre(&chiffrer(b"", &public).unwrap()));
    }

    #[test]
    fn refuse_une_autre_cle_et_les_cles_mal_formees() {
        let (_, public) = generer();
        let (autre, _) = generer();
        let chiffre = chiffrer(b"x", &public).unwrap();
        assert!(dechiffrer(&chiffre, &autre).is_err());
        assert!(dechiffrer(&chiffre, "pas une clé").is_err());
        assert!(chiffrer(b"x", "age1faux").is_err());
        assert!(public_de(&format!(
            "{}; rm -rf",
            ["AGE", "SECRET", "KEY", "PQ", "1"].join("-")
        ))
        .is_err());
    }

    #[test]
    fn retrouve_la_cle_dans_un_fichier_d_export() {
        let (secret, public) = generer();
        let fichier = fichier_export("Pro", &public, &secret);
        assert_eq!(extraire_cle(&fichier), Some(secret.clone()));
        assert_eq!(extraire_cle(&format!("  {secret}  \n")), Some(secret));
        assert_eq!(extraire_cle("# rien d'utile\n"), None);
        assert!(!fichier.contains('\u{2014}'));
    }

    #[test]
    fn lit_le_reglage_et_ecarte_un_destinataire_invalide() {
        let (_, public) = generer();
        let texte = format!(r#"{{"version":1,"destinataire":"{public}"}}"#);
        assert_eq!(
            lire_reglage(&texte),
            Some(Reglage {
                version: 1,
                destinataire: public
            })
        );
        assert_eq!(
            lire_reglage(r#"{"version":1,"destinataire":"n'importe quoi"}"#),
            None
        );
        assert_eq!(lire_reglage("pas du json"), None);
    }

    #[test]
    fn dechiffre_sur_place_les_seuls_fichiers_chiffres() {
        let (secret, public) = generer();
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("Projets/assets")).unwrap();
        fs::create_dir_all(d.path().join(".git")).unwrap();
        fs::write(
            d.path().join("Projets/a.md"),
            chiffrer(b"alpha", &public).unwrap(),
        )
        .unwrap();
        fs::write(
            d.path().join("Projets/assets/i.png"),
            chiffrer(&[0, 159, 146, 150], &public).unwrap(),
        )
        .unwrap();
        fs::write(d.path().join("clair.md"), "déjà lisible").unwrap();
        let dans_git = chiffrer(b"objet", &public).unwrap();
        fs::write(d.path().join(".git/x"), &dans_git).unwrap();
        assert_eq!(dechiffrer_sur_place(d.path(), &secret).unwrap().len(), 2);
        assert_eq!(fs::read(d.path().join("Projets/a.md")).unwrap(), b"alpha");
        assert_eq!(
            fs::read(d.path().join("Projets/assets/i.png")).unwrap(),
            [0, 159, 146, 150]
        );
        assert_eq!(
            fs::read_to_string(d.path().join("clair.md")).unwrap(),
            "déjà lisible"
        );
        assert_eq!(fs::read(d.path().join(".git/x")).unwrap(), dans_git);
        // Avec une autre clé, rien n'est touché.
        let (autre, _) = generer();
        fs::write(d.path().join("b.md"), chiffrer(b"beta", &public).unwrap()).unwrap();
        assert!(dechiffrer_sur_place(d.path(), &autre).unwrap().is_empty());
    }

    #[test]
    fn le_filtre_refuse_un_dialogue_inconnu() {
        let mut sortie = Vec::new();
        assert!(filtre::servir(&mut &b"0014autre-client\n0000"[..], &mut sortie).is_err());
    }
}
