//! Synchronisation Git d'un espace, par le binaire `git` du système : l'agent SSH, la
//! configuration de l'utilisateur et, plus tard, les filtres de chiffrement s'appliquent tels quels.
//!
//! Lors d'un rebase, Git appelle « ours » la version du dépôt distant et « theirs » le commit
//! local rejoué. Ce module parle de version distante et de version locale.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::chiffrement;
use crate::erreur::{Erreur, Resultat};
use crate::fichiers;
use crate::secrets::{self, Trouvaille};

struct Sortie {
    ok: bool,
    stdout: Vec<u8>,
    stderr: String,
}

impl Sortie {
    fn texte(&self) -> String {
        String::from_utf8_lossy(&self.stdout).trim().to_string()
    }
}

/// Vrai si la configuration du dépôt parle d'un filtre ou d'un pilote « carnet ».
fn filtre_configure(racine: &Path) -> bool {
    // Un `.git` qui n'est pas un simple dossier renvoie ailleurs : dans le doute, oui.
    let git = dossier_git(racine);
    git.exists() && std::fs::read(git.join("config")).map_or(true, |t| String::from_utf8_lossy(&t).to_lowercase().contains("carnet"))
}

fn commande(racine: &Path, args: &[&str]) -> Command {
    let mut c = crate::systeme::commande("git");
    c.current_dir(racine)
        // Noms de fichiers accentués tels quels, messages en anglais stable pour les reconnaître.
        .args(["-c", "core.quotepath=false"])
        // Les notes gardent leurs fins de ligne : Git pour Windows les convertirait, et abîmerait
        // au passage les fichiers chiffrés.
        .args(["-c", "core.autocrlf=false"])
        // Rien de ce qu'un dossier reçu apporte dans son `.git` n'est lancé : ni hook, ni
        // surveillant de fichiers.
        .args(["-c", "core.hooksPath=/dev/null", "-c", "core.fsmonitor=false"])
        // Git entre le moins possible dans les dépôts imbriqués, qui ont leur propre configuration.
        .args(["-c", "submodule.recurse=false", "-c", "diff.ignoreSubmodules=dirty"]);
    // Espace chiffré dont la clé est disponible : le filtre de chiffrement est branché sur chaque
    // commande. Sans clé, Git manipule les fichiers chiffrés tels quels.
    let destinataire = chiffrement::destinataire_utilisable(racine);
    // Un `.git` reçu peut aussi porter un faux filtre « carnet » : les vrais réglages le remplacent.
    if destinataire.is_some() || filtre_configure(racine) {
        for (nom, valeur) in chiffrement::configuration() {
            c.arg("-c").arg(format!("{nom}={valeur}"));
        }
    }
    if let Some(destinataire) = destinataire {
        c.env(chiffrement::VARIABLE_DESTINATAIRE, destinataire);
    }
    c.args(args)
        .env("LC_ALL", "C")
        // Jamais de question posée dans un terminal invisible : mieux vaut un échec clair.
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0")
        // Les chemins de notes sont pris à la lettre, jamais comme des motifs.
        .env("GIT_LITERAL_PATHSPECS", "1")
        // Seuls les transports attendus : jamais `ext::`, qui lancerait une commande, même si un
        // dépôt reçu le demandait.
        .env("GIT_ALLOW_PROTOCOL", "https:ssh:file")
        .stdin(Stdio::null());
    // Git ne remonte jamais vers un dépôt qui engloberait le dossier de l'espace.
    if let Some(parent) = racine.canonicalize().ok().as_deref().and_then(Path::parent) {
        c.env("GIT_CEILING_DIRECTORIES", parent);
    }
    if std::env::var_os("GIT_SSH_COMMAND").is_none() {
        c.env("GIT_SSH_COMMAND", crate::systeme::commande_ssh());
    }
    if cfg!(test) {
        // Les tests ne dépendent pas de la configuration Git de la machine.
        c.env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_CONFIG_NOSYSTEM", "1");
    }
    c
}

/// Réglages d'un dépôt (clés en minuscules, hors noms propres) qui lancent un programme, ou qui
/// font lire ou écrire Git ailleurs que dans le dossier de l'espace.
static REGLAGE_REFUSE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?s)^(?:filter\..*\.(?:clean|smudge|process)|diff\.external|diff\..*\.(?:command|textconv)|merge\..*\.driver",
        r"|gpg\.(?:.*\.)?program|gpg\.ssh\.defaultkeycommand|hook\..*",
        r"|core\.(?:askpass|gitproxy|alternaterefscommand|worktree)",
        r"|remote\..*\.(?:uploadpack|receivepack|vcs)|url\..*",
        // Le token partirait vers un serveur mal identifié, ou un fichier serait écrit n'importe où.
        r"|http\.(?:.*\.)?(?:sslverify|sslcainfo|sslcapath|cookiefile|savecookies)",
        r"|include\.path|includeif\..*|extensions\.worktreeconfig)$",
    ))
    .unwrap()
});

static ASSISTANT_SIMPLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9_-]*$").unwrap());

fn reglage_dangereux(racine: &Path, cle: &str, valeur: &str) -> bool {
    // Les réglages du filtre de Carnet sont remplacés à chaque commande par les siens.
    if chiffrement::configuration().iter().any(|(nom, _)| *nom == cle) {
        return false;
    }
    if cle.starts_with("credential.") && cle.ends_with(".helper") || cle == "credential.helper" {
        // « osxkeychain » désigne un assistant installé ; « !commande » ou un chemin, n'importe quoi.
        return !ASSISTANT_SIMPLE.is_match(valeur);
    }
    if cle.starts_with("remote.") && (cle.ends_with(".url") || cle.ends_with(".pushurl")) {
        return distant_dans_l_espace(racine, valeur);
    }
    REGLAGE_REFUSE.is_match(cle)
}

/// Un dépôt distant rangé dans l'espace lui-même apporterait ses propres hooks, que Git lancerait
/// à l'envoi. Une adresse relative désigne forcément un dossier voisin de l'espace.
fn distant_dans_l_espace(racine: &Path, url: &str) -> bool {
    if valider_url(url).is_err() {
        return true;
    }
    let chemin = match url.trim().strip_prefix("file://") {
        // Git décode l'adresse, et lit « file://a/b » comme le chemin « //a/b ».
        Some(reste) => {
            let reste = percent_encoding::percent_decode_str(reste).decode_utf8_lossy().into_owned();
            let lecteur = reste.trim_start_matches('/');
            PathBuf::from(if cfg!(windows) && lecteur.as_bytes().get(1) == Some(&b':') { lecteur.to_string() } else { format!("/{reste}") })
        }
        None => PathBuf::from(url.trim()),
    };
    match (chemin.canonicalize(), racine.canonicalize()) {
        (Ok(chemin), Ok(racine)) => chemin.starts_with(racine),
        _ => false,
    }
}

/// La configuration d'un dépôt peut faire lancer un programme par Git. Un clonage ne la transporte
/// pas, mais un dossier reçu avec son `.git` (archive, disque partagé) oui : elle est donc relue
/// avant chaque commande. Les hooks et `core.fsmonitor`, eux, sont coupés dans `commande`.
fn verifier_configuration(racine: &Path) -> Resultat<()> {
    verifier_un_depot(racine, false)?;
    for imbrique in depots_imbriques(racine)? {
        verifier_un_depot(&imbrique, true)?;
    }
    Ok(())
}

/// Dépôts rangés dans celui-ci et suivis par lui, à toute profondeur. Git y entre pour savoir
/// s'ils ont changé, et suit alors leur configuration.
fn depots_imbriques(racine: &Path) -> Resultat<Vec<PathBuf>> {
    const MODE_DEPOT: &[u8] = &0o160000u32.to_be_bytes();
    let mut trouves = Vec::new();
    let mut a_voir = vec![racine.to_path_buf()];
    while let Some(depot) = a_voir.pop() {
        // L'index est d'abord parcouru tel quel : presque aucun espace n'a de dépôt imbriqué, et
        // lancer git chaque fois doublerait la durée d'une synchronisation. « link » : index en deux fichiers.
        let contient = |octets: &[u8], motif: &[u8]| octets.windows(4).any(|f| f == motif);
        if dossier_git(&depot).is_dir()
            && std::fs::read(dossier_git(&depot).join("index")).map_or(true, |i| !contient(&i, MODE_DEPOT) && !contient(&i, b"link"))
        {
            continue;
        }
        let sortie = commande(&depot, &["ls-files", "--stage", "-z"])
            .output()
            .map_err(|e| Erreur::message(format!("impossible de lancer git : {e}")))?;
        for ligne in sortie.stdout.split(|o| *o == 0).filter(|l| l.starts_with(b"160000 ")) {
            let ligne = String::from_utf8_lossy(ligne);
            let Some((_, chemin)) = ligne.split_once('\t') else { continue };
            let imbrique = depot.join(chemin);
            if est_depot(&imbrique) && !trouves.contains(&imbrique) {
                trouves.push(imbrique.clone());
                a_voir.push(imbrique);
            }
        }
    }
    Ok(trouves)
}

fn verifier_un_depot(racine: &Path, imbrique: bool) -> Resultat<()> {
    // Cette lecture ne lance rien. Elle échoue hors d'un dépôt : il n'y a alors rien à vérifier.
    let sortie = commande(racine, &["config", "--local", "--no-includes", "--list", "-z"])
        .output()
        .map_err(|e| Erreur::message(format!("impossible de lancer git : {e}")))?;
    if !sortie.status.success() {
        return Ok(());
    }
    for reglage in String::from_utf8_lossy(&sortie.stdout).split('\0').filter(|r| !r.is_empty()) {
        let (cle, valeur) = reglage.split_once('\n').unwrap_or((reglage, ""));
        // Ce que `commande` neutralise dans l'espace ne l'est pas sûrement dans un dépôt imbriqué.
        let herite = imbrique && (cle.contains(".carnet.") || cle == "core.fsmonitor" || cle == "core.hookspath");
        if herite || reglage_dangereux(racine, cle, valeur) {
            return Err(Erreur::message(format!(
                "la configuration Git de cet espace contient un réglage qui peut lancer un programme ou sortir du dossier ({cle}) : Carnet n'utilise pas ce dépôt. Si ce réglage est le vôtre, déplacez-le dans votre configuration Git personnelle"
            )));
        }
    }
    Ok(())
}

fn git(racine: &Path, args: &[&str]) -> Resultat<Sortie> {
    verifier_configuration(racine)?;
    let sortie = commande(racine, args)
        .output()
        .map_err(|e| Erreur::message(format!("impossible de lancer git : {e}")))?;
    Ok(Sortie {
        ok: sortie.status.success(),
        stdout: sortie.stdout,
        stderr: String::from_utf8_lossy(&sortie.stderr).trim().to_string(),
    })
}

/// Lance git et renvoie sa sortie, ou une erreur lisible s'il échoue.
fn git_ok(racine: &Path, args: &[&str]) -> Resultat<String> {
    let sortie = git(racine, args)?;
    if sortie.ok {
        Ok(sortie.texte())
    } else {
        Err(Erreur::message(expliquer(&sortie.stderr)))
    }
}

/// Traduit les échecs les plus courants ; sinon garde la fin du message de git.
fn expliquer(stderr: &str) -> String {
    let bas = stderr.to_lowercase();
    let connu = [
        ("permission denied (publickey", "accès refusé par le serveur : la clé SSH n'est pas acceptée ou l'agent SSH est vide"),
        ("could not resolve host", "serveur du dépôt injoignable (réseau ou nom d'hôte)"),
        ("could not read username", "authentification requise : ajoutez un token GitHub pour ce dépôt"),
        ("authentication failed", "authentification refusée : le token GitHub est absent, expiré ou sans droit sur ce dépôt"),
        ("repository not found", "dépôt distant introuvable, ou accès refusé"),
        ("connection timed out", "le serveur du dépôt ne répond pas"),
        ("operation timed out", "le serveur du dépôt ne répond pas"),
        ("host key verification failed", "clé d'hôte SSH inconnue : connectez-vous une fois au serveur depuis un terminal"),
        ("non-fast-forward", "le dépôt distant a changé pendant l'envoi : relancez la synchronisation"),
        ("fetch first", "le dépôt distant a changé pendant l'envoi : relancez la synchronisation"),
        (
            "index.lock",
            "un verrou Git est resté dans l'espace : une autre opération Git est en cours ou s'est interrompue. Si rien d'autre ne tourne, supprimez le fichier .git/index.lock de l'espace",
        ),
        ("no space left on device", "le disque est plein : rien n'a été enregistré dans l'historique"),
        ("gh001", "GitHub refuse un fichier de plus de 100 Mo : retirez-le de l'espace"),
        ("exceeds github's file size limit", "GitHub refuse un fichier de plus de 100 Mo : retirez-le de l'espace"),
        ("protected branch", "la branche du dépôt distant est protégée : l'envoi direct est refusé"),
        ("the requested url returned error: 403", "envoi refusé : le token GitHub n'a pas le droit d'écrire dans ce dépôt"),
        ("ssl certificate problem", "certificat du serveur refusé : vérifiez le réseau (proxy d'entreprise ?)"),
        ("unrelated histories", "le dépôt distant et l'espace n'ont pas d'historique commun"),
    ];
    for (motif, message) in connu {
        if bas.contains(motif) {
            return message.to_string();
        }
    }
    let lignes: Vec<&str> = stderr.lines().filter(|l| !l.trim().is_empty()).collect();
    let fin = lignes[lignes.len().saturating_sub(3)..].join(" ");
    if fin.is_empty() { "git a échoué sans message".to_string() } else { format!("git : {fin}") }
}

static URL_ADMISE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:https://|ssh://|file://|/|[A-Za-z]:[\\/]|[A-Za-z0-9_.-]+@[A-Za-z0-9.-]+:)[^\s]+$").unwrap());

/// Refuse les adresses qui pourraient être prises pour une option ou un transport exotique.
pub fn valider_url(url: &str) -> Resultat<&str> {
    let url = url.trim();
    if url.starts_with('-') || !URL_ADMISE.is_match(url) {
        return Err(Erreur::message(
            "adresse de dépôt non reconnue : attendu https://..., ssh://... ou git@serveur:chemin",
        ));
    }
    Ok(url)
}

/// Refuse une adresse qui contient un mot de passe ou un token : elle serait écrite en clair dans
/// la configuration de Git et dans celle de Carnet.
fn sans_secret(url: &str) -> Resultat<&str> {
    static SECRET: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^[a-z]+://(?:[^/@\s]*:[^/@\s]+|gh[pousr]_[^/@\s]*|github_pat_[^/@\s]*)@").unwrap());
    if SECRET.is_match(url) {
        return Err(Erreur::message(
            "cette adresse contient un mot de passe ou un token : retirez-le de l'adresse et donnez-le dans le champ prévu",
        ));
    }
    Ok(url)
}

// --- État ---

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct EtatSynchro {
    pub depot: bool,
    pub distant: Option<String>,
    /// Fichiers modifiés, ajoutés ou supprimés depuis le dernier commit.
    pub modifications: usize,
    /// Commits locaux absents du dépôt distant.
    pub a_envoyer: usize,
    pub conflit: bool,
    pub chiffrement: chiffrement::Etat,
}

pub fn est_depot(racine: &Path) -> bool {
    racine.join(".git").exists()
}

fn dossier_git(racine: &Path) -> PathBuf {
    racine.join(".git")
}

fn rebase_en_cours(racine: &Path) -> bool {
    dossier_git(racine).join("rebase-merge").exists() || dossier_git(racine).join("rebase-apply").exists()
}

fn a_des_commits(racine: &Path) -> Resultat<bool> {
    Ok(git(racine, &["rev-parse", "--verify", "-q", "HEAD"])?.ok)
}

fn branche(racine: &Path) -> Resultat<String> {
    let sortie = git(racine, &["symbolic-ref", "--short", "-q", "HEAD"])?;
    Ok(if sortie.ok && !sortie.texte().is_empty() { sortie.texte() } else { "main".to_string() })
}

fn ref_distante(racine: &Path, branche: &str) -> Resultat<bool> {
    Ok(git(racine, &["rev-parse", "--verify", "-q", &format!("refs/remotes/origin/{branche}")])?.ok)
}

pub fn distant(racine: &Path) -> Resultat<Option<String>> {
    let sortie = git(racine, &["remote", "get-url", "origin"])?;
    Ok((sortie.ok && !sortie.texte().is_empty()).then(|| sortie.texte()))
}

fn liste_z(sortie: &Sortie) -> Vec<String> {
    sortie
        .stdout
        .split(|o| *o == 0)
        .filter(|morceau| !morceau.is_empty())
        .map(|morceau| String::from_utf8_lossy(morceau).into_owned())
        .collect()
}

fn fichiers_en_conflit(racine: &Path) -> Resultat<Vec<String>> {
    Ok(liste_z(&git(racine, &["diff", "--name-only", "--diff-filter=U", "-z"])?))
}

pub fn etat(racine: &Path) -> Resultat<EtatSynchro> {
    if !est_depot(racine) {
        return Ok(EtatSynchro::default());
    }
    let distant = distant(racine)?;
    let modifications = liste_z(&git(racine, &["status", "--porcelain", "-z", "--untracked-files=all"])?).len();
    let branche = branche(racine)?;
    let a_envoyer = if distant.is_none() || !a_des_commits(racine)? {
        0
    } else {
        let plage =
            if ref_distante(racine, &branche)? { format!("origin/{branche}..HEAD") } else { "HEAD".to_string() };
        git_ok(racine, &["rev-list", "--count", &plage])?.parse().unwrap_or(0)
    };
    Ok(EtatSynchro {
        depot: true,
        distant,
        modifications,
        a_envoyer,
        conflit: rebase_en_cours(racine) || !fichiers_en_conflit(racine)?.is_empty(),
        chiffrement: chiffrement::etat(racine),
    })
}

// --- Dépôt et dépôt distant ---

/// Les identifiants https sont lus et rangés dans le coffre du système.
static ASSISTANT: LazyLock<String> = LazyLock::new(|| crate::systeme::assistant_git(chiffrement::binaire().as_deref()));

/// Vrai si le dossier, sans être lui-même un dépôt, se trouve dans le dépôt d'un autre projet.
fn dans_un_autre_depot(racine: &Path) -> bool {
    !est_depot(racine)
        && crate::systeme::commande("git")
            .current_dir(racine)
            .args(["rev-parse", "--is-inside-work-tree"])
            .stdin(Stdio::null())
            .output()
            .is_ok_and(|s| s.status.success() && String::from_utf8_lossy(&s.stdout).trim() == "true")
}

/// Où un espace vit dans Git : son dépôt, et son dossier dans ce dépôt.
#[derive(Debug, Clone, PartialEq)]
pub struct Depot {
    pub racine: PathBuf,
    /// Dossier de l'espace dans le dépôt, sans barre finale ; vide si l'espace est le dépôt.
    pub prefixe: String,
}

impl Depot {
    fn profondeur(&self) -> usize {
        self.prefixe.split('/').filter(|p| !p.is_empty()).count()
    }

    /// Chemin dans le dépôt d'un chemin donné par rapport à l'espace.
    pub fn entrant(&self, chemin: &str) -> String {
        if self.prefixe.is_empty() {
            return chemin.to_string();
        }
        match chemin.strip_prefix(&"../".repeat(self.profondeur())) {
            Some(reste) => reste.to_string(),
            None => format!("{}/{chemin}", self.prefixe),
        }
    }

    /// Chemin par rapport à l'espace d'un chemin du dépôt. Un fichier d'un espace voisin
    /// commence par `../`.
    pub fn sortant(&self, chemin: &str) -> String {
        if self.prefixe.is_empty() {
            return chemin.to_string();
        }
        match chemin.strip_prefix(&format!("{}/", self.prefixe)) {
            Some(reste) => reste.to_string(),
            None => format!("{}{chemin}", "../".repeat(self.profondeur())),
        }
    }
}

/// Dépôt qui porte un espace. Plusieurs espaces peuvent partager un dépôt : chacun est alors un
/// dossier d'un dépôt Carnet, reconnu à son dossier `.carnet`. Le dépôt d'un autre projet n'est
/// jamais adopté.
pub fn depot_de(racine: &Path) -> Depot {
    let seul = || Depot { racine: racine.to_path_buf(), prefixe: String::new() };
    if est_depot(racine) {
        return seul();
    }
    let Ok(sortie) =
        crate::systeme::commande("git").current_dir(racine).args(["rev-parse", "--show-toplevel"]).stdin(Stdio::null()).output()
    else {
        return seul();
    };
    if !sortie.status.success() {
        return seul();
    }
    let sommet = PathBuf::from(String::from_utf8_lossy(&sortie.stdout).trim_end_matches('\n'));
    let (Ok(sommet), Ok(ici)) = (sommet.canonicalize(), racine.canonicalize()) else {
        return seul();
    };
    match ici.strip_prefix(&sommet).ok().map(|_| crate::fichiers::relatif(&sommet, &ici)) {
        Some(prefixe) if !prefixe.is_empty() && sommet.join(".carnet").is_dir() => Depot { racine: sommet, prefixe },
        _ => seul(),
    }
}

pub fn initialiser(racine: &Path) -> Resultat<()> {
    if est_depot(racine) {
        return Ok(());
    }
    if dans_un_autre_depot(racine) {
        return Err(Erreur::message(
            "ce dossier fait partie du dépôt Git d'un autre projet : Carnet ne le synchronise pas",
        ));
    }
    git_ok(racine, &["init", "-q", "-b", "main"])?;
    Ok(())
}

/// Clone `url` dans `destination`, qui doit être absente ou vide.
pub fn cloner(url: &str, destination: &Path) -> Resultat<()> {
    let url = sans_secret(valider_url(url)?)?;
    let parent = destination.parent().ok_or_else(|| Erreur::message("dossier de destination invalide"))?;
    std::fs::create_dir_all(parent)?;
    let cible = destination.to_string_lossy();
    git_ok(parent, &["-c", &ASSISTANT, "clone", "-q", "--", url, &cible])?;
    // Dépôt chiffré dont la clé est déjà dans le Trousseau : les notes sont remises en clair.
    if let Some(reglage) = chiffrement::reglage(destination) {
        if let Ok(Some(secret)) = chiffrement::trousseau::lire(&reglage.destinataire) {
            mettre_en_clair(destination, &secret)?;
        }
    }
    Ok(())
}

pub fn definir_distant(racine: &Path, url: Option<&str>) -> Resultat<()> {
    initialiser(racine)?;
    let existe = distant(racine)?.is_some();
    match url.map(str::trim).filter(|u| !u.is_empty()) {
        Some(url) => {
            let url = sans_secret(valider_url(url)?)?;
            git_ok(racine, &["remote", if existe { "set-url" } else { "add" }, "origin", url])?;
        }
        None if existe => {
            git_ok(racine, &["remote", "remove", "origin"])?;
        }
        None => {}
    }
    Ok(())
}

fn hote_https(url: &str) -> Resultat<&str> {
    url.strip_prefix("https://")
        .and_then(|reste| reste.split('/').next())
        .map(|h| h.rsplit('@').next().unwrap_or(h))
        .filter(|h| !h.is_empty())
        .ok_or_else(|| Erreur::message("un token ne sert que pour une adresse https://"))
}

fn identifiants(racine: &Path, assistant: &str, action: &str, entree: &str) -> Resultat<Sortie> {
    verifier_configuration(racine)?;
    let mut enfant = commande(racine, &["-c", assistant, "credential", action])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Erreur::message(format!("impossible de lancer git : {e}")))?;
    enfant.stdin.take().expect("entrée de git").write_all(entree.as_bytes())?;
    let sortie = enfant.wait_with_output()?;
    Ok(Sortie {
        ok: sortie.status.success(),
        stdout: sortie.stdout,
        stderr: String::from_utf8_lossy(&sortie.stderr).trim().to_string(),
    })
}

/// Confie un token au coffre du système par l'assistant d'identification de git.
/// Le token passe par l'entrée standard, jamais par la ligne de commande ni par un fichier.
pub fn enregistrer_token(racine: &Path, url: &str, token: &str) -> Resultat<()> {
    enregistrer_token_avec(racine, url, token, &ASSISTANT)
}

fn enregistrer_token_avec(racine: &Path, url: &str, token: &str, assistant: &str) -> Resultat<()> {
    let hote = hote_https(url)?;
    let token = token.trim();
    if token.is_empty() || token.contains(char::is_whitespace) {
        return Err(Erreur::message("token invalide"));
    }
    let demande = format!("protocol=https\nhost={hote}\n");
    let depot = identifiants(
        racine,
        assistant,
        "approve",
        &format!("{demande}username=x-access-token\npassword={token}\n\n"),
    )?;
    if !depot.ok {
        return Err(Erreur::message(expliquer(&depot.stderr)));
    }
    // Relecture : un assistant absent échoue en silence, autant le savoir tout de suite.
    let relu = identifiants(racine, assistant, "fill", &format!("{demande}\n"))?;
    let conserve = relu.ok && relu.texte().lines().any(|l| l.strip_prefix("password=") == Some(token));
    if !conserve {
        return Err(Erreur::message(format!("le {} n'a pas conservé le token", crate::systeme::coffre::NOM)));
    }
    Ok(())
}

// --- Commit ---

/// Identité de secours quand git n'en connaît aucune, pour que le commit reste possible.
fn identite(racine: &Path) -> Resultat<Vec<&'static str>> {
    let connue = git(racine, &["config", "user.name"])?.ok && git(racine, &["config", "user.email"])?.ok;
    Ok(if connue { vec![] } else { vec!["-c", "user.name=Carnet", "-c", "user.email=carnet@localhost"] })
}

fn avec_identite<'a>(racine: &Path, args: &[&'a str]) -> Resultat<Vec<&'a str>> {
    let mut complet: Vec<&str> = identite(racine)?;
    complet.extend_from_slice(args);
    Ok(complet)
}

const TAILLE_MAX_ANALYSE: u64 = 2 * 1024 * 1024;

/// Secrets présents dans les fichiers ajoutés ou modifiés de l'index.
fn secrets_indexes(racine: &Path) -> Resultat<Vec<Trouvaille>> {
    let ignores = secrets::charger_ignores(racine);
    let mut trouvailles = Vec::new();
    for chemin in liste_z(&git(racine, &["diff", "--cached", "--name-only", "--diff-filter=AM", "-z"])?) {
        if chemin == secrets::FICHIER_IGNORES {
            continue;
        }
        let fichier = racine.join(&chemin);
        let lisible = std::fs::metadata(&fichier).map(|m| m.is_file() && m.len() <= TAILLE_MAX_ANALYSE);
        if !lisible.unwrap_or(false) {
            continue;
        }
        // Les fichiers binaires (images) ne sont pas du texte valide et sont laissés de côté.
        if let Ok(texte) = std::fs::read_to_string(&fichier) {
            trouvailles.extend(secrets::analyser(&chemin, &texte, &ignores));
        }
    }
    Ok(trouvailles)
}

#[derive(Debug, PartialEq)]
pub enum Commit {
    Rien,
    Fait,
    Bloque(Vec<Trouvaille>),
}

/// Enregistre toutes les modifications dans un commit, sauf si un secret est détecté.
pub fn committer(racine: &Path, message: &str) -> Resultat<Commit> {
    git_ok(racine, &["add", "-A"])?;
    // Sans conversion en clair : une note vide chiffrée par une ancienne version et la même note
    // laissée vide se liraient pareil, et le remplacement ne serait jamais enregistré.
    if git(racine, &["diff", "--cached", "--quiet", "--no-textconv"])?.ok {
        return Ok(Commit::Rien);
    }
    let trouvailles = secrets_indexes(racine)?;
    if !trouvailles.is_empty() {
        // Rien ne reste préparé : le prochain essai repartira des fichiers du disque.
        if a_des_commits(racine)? {
            git(racine, &["reset", "-q"])?;
        } else {
            git(racine, &["rm", "-r", "-q", "--cached", "."])?;
        }
        return Ok(Commit::Bloque(trouvailles));
    }
    git_ok(racine, &avec_identite(racine, &["commit", "-q", "-m", message])?)?;
    Ok(Commit::Fait)
}

// --- Synchronisation ---

#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum Issue {
    /// Rien à faire, ou tout a été envoyé et reçu.
    AJour,
    /// Pas de dépôt distant : les modifications sont enregistrées dans le dépôt local.
    Local,
    Conflit,
    Secrets,
    /// Espace chiffré dont la clé manque sur ce Mac : rien n'est récupéré ni envoyé.
    Verrouille,
}

/// Verrou d'un dépôt entre programmes : l'application et une commande `carnet sync` lancée par
/// un script ne mènent jamais deux opérations Git de front dans le même dépôt. L'appel attend
/// son tour ; le verrou tombe avec la valeur renvoyée. Le fichier verrouillé est rangé dans le
/// dossier de configuration, sous l'empreinte du chemin : il existe avant même le dépôt, que
/// deux synchronisations lancées ensemble créeraient sinon chacune de leur côté.
pub fn verrouiller(racine: &Path) -> Option<std::fs::File> {
    use sha2::{Digest, Sha256};
    let reelle = racine.canonicalize().unwrap_or_else(|_| racine.to_path_buf());
    let empreinte: String =
        Sha256::digest(reelle.to_string_lossy().as_bytes()).iter().take(16).map(|octet| format!("{octet:02x}")).collect();
    let dossier = crate::config::dossier_config().ok()?.join("verrous");
    std::fs::create_dir_all(&dossier).ok()?;
    let fichier =
        std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(dossier.join(empreinte)).ok()?;
    fichier.lock().ok()?;
    Some(fichier)
}

/// Message du commit automatique d'une synchronisation.
pub fn message_du_moment() -> String {
    format!("notes: mise à jour du {}", chrono::Local::now().format("%Y-%m-%d %H:%M"))
}

impl Depot {
    /// Bilan d'une synchronisation, avec des chemins donnés par rapport à l'espace.
    pub fn situer(&self, mut bilan: Bilan) -> Bilan {
        for secret in &mut bilan.secrets {
            secret.chemin = self.sortant(&secret.chemin);
        }
        bilan
    }
}

#[derive(Serialize, Debug)]
pub struct Bilan {
    pub issue: Issue,
    pub secrets: Vec<Trouvaille>,
    pub etat: EtatSynchro,
}

fn bilan(racine: &Path, issue: Issue, secrets: Vec<Trouvaille>) -> Resultat<Bilan> {
    Ok(Bilan { issue, secrets, etat: etat(racine)? })
}

fn pousser(racine: &Path) -> Resultat<()> {
    if distant(racine)?.is_none() || !a_des_commits(racine)? {
        return Ok(());
    }
    let branche = branche(racine)?;
    if ref_distante(racine, &branche)? {
        garder_le_chiffrement(racine, &format!("origin/{branche}"), "HEAD")?;
    }
    if chiffrement::destinataire(racine).is_some() {
        garantir_chiffrement(racine, &branche)?;
    }
    git_ok(racine, &["-c", &ASSISTANT, "push", "-q", "-u", "origin", &branche])?;
    Ok(())
}

/// Rejoue les commits locaux sur `cible`. Renvoie `false` si un conflit arrête le rebase.
fn rebaser(racine: &Path, cible: &str) -> Resultat<bool> {
    let rebase = git(racine, &avec_identite(racine, &["rebase", "-q", "--autostash", cible])?)?;
    if rebase.ok {
        Ok(true)
    } else if rebase_en_cours(racine) {
        Ok(false)
    } else {
        Err(Erreur::message(expliquer(&rebase.stderr)))
    }
}

/// Remplace les commits locaux non envoyés par un seul, de même contenu.
fn regrouper(racine: &Path, cible: &str, message: &str) -> Resultat<()> {
    let base = git(racine, &["merge-base", "HEAD", cible])?;
    let parent = base.texte();
    let mut args = vec!["commit-tree", "HEAD^{tree}", "-m", message];
    if base.ok {
        args.extend(["-p", &parent]);
    }
    let commit = git_ok(racine, &avec_identite(racine, &args)?)?;
    git_ok(racine, &["reset", "-q", "--soft", &commit])?;
    Ok(())
}

/// Crée, s'il manque, le dossier qui contient ce fichier du dépôt.
fn creer_dossier_de(racine: &Path, chemin: &str) -> Resultat<()> {
    chemin.rsplit_once('/').map_or(Ok(()), |(dossier, _)| fichiers::creer_dossiers(racine, dossier))
}

/// Pendant un conflit, le disque garde la version de ce Mac, sans marqueurs de conflit :
/// les notes restent lisibles et modifiables en attendant le choix.
fn poser_versions_locales(racine: &Path) -> Resultat<()> {
    for chemin in fichiers_en_conflit(racine)? {
        // Un lien symbolique en conflit est laissé tel que Git l'a posé.
        let Ok(fichier) = fichiers::resoudre(racine, &chemin) else { continue };
        if fichier.is_symlink() {
            continue;
        }
        match version(racine, ETAGE_LOCAL, &chemin)? {
            Some(octets) => {
                creer_dossier_de(racine, &chemin)?;
                fichiers::ecrire_octets(racine, &chemin, &octets)?;
            }
            None => {
                let _ = std::fs::remove_file(fichier);
            }
        }
    }
    Ok(())
}

/// Commit des modifications locales, récupération du dépôt distant (rebase), puis envoi.
/// `message` est le message du commit automatique.
pub fn synchroniser(racine: &Path, message: &str) -> Resultat<Bilan> {
    initialiser(racine)?;
    if chiffrement::etat(racine) == chiffrement::Etat::Verrouille {
        return bilan(racine, Issue::Verrouille, vec![]);
    }
    if rebase_en_cours(racine) {
        return bilan(racine, Issue::Conflit, vec![]);
    }
    if let Commit::Bloque(trouvailles) = committer(racine, message)? {
        return bilan(racine, Issue::Secrets, trouvailles);
    }
    if distant(racine)?.is_none() {
        return bilan(racine, Issue::Local, vec![]);
    }

    git_ok(racine, &["-c", &ASSISTANT, "fetch", "-q", "origin"])?;
    let branche = branche(racine)?;
    if ref_distante(racine, &branche)? {
        let cible = format!("origin/{branche}");
        // L'espace a été chiffré depuis un autre poste : il faut sa clé avant de récupérer.
        if chiffrement::reglage(racine).is_none() {
            if let Some(destinataire) = destinataire_distant(racine, &branche) {
                chiffrement::annoncer(racine, &destinataire);
                if !chiffrement::cle_disponible(&destinataire) {
                    return bilan(racine, Issue::Verrouille, vec![]);
                }
            }
        }
        if !a_des_commits(racine)? {
            git_ok(racine, &["reset", "-q", "--hard", &cible])?;
        } else {
            let commun = git(racine, &["merge-base", "HEAD", &cible])?;
            if commun.ok {
                garder_le_chiffrement(racine, &commun.texte(), &cible)?;
            }
            // Un commit fait hors de Carnet sans le filtre est rechiffré avant d'aller plus loin.
            if chiffrement::destinataire(racine).is_some() {
                garantir_chiffrement(racine, &branche)?;
            }
            let locaux: usize = git_ok(racine, &["rev-list", "--count", &format!("{cible}..HEAD")])?.parse().unwrap_or(0);
            let mut abouti = rebaser(racine, &cible)?;
            if !abouti && locaux > 1 {
                // Plusieurs commits en attente : ils sont regroupés pour que le conflit oppose
                // le dernier état de ce Mac au dépôt distant, en une seule question.
                git_ok(racine, &["rebase", "--abort"])?;
                regrouper(racine, &cible, message)?;
                abouti = rebaser(racine, &cible)?;
            }
            if !abouti {
                poser_versions_locales(racine)?;
                return bilan(racine, Issue::Conflit, vec![]);
            }
        }
    }
    if chiffrement::reglage(racine).is_some() {
        configurer_filtre(racine)?;
    }
    pousser(racine)?;
    bilan(racine, Issue::AJour, vec![])
}

// --- Chiffrement ---

fn git_avec_entree(racine: &Path, args: &[&str], entree: Vec<u8>) -> Resultat<Sortie> {
    verifier_configuration(racine)?;
    let lancement = |e: std::io::Error| Erreur::message(format!("impossible de lancer git : {e}"));
    let mut enfant = commande(racine, args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(lancement)?;
    // L'écriture se fait à part : Git répond pendant qu'il lit.
    let ecrivain = enfant.stdin.take().map(|mut stdin| {
        std::thread::spawn(move || {
            let _ = stdin.write_all(&entree);
        })
    });
    let sortie = enfant.wait_with_output().map_err(lancement)?;
    if let Some(ecrivain) = ecrivain {
        let _ = ecrivain.join();
    }
    Ok(Sortie {
        ok: sortie.status.success(),
        stdout: sortie.stdout,
        stderr: String::from_utf8_lossy(&sortie.stderr).trim().to_string(),
    })
}

/// Inscrit le filtre dans la configuration du dépôt, pour que `git` dans un terminal chiffre
/// et déchiffre lui aussi. Carnet, lui, le passe à chaque commande.
fn configurer_filtre(racine: &Path) -> Resultat<()> {
    for (nom, valeur) in chiffrement::configuration() {
        if git(racine, &["config", "--local", "--get", nom])?.texte() != valeur {
            git_ok(racine, &["config", "--local", nom, &valeur])?;
        }
    }
    Ok(())
}

/// Parmi ces objets (identifiant, chemin), les chemins dont le contenu n'est pas chiffré.
/// Un fichier vide, que le filtre laisse vide, n'a rien de lisible.
fn objets_en_clair(racine: &Path, objets: &[(String, String)]) -> Resultat<Vec<String>> {
    if objets.is_empty() {
        return Ok(Vec::new());
    }
    let entree: String = objets.iter().map(|(objet, _)| format!("{objet}\n")).collect();
    let sortie = git_avec_entree(racine, &["cat-file", "--batch"], entree.into_bytes())?;
    let illisible = || Erreur::message("vérification du chiffrement impossible : réponse de git inattendue");
    let mut reste = &sortie.stdout[..];
    let mut en_clair = Vec::new();
    for (_, chemin) in objets {
        let fin = reste.iter().position(|o| *o == b'\n').ok_or_else(illisible)?;
        let entete = String::from_utf8_lossy(&reste[..fin]).into_owned();
        reste = &reste[fin + 1..];
        if entete.ends_with(" missing") {
            return Err(illisible());
        }
        let taille: usize = entete.rsplit(' ').next().and_then(|t| t.parse().ok()).ok_or_else(illisible)?;
        if reste.len() < taille + 1 {
            return Err(illisible());
        }
        if taille > 0 && !chiffrement::est_chiffre(&reste[..taille]) {
            en_clair.push(chemin.clone());
        }
        reste = &reste[taille + 1..];
    }
    en_clair.sort();
    en_clair.dedup();
    Ok(en_clair)
}

/// Vrai pour un fichier ordinaire que le filtre doit chiffrer.
fn a_chiffrer(mode: &str, chemin: &str) -> bool {
    // Comme dans `.gitattributes` : `.gitignore` et `.gitattributes` restent en clair dans tous
    // les dossiers, le réglage du chiffrement seulement à la racine.
    let nom = chemin.rsplit('/').next().unwrap_or(chemin);
    mode.starts_with("100")
        && !chiffrement::EN_CLAIR.contains(&chemin)
        && !matches!(nom, ".gitignore" | ".gitattributes")
}

/// Fichiers d'un arbre Git dont le contenu n'est pas chiffré.
fn arbre_en_clair(racine: &Path, arbre: &str) -> Resultat<Vec<String>> {
    let liste = git(racine, &["ls-tree", "-r", "-z", arbre])?;
    if !liste.ok {
        return Err(Erreur::message(expliquer(&liste.stderr)));
    }
    let objets: Vec<(String, String)> = liste_z(&liste)
        .into_iter()
        .filter_map(|entree| {
            let (infos, chemin) = entree.split_once('\t')?;
            let mut champs = infos.split(' ');
            let (mode, _genre, objet) = (champs.next()?, champs.next()?, champs.next()?);
            a_chiffrer(mode, chemin).then(|| (objet.to_string(), chemin.to_string()))
        })
        .collect();
    objets_en_clair(racine, &objets)
}

/// Fichiers non chiffrés parmi ce que les commits pas encore envoyés ajoutent ou modifient.
fn envoi_en_clair(racine: &Path, cible: Option<&str>) -> Resultat<Vec<String>> {
    let plage = cible.map(|c| format!("{c}..HEAD")).unwrap_or_else(|| "HEAD".to_string());
    let journal = git(
        racine,
        &["log", "--format=", "--raw", "-z", "--no-abbrev", "--no-renames", "-m", "--diff-filter=AM", &plage],
    )?;
    if !journal.ok {
        return Err(Erreur::message(expliquer(&journal.stderr)));
    }
    let morceaux: Vec<String> =
        journal.stdout.split(|o| *o == 0).map(|m| String::from_utf8_lossy(m).trim_start_matches('\n').to_string()).collect();
    let mut objets = Vec::new();
    let mut i = 0;
    while i + 1 < morceaux.len() {
        if let Some(infos) = morceaux[i].strip_prefix(':') {
            let champs: Vec<&str> = infos.split(' ').collect();
            let chemin = &morceaux[i + 1];
            if champs.len() >= 4 && a_chiffrer(champs[1], chemin) {
                objets.push((champs[3].to_string(), chemin.clone()));
            }
            i += 2;
        } else {
            i += 1;
        }
    }
    objets.sort();
    objets.dedup();
    objets_en_clair(racine, &objets)
}

/// Refait des commits en attente un seul commit dont tout le contenu passe par le filtre.
/// L'état d'avant reste sous `refs/carnet/avant-assainissement`, jamais envoyé.
fn assainir(racine: &Path, cible: Option<&str>) -> Resultat<()> {
    git_ok(racine, &["add", "-A"])?;
    git_ok(racine, &["add", "--renormalize", "."])?;
    let arbre = git_ok(racine, &["write-tree"])?;
    if !arbre_en_clair(racine, &arbre)?.is_empty() {
        return Err(Erreur::message("le filtre de chiffrement ne s'applique pas : rien n'est envoyé"));
    }
    git_ok(racine, &["update-ref", "refs/carnet/avant-assainissement", "HEAD"])?;
    let mut args = vec!["commit-tree", arbre.as_str(), "-m", "notes: chiffrement des modifications en attente"];
    // Le nouveau commit part du dernier point commun avec le dépôt distant.
    let base = match cible {
        Some(cible) => git(racine, &["merge-base", "HEAD", cible])?,
        None => Sortie { ok: false, stdout: Vec::new(), stderr: String::new() },
    };
    let parent = base.texte();
    if base.ok {
        args.extend(["-p", parent.as_str()]);
    }
    let commit = git_ok(racine, &avec_identite(racine, &args)?)?;
    git_ok(racine, &["reset", "-q", "--soft", &commit])?;
    Ok(())
}

/// Dernier contrôle avant l'envoi d'un espace chiffré : rien de lisible ne part.
fn garantir_chiffrement(racine: &Path, branche: &str) -> Resultat<()> {
    if chiffrement::etat(racine) != chiffrement::Etat::Actif {
        return Err(Erreur::message(format!("espace chiffré : sa clé manque sur {}, rien n'est envoyé", crate::systeme::CET_ORDINATEUR)));
    }
    let cible = ref_distante(racine, branche)?.then(|| format!("origin/{branche}"));
    let mut en_clair = envoi_en_clair(racine, cible.as_deref())?;
    if !en_clair.is_empty() {
        assainir(racine, cible.as_deref())?;
        en_clair = envoi_en_clair(racine, cible.as_deref())?;
    }
    if en_clair.is_empty() {
        return Ok(());
    }
    let exemples = en_clair.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
    Err(Erreur::message(format!("envoi refusé : {} fichier(s) ne sont pas chiffrés ({exemples})", en_clair.len())))
}

/// Clé publique inscrite dans le réglage de chiffrement d'un commit, s'il en a un.
fn destinataire_du_commit(racine: &Path, commit: &str) -> Resultat<Option<String>> {
    let sortie = git(racine, &["cat-file", "blob", &format!("{commit}:{}", chiffrement::FICHIER)])?;
    Ok(sortie.ok.then(|| chiffrement::lire_reglage(&String::from_utf8_lossy(&sortie.stdout))).flatten().map(|r| r.destinataire))
}

/// Clé publique annoncée par le dépôt distant, s'il est chiffré.
fn destinataire_distant(racine: &Path, branche: &str) -> Option<String> {
    destinataire_du_commit(racine, &format!("origin/{branche}")).ok().flatten()
}

/// Un espace chiffré le reste. Qui peut écrire dans le dépôt distant pourrait en retirer le réglage
/// de chiffrement, ou y mettre sa propre clé : les notes suivantes partiraient lisibles pour lui.
/// `avant` et `apres` sont deux commits, le second devant prolonger le premier.
fn garder_le_chiffrement(racine: &Path, avant: &str, apres: &str) -> Resultat<()> {
    match destinataire_du_commit(racine, avant)? {
        Some(cle) if destinataire_du_commit(racine, apres)? != Some(cle.clone()) => Err(Erreur::message(
            "le réglage de chiffrement de cet espace a été retiré ou changé : la synchronisation est arrêtée pour que vos notes ne partent pas en clair. Remettez le fichier .carnet/chiffrement.json d'origine dans le dépôt",
        )),
        _ => Ok(()),
    }
}

/// Vrai si des notes de cet espace ont déjà été envoyées au dépôt distant.
pub fn deja_envoye(racine: &Path) -> bool {
    est_depot(racine)
        && distant(racine).ok().flatten().is_some()
        && branche(racine).and_then(|b| ref_distante(racine, &b)).unwrap_or(false)
}

/// Active le chiffrement de l'espace : nouvelle clé rangée dans le Trousseau, filtre Git, et
/// commit de tout le contenu chiffré. Renvoie la clé publique.
///
/// Si rien n'a encore été envoyé, l'historique repart de ce commit : les anciennes versions en
/// clair restent sur ce Mac (`refs/carnet/avant-chiffrement`) et ne partiront jamais. Si des
/// notes ont déjà été envoyées, l'historique est gardé, et ce qui est sur le dépôt distant y reste.
pub fn activer_chiffrement(racine: &Path) -> Resultat<String> {
    initialiser(racine)?;
    if rebase_en_cours(racine) {
        return Err(Erreur::message("réglez d'abord le conflit de synchronisation en cours"));
    }
    if chiffrement::destinataire(racine).is_some() {
        return Err(Erreur::message("cet espace est déjà chiffré"));
    }
    // Un lien symbolique à la place de ces fichiers ferait écrire hors de l'espace.
    fichiers::resoudre(racine, chiffrement::ATTRIBUTS)?;
    fichiers::resoudre(racine, chiffrement::FICHIER)?;
    let (secret, destinataire) = chiffrement::generer();
    chiffrement::trousseau::ecrire(&destinataire, &secret)?;

    let attributs = racine.join(chiffrement::ATTRIBUTS);
    let anciens = std::fs::read_to_string(&attributs).ok();
    let defaire = |e: Erreur| -> Erreur {
        let _ = std::fs::remove_file(racine.join(chiffrement::FICHIER));
        let _ = match &anciens {
            Some(texte) => fichiers::ecrire(racine, chiffrement::ATTRIBUTS, texte),
            None => std::fs::remove_file(&attributs).map_err(Erreur::from),
        };
        if a_des_commits(racine).unwrap_or(false) {
            let _ = git(racine, &["reset", "-q"]);
        }
        e
    };

    let preparer = || -> Resultat<()> {
        fichiers::creer_dossiers(racine, ".carnet")?;
        let reglage = chiffrement::Reglage { version: 1, destinataire: destinataire.clone() };
        fichiers::ecrire(racine, chiffrement::FICHIER, &(serde_json::to_string_pretty(&reglage)? + "\n"))?;
        let mut texte = anciens.clone().unwrap_or_default();
        if !texte.is_empty() && !texte.ends_with('\n') {
            texte.push('\n');
        }
        texte.push_str(chiffrement::BLOC_ATTRIBUTS);
        fichiers::ecrire(racine, chiffrement::ATTRIBUTS, &texte)?;
        configurer_filtre(racine)?;

        let envoye = deja_envoye(racine);
        git_ok(racine, &["add", "-A"])?;
        if a_des_commits(racine)? {
            git_ok(racine, &["add", "--renormalize", "."])?;
        }
        let arbre = git_ok(racine, &["write-tree"])?;
        let en_clair = arbre_en_clair(racine, &arbre)?;
        if !en_clair.is_empty() {
            return Err(Erreur::message(format!(
                "le chiffrement ne s'applique pas à {} fichier(s) ({}) : rien n'a été changé",
                en_clair.len(),
                en_clair.iter().take(3).cloned().collect::<Vec<_>>().join(", ")
            )));
        }
        let message = "chore: activation du chiffrement";
        if envoye {
            git_ok(racine, &avec_identite(racine, &["commit", "-q", "-m", message])?)?;
        } else {
            if a_des_commits(racine)? {
                git_ok(racine, &["update-ref", "refs/carnet/avant-chiffrement", "HEAD"])?;
            }
            let commit = git_ok(racine, &avec_identite(racine, &["commit-tree", &arbre, "-m", message])?)?;
            git_ok(racine, &["update-ref", "HEAD", &commit])?;
        }
        Ok(())
    };
    preparer().map_err(defaire)?;
    Ok(destinataire)
}

/// Donne à ce Mac la clé d'un espace chiffré ailleurs, et remet ses notes en clair sur le disque.
pub fn deverrouiller(racine: &Path, secret: &str) -> Resultat<()> {
    let destinataire = chiffrement::destinataire(racine)
        .or_else(|| branche(racine).ok().and_then(|b| destinataire_distant(racine, &b)))
        .ok_or_else(|| Erreur::message("cet espace n'est pas chiffré"))?;
    if chiffrement::public_de(secret)? != destinataire {
        return Err(Erreur::message("cette clé n'est pas celle de cet espace"));
    }
    chiffrement::trousseau::ecrire(&destinataire, secret)?;
    if chiffrement::reglage(racine).is_some() {
        mettre_en_clair(racine, secret.trim())?;
    }
    Ok(())
}

/// Déchiffre sur le disque les fichiers d'un espace récupéré sans sa clé.
fn mettre_en_clair(racine: &Path, secret: &str) -> Resultat<()> {
    configurer_filtre(racine)?;
    let faits = chiffrement::dechiffrer_sur_place(racine, secret)?;
    if faits.is_empty() {
        return Ok(());
    }
    // Git avait noté la taille des fichiers chiffrés : sans cette mise à jour de l'index, il
    // tiendrait chaque note pour modifiée. Le contenu enregistré, lui, ne change pas.
    let mut chemins = Vec::new();
    for fait in &faits {
        chemins.extend_from_slice(crate::fichiers::relatif(racine, fait).as_bytes());
        chemins.push(0);
    }
    let ajout = git_avec_entree(racine, &["add", "--pathspec-from-file=-", "--pathspec-file-nul"], chemins)?;
    if !ajout.ok {
        return Err(Erreur::message(expliquer(&ajout.stderr)));
    }
    Ok(())
}

// --- Historique d'une note ---

/// Une version enregistrée d'une note.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Version {
    pub commit: String,
    /// Date du commit, au format ISO 8601.
    pub date: String,
    pub auteur: String,
    pub message: String,
    /// Chemin de la note dans cette version : il diffère si elle a été renommée ou déplacée depuis.
    pub chemin: String,
}

const VERSIONS_MAX: &str = "500";
/// Historique en clair d'avant l'activation du chiffrement, gardé sur ce Mac seulement.
const REF_AVANT_CHIFFREMENT: &str = "refs/carnet/avant-chiffrement";

/// Versions d'une note, de la plus récente à la plus ancienne, renommages suivis.
pub fn historique(racine: &Path, chemin: &str) -> Resultat<Vec<Version>> {
    fichiers::resoudre(racine, chemin)?;
    if !est_depot(racine) || !a_des_commits(racine)? {
        return Ok(Vec::new());
    }
    let mut args =
        vec!["log", "--follow", "--name-only", "--format=%x1e%H%x1f%aI%x1f%an%x1f%s", "-n", VERSIONS_MAX, "HEAD"];
    if git(racine, &["rev-parse", "--verify", "-q", REF_AVANT_CHIFFREMENT])?.ok {
        args.push(REF_AVANT_CHIFFREMENT);
    }
    args.extend(["--", chemin]);
    let sortie = git(racine, &args)?;
    if !sortie.ok {
        return Err(Erreur::message(expliquer(&sortie.stderr)));
    }
    let texte = String::from_utf8_lossy(&sortie.stdout);
    Ok(texte
        .split('\u{1e}')
        .filter_map(|bloc| {
            let mut lignes = bloc.lines();
            let mut champs = lignes.next()?.split('\u{1f}');
            let (commit, date, auteur) = (champs.next()?, champs.next()?, champs.next()?);
            let message = champs.next().unwrap_or_default();
            // Un nom que Git a dû mettre entre guillemets est laissé de côté : le chemin actuel sert alors.
            let ancien = lignes.rfind(|l| !l.is_empty()).filter(|l| !l.starts_with('"')).unwrap_or(chemin);
            Some(Version {
                commit: commit.to_string(),
                date: date.to_string(),
                auteur: auteur.to_string(),
                message: message.to_string(),
                chemin: ancien.to_string(),
            })
        })
        .collect())
}

/// Texte d'une note dans une version donnée, déchiffré si l'espace est chiffré.
pub fn contenu_version(racine: &Path, commit: &str, chemin: &str) -> Resultat<String> {
    fichiers::resoudre(racine, chemin)?;
    if !(7..=64).contains(&commit.len()) || !commit.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(Erreur::message("version inconnue"));
    }
    let sortie = git(racine, &["cat-file", "--filters", &format!("{commit}:{chemin}")])?;
    if !sortie.ok {
        return Err(Erreur::message("cette version de la note est introuvable"));
    }
    String::from_utf8(sortie.stdout).map_err(|_| Erreur::message("cette version n'est pas du texte lisible"))
}

// --- Conflits ---

#[derive(Serialize, Debug, PartialEq)]
pub struct Conflit {
    pub chemin: String,
    /// Contenu venu du dépôt distant ; `None` si le fichier y a été supprimé.
    pub distante: Option<String>,
    /// Contenu de ce Mac ; `None` si le fichier y a été supprimé.
    pub locale: Option<String>,
    /// Fichier non textuel (image) : les deux versions ne peuvent pas être affichées.
    pub binaire: bool,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum Choix {
    Distante,
    Locale,
    /// Garde la version distante sous le nom d'origine et la version locale dans une copie.
    Deux,
}

/// Étages de l'index pendant un rebase : 2 = dépôt distant, 3 = commit local rejoué.
const ETAGE_DISTANT: u8 = 2;
const ETAGE_LOCAL: u8 = 3;

fn version(racine: &Path, etage: u8, chemin: &str) -> Resultat<Option<Vec<u8>>> {
    // `--filters` : la version est rendue telle qu'elle serait sur le disque, donc déchiffrée.
    let sortie = git(racine, &["cat-file", "--filters", &format!(":{etage}:{chemin}")])?;
    Ok(sortie.ok.then_some(sortie.stdout))
}

pub fn conflits(racine: &Path) -> Resultat<Vec<Conflit>> {
    fichiers_en_conflit(racine)?
        .into_iter()
        .map(|chemin| {
            let distante = version(racine, ETAGE_DISTANT, &chemin)?;
            let locale = fichiers::resoudre(racine, &chemin).ok().and_then(|f| std::fs::read(f).ok());
            let texte = |v: Option<Vec<u8>>| v.map(String::from_utf8);
            let (d, l) = (texte(distante), texte(locale));
            let binaire = matches!(d, Some(Err(_))) || matches!(l, Some(Err(_)));
            Ok(Conflit {
                chemin,
                distante: if binaire { None } else { d.and_then(Result::ok) },
                locale: if binaire { None } else { l.and_then(Result::ok) },
                binaire,
            })
        })
        .collect()
}

/// Nom libre pour la copie locale : « note (version locale 2026-12-09 14h30).md ».
fn chemin_copie(original: &Path, horodatage: &str) -> PathBuf {
    let base = original.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let extension = original.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let mut n = 1;
    loop {
        let suffixe = if n == 1 { String::new() } else { format!(" {n}") };
        let candidat = original.with_file_name(format!("{base} (version locale {horodatage}{suffixe}){extension}"));
        if !candidat.exists() {
            return candidat;
        }
        n += 1;
    }
}

/// Résout le conflit d'un fichier. La version locale est celle du disque, modifications
/// faites pendant le conflit comprises. Rien n'est perdu sans que l'utilisateur l'ait choisi.
pub fn resoudre(racine: &Path, chemin: &str, choix: Choix, horodatage: &str) -> Resultat<()> {
    let cible = fichiers::resoudre(racine, chemin)?;
    if !fichiers_en_conflit(racine)?.iter().any(|c| c == chemin) {
        return Err(Erreur::message(format!("ce fichier n'est pas en conflit : {chemin}")));
    }
    let distante = version(racine, ETAGE_DISTANT, chemin)?;

    let prendre_distante = || -> Resultat<()> {
        match &distante {
            Some(octets) => {
                creer_dossier_de(racine, chemin)?;
                fichiers::ecrire_octets(racine, chemin, octets)?;
            }
            None => {
                let _ = std::fs::remove_file(&cible);
            }
        }
        Ok(())
    };

    match choix {
        Choix::Locale => {}
        Choix::Distante => prendre_distante()?,
        // Si une seule des deux versions existe, la garder ne perd rien.
        Choix::Deux if distante.is_some() => {
            if cible.exists() {
                let copie = chemin_copie(&cible, horodatage);
                let relatif = crate::fichiers::relatif(racine, &copie);
                fichiers::ecrire_octets(racine, &relatif, &std::fs::read(&cible)?)?;
                git_ok(racine, &["add", "--", &relatif])?;
            }
            prendre_distante()?;
        }
        Choix::Deux => {}
    }
    if cible.exists() {
        git_ok(racine, &["add", "--", chemin])?;
    } else {
        git_ok(racine, &["rm", "-q", "--cached", "--ignore-unmatch", "--", chemin])?;
    }
    Ok(())
}

/// Reprend la synchronisation une fois les conflits résolus.
pub fn continuer(racine: &Path) -> Resultat<Bilan> {
    for _ in 0..500 {
        if !fichiers_en_conflit(racine)?.is_empty() {
            poser_versions_locales(racine)?;
            return bilan(racine, Issue::Conflit, vec![]);
        }
        if !rebase_en_cours(racine) {
            pousser(racine)?;
            return bilan(racine, Issue::AJour, vec![]);
        }
        // Les notes modifiées pendant le conflit rejoignent le commit en cours.
        git_ok(racine, &["add", "-A"])?;
        let trouvailles = secrets_indexes(racine)?;
        if !trouvailles.is_empty() {
            return bilan(racine, Issue::Secrets, trouvailles);
        }
        let suite = git(racine, &avec_identite(racine, &["-c", "core.editor=true", "rebase", "--continue"])?)?;
        if suite.ok || !fichiers_en_conflit(racine)?.is_empty() {
            continue;
        }
        // Le commit rejoué n'apporte plus rien (la version distante a été retenue) : on le passe.
        let saut = git(racine, &avec_identite(racine, &["rebase", "--skip"])?)?;
        if !saut.ok && fichiers_en_conflit(racine)?.is_empty() && rebase_en_cours(racine) {
            return Err(Erreur::message(expliquer(&saut.stderr)));
        }
    }
    Err(Erreur::message("la reprise de la synchronisation n'aboutit pas"))
}

/// Abandonne la récupération en cours : l'espace revient à son état d'avant la synchronisation.
/// Les notes modifiées pendant le conflit gardent leur dernier contenu.
pub fn abandonner(racine: &Path) -> Resultat<()> {
    if !rebase_en_cours(racine) {
        return Ok(());
    }
    let en_conflit = fichiers_en_conflit(racine)?;
    let mut a_garder = Vec::new();
    for chemin in liste_z(&git(racine, &["diff", "--name-only", "-z"])?) {
        let Ok(fichier) = fichiers::resoudre(racine, &chemin) else { continue };
        if fichier.is_symlink() {
            continue;
        }
        let Ok(disque) = std::fs::read(fichier) else { continue };
        if en_conflit.contains(&chemin) && version(racine, ETAGE_LOCAL, &chemin)?.as_ref() == Some(&disque) {
            continue;
        }
        a_garder.push((chemin, disque));
    }
    git_ok(racine, &["rebase", "--abort"])?;
    for (chemin, octets) in a_garder {
        creer_dossier_de(racine, &chemin)?;
        fichiers::ecrire_octets(racine, &chemin, &octets)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn reglage_refuse(cle: &str, valeur: &str) -> bool {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("a.md"), "a").unwrap();
        initialiser(d.path()).unwrap();
        assert!(etat(d.path()).is_ok());
        git_ok(d.path(), &["config", "--local", cle, valeur]).unwrap();
        let refuse = etat(d.path()).is_err_and(|e| e.to_string().contains("configuration Git de cet espace"));
        assert_eq!(refuse, synchroniser(d.path(), "notes: essai").is_err(), "{cle}");
        refuse
    }

    #[test]
    fn refuse_un_depot_dont_la_configuration_lance_un_programme() {
        for cle in [
            "filter.x.clean", "filter.x.y.smudge", "filter.x.process", "diff.external", "diff.x.textconv", "merge.x.driver",
            "gpg.program", "gpg.ssh.program", "hook.x.command", "core.askPass", "core.worktree", "remote.origin.receivepack",
            "url./tmp/x.insteadOf", "http.sslVerify", "http.https://github.com/.sslCAInfo", "http.cookieFile", "include.path", "includeIf.gitdir:/.path", "extensions.worktreeConfig",
        ] {
            let valeur = match cle {
                "core.worktree" => "..",
                "extensions.worktreeConfig" | "http.sslVerify" => "false",
                _ => "programme",
            };
            assert!(reglage_refuse(cle, valeur), "{cle}");
        }
        assert!(reglage_refuse("credential.helper", "!programme"));
        assert!(reglage_refuse("credential.https://github.com.helper", "/tmp/programme"));
        assert!(reglage_refuse("remote.origin.url", "./piege.git"));
    }

    #[test]
    fn refuse_une_adresse_qui_contient_un_secret() {
        for url in ["https://moi:motdepasse@github.com/a/b", "https://ghp_abc@github.com/a/b", "https://x:github_pat_1@github.com/a/b"] {
            assert!(sans_secret(url).is_err(), "{url}");
        }
        for url in ["https://moi@github.com/a/b", "https://github.com/a/b", "ssh://git@serveur:22/a/b", "git@github.com:a/b", "https://h:8443/a@b"] {
            assert!(sans_secret(url).is_ok(), "{url}");
        }
    }

    #[test]
    fn garde_les_reglages_habituels_d_un_depot() {
        for (cle, valeur) in [
            ("credential.helper", "osxkeychain"), ("user.name", "Camille"), ("core.ignorecase", "true"),
            ("core.sshCommand", "ssh -i cle"), ("pull.rebase", "true"), ("filter.carnet.clean", "ancien chemin"),
        ] {
            assert!(!reglage_refuse(cle, valeur), "{cle}");
        }
    }

    #[test]
    fn refuse_un_depot_distant_range_dans_l_espace() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir(d.path().join("piege.git")).unwrap();
        let dedans = d.path().join("piege.git").to_string_lossy().into_owned();
        let sans_barre = dedans.trim_start_matches('/').to_string();
        assert!(distant_dans_l_espace(d.path(), &dedans));
        assert!(distant_dans_l_espace(d.path(), &format!("file://{}", dedans.replace("piege", "%70iege"))));
        if cfg!(unix) {
            assert!(distant_dans_l_espace(d.path(), &format!("file://{sans_barre}")));
        }
        assert!(!distant_dans_l_espace(&d.path().join("piege.git"), &d.path().to_string_lossy()));
        assert!(!distant_dans_l_espace(d.path(), "git@github.com:moi/notes.git"));
    }

    struct Banc {
        _dossier: tempfile::TempDir,
        distant: PathBuf,
        a: PathBuf,
        b: PathBuf,
    }

    /// Un dépôt distant nu et deux postes, A et B, qui le clonent.
    fn banc() -> Banc {
        let dossier = tempfile::tempdir().unwrap();
        let distant = dossier.path().join("distant.git");
        fs::create_dir(&distant).unwrap();
        git_ok(&distant, &["init", "-q", "--bare", "-b", "main"]).unwrap();
        let a = dossier.path().join("a");
        let b = dossier.path().join("b");
        fs::create_dir(&a).unwrap();
        definir_distant(&a, Some(distant.to_str().unwrap())).unwrap();
        fs::write(a.join("note.md"), "ligne 1\nligne 2\nligne 3\n").unwrap();
        assert_eq!(synchroniser(&a, "notes: initial").unwrap().issue, Issue::AJour);
        cloner(distant.to_str().unwrap(), &b).unwrap();
        Banc { _dossier: dossier, distant, a, b }
    }

    fn lire(dossier: &Path, nom: &str) -> String {
        fs::read_to_string(dossier.join(nom)).unwrap()
    }

    #[test]
    fn un_espace_peut_etre_un_dossier_d_un_depot_carnet() {
        let banc = banc();
        let pro = banc.a.join("pro");
        fs::create_dir_all(pro.join("clients")).unwrap();
        // Sans dossier `.carnet` au sommet, c'est le dépôt d'un autre projet : il n'est pas adopté.
        assert_eq!(depot_de(&pro), Depot { racine: pro.clone(), prefixe: String::new() });
        assert!(initialiser(&pro).is_err());

        fs::create_dir(banc.a.join(".carnet")).unwrap();
        let depot = depot_de(&pro);
        assert_eq!(depot.racine, banc.a.canonicalize().unwrap());
        assert_eq!(depot.prefixe, "pro");
        assert_eq!(depot_de(&pro.join("clients")).prefixe, "pro/clients");
        assert_eq!(depot_de(&banc.a).prefixe, "");

        // Une note écrite dans l'espace part avec le dépôt partagé et arrive sur l'autre poste.
        fs::write(pro.join("note.md"), "dans pro\n").unwrap();
        assert_eq!(etat(&depot.racine).unwrap().modifications, 1);
        assert_eq!(synchroniser(&depot.racine, "notes: pro").unwrap().issue, Issue::AJour);
        assert_eq!(synchroniser(&banc.b, "notes: B").unwrap().issue, Issue::AJour);
        assert_eq!(lire(&banc.b, "pro/note.md"), "dans pro\n");
        assert_eq!(historique(&depot.racine, &depot.entrant("note.md")).unwrap().len(), 1);
    }

    #[test]
    fn les_chemins_passent_de_l_espace_au_depot_et_retour() {
        let seul = Depot { racine: PathBuf::from("/x"), prefixe: String::new() };
        assert_eq!(seul.entrant("a/b.md"), "a/b.md");
        assert_eq!(seul.sortant("a/b.md"), "a/b.md");
        let pro = Depot { racine: PathBuf::from("/x"), prefixe: "pro".into() };
        assert_eq!(pro.entrant("a/b.md"), "pro/a/b.md");
        assert_eq!(pro.sortant("pro/a/b.md"), "a/b.md");
        // Un fichier d'un espace voisin garde un chemin qui fait l'aller-retour.
        assert_eq!(pro.sortant("perso/c.md"), "../perso/c.md");
        assert_eq!(pro.entrant("../perso/c.md"), "perso/c.md");
        assert_eq!(pro.sortant("profil.md"), "../profil.md");
        let loin = Depot { racine: PathBuf::from("/x"), prefixe: "a/b".into() };
        assert_eq!(loin.entrant(&loin.sortant("c.md")), "c.md");
    }

    fn journal(dossier: &Path) -> Vec<String> {
        git_ok(dossier, &["log", "--format=%s"]).unwrap().lines().map(String::from).collect()
    }

    #[test]
    fn l_historique_liste_les_versions_et_suit_un_renommage() {
        let d = tempfile::tempdir().unwrap();
        let racine = d.path();
        assert_eq!(historique(racine, "note.md").unwrap(), []);
        fs::write(racine.join("note.md"), "un\n").unwrap();
        fs::write(racine.join("autre.md"), "à part\n").unwrap();
        synchroniser(racine, "notes: v1").unwrap();
        fs::write(racine.join("note.md"), "un\ndeux\n").unwrap();
        synchroniser(racine, "notes: v2").unwrap();
        fs::create_dir(racine.join("Projets")).unwrap();
        fs::rename(racine.join("note.md"), racine.join("Projets/plan.md")).unwrap();
        synchroniser(racine, "notes: déplacement").unwrap();
        fs::write(racine.join("Projets/plan.md"), "un\ndeux\ntrois\n").unwrap();
        synchroniser(racine, "notes: v3").unwrap();

        let versions = historique(racine, "Projets/plan.md").unwrap();
        let resume: Vec<(&str, &str)> = versions.iter().map(|v| (v.message.as_str(), v.chemin.as_str())).collect();
        assert_eq!(
            resume,
            [
                ("notes: v3", "Projets/plan.md"),
                ("notes: déplacement", "Projets/plan.md"),
                ("notes: v2", "note.md"),
                ("notes: v1", "note.md")
            ]
        );
        assert!(versions[0].date.starts_with("20") && versions[0].date.contains('T'));
        assert_eq!(contenu_version(racine, &versions[2].commit, &versions[2].chemin).unwrap(), "un\ndeux\n");
        assert_eq!(contenu_version(racine, &versions[3].commit, &versions[3].chemin).unwrap(), "un\n");
        assert_eq!(historique(racine, "autre.md").unwrap().len(), 1);
        // Une note jamais enregistrée n'a pas d'historique ; une version inventée est refusée.
        fs::write(racine.join("neuve.md"), "x").unwrap();
        assert_eq!(historique(racine, "neuve.md").unwrap(), []);
        assert!(contenu_version(racine, "HEAD; rm -rf", "autre.md").is_err());
        assert!(contenu_version(racine, &versions[0].commit, "absente.md").is_err());
        assert!(historique(racine, "../ailleurs.md").is_err());
    }

    #[test]
    fn valide_les_adresses_de_depot() {
        for bonne in ["https://github.com/u/notes.git", "git@github.com:u/notes.git", "ssh://git@hote:22/u/n.git", "/chemin/local.git"] {
            assert!(valider_url(bonne).is_ok(), "{bonne}");
        }
        for mauvaise in ["--upload-pack=touch /tmp/x", "ext::sh -c id", "http://github.com/u/n.git", "notes", "", "https://a b"] {
            assert!(valider_url(mauvaise).is_err(), "{mauvaise}");
        }
    }

    #[test]
    fn un_dossier_sans_depot_n_a_pas_d_etat() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(etat(d.path()).unwrap(), EtatSynchro::default());
    }

    #[test]
    fn sans_distant_les_modifications_sont_committees_localement() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("a.md"), "a").unwrap();
        let bilan = synchroniser(d.path(), "notes: premier").unwrap();
        assert_eq!(bilan.issue, Issue::Local);
        assert_eq!(bilan.etat, EtatSynchro { depot: true, ..Default::default() });
        assert_eq!(journal(d.path()), ["notes: premier"]);
        // Sans modification, pas de commit vide.
        synchroniser(d.path(), "notes: second").unwrap();
        assert_eq!(journal(d.path()), ["notes: premier"]);
    }

    #[test]
    fn suit_les_modifications_et_les_commits_a_envoyer() {
        let banc = banc();
        assert_eq!(etat(&banc.a).unwrap().modifications, 0);
        fs::write(banc.a.join("nouvelle.md"), "x").unwrap();
        fs::write(banc.a.join("note.md"), "modifiée").unwrap();
        assert_eq!(etat(&banc.a).unwrap().modifications, 2);
        assert_eq!(committer(&banc.a, "notes: deux").unwrap(), Commit::Fait);
        let e = etat(&banc.a).unwrap();
        assert_eq!((e.modifications, e.a_envoyer), (0, 1));
        assert_eq!(committer(&banc.a, "notes: rien").unwrap(), Commit::Rien);
    }

    #[test]
    fn envoie_et_recoit_entre_deux_postes() {
        let banc = banc();
        fs::write(banc.a.join("de-a.md"), "depuis A").unwrap();
        assert_eq!(synchroniser(&banc.a, "notes: A").unwrap().issue, Issue::AJour);
        fs::write(banc.b.join("de-b.md"), "depuis B").unwrap();
        let bilan = synchroniser(&banc.b, "notes: B").unwrap();
        assert_eq!(bilan.issue, Issue::AJour);
        assert_eq!(bilan.etat.a_envoyer, 0);
        assert_eq!(lire(&banc.b, "de-a.md"), "depuis A");
        synchroniser(&banc.a, "notes: A2").unwrap();
        assert_eq!(lire(&banc.a, "de-b.md"), "depuis B");
        // Historique linéaire : le commit de B est rejoué après celui de A.
        assert_eq!(journal(&banc.a), ["notes: B", "notes: A", "notes: initial"]);
    }

    #[test]
    fn fusionne_sans_conflit_des_modifications_eloignees() {
        let banc = banc();
        fs::write(banc.a.join("note.md"), "ligne 1 par A\nligne 2\nligne 3\n").unwrap();
        synchroniser(&banc.a, "notes: A").unwrap();
        fs::write(banc.b.join("note.md"), "ligne 1\nligne 2\nligne 3 par B\n").unwrap();
        assert_eq!(synchroniser(&banc.b, "notes: B").unwrap().issue, Issue::AJour);
        assert_eq!(lire(&banc.b, "note.md"), "ligne 1 par A\nligne 2\nligne 3 par B\n");
    }

    /// A et B modifient la même ligne ; A envoie d'abord, B se retrouve en conflit.
    fn banc_en_conflit() -> Banc {
        let banc = banc();
        fs::write(banc.a.join("note.md"), "version de A\n").unwrap();
        synchroniser(&banc.a, "notes: A").unwrap();
        fs::write(banc.b.join("note.md"), "version de B\n").unwrap();
        let bilan = synchroniser(&banc.b, "notes: B").unwrap();
        assert_eq!(bilan.issue, Issue::Conflit);
        assert!(bilan.etat.conflit);
        banc
    }

    #[test]
    fn un_conflit_presente_les_deux_versions() {
        let banc = banc_en_conflit();
        assert_eq!(
            conflits(&banc.b).unwrap(),
            [Conflit {
                chemin: "note.md".into(),
                distante: Some("version de A\n".into()),
                locale: Some("version de B\n".into()),
                binaire: false,
            }]
        );
        // Tant que le conflit n'est pas résolu, rien n'est envoyé ni écrasé.
        assert_eq!(synchroniser(&banc.b, "notes: encore").unwrap().issue, Issue::Conflit);
        assert_eq!(git_ok(&banc.distant, &["log", "--format=%s", "-1"]).unwrap(), "notes: A");
    }

    #[test]
    fn garder_la_version_locale() {
        let banc = banc_en_conflit();
        resoudre(&banc.b, "note.md", Choix::Locale, "x").unwrap();
        assert_eq!(continuer(&banc.b).unwrap().issue, Issue::AJour);
        assert_eq!(lire(&banc.b, "note.md"), "version de B\n");
        synchroniser(&banc.a, "notes: A2").unwrap();
        assert_eq!(lire(&banc.a, "note.md"), "version de B\n");
    }

    #[test]
    fn garder_la_version_distante() {
        let banc = banc_en_conflit();
        resoudre(&banc.b, "note.md", Choix::Distante, "x").unwrap();
        let bilan = continuer(&banc.b).unwrap();
        assert_eq!(bilan.issue, Issue::AJour);
        assert_eq!(bilan.etat, EtatSynchro { depot: true, distant: bilan.etat.distant.clone(), ..Default::default() });
        assert_eq!(lire(&banc.b, "note.md"), "version de A\n");
    }

    #[test]
    fn garder_les_deux_versions() {
        let banc = banc_en_conflit();
        resoudre(&banc.b, "note.md", Choix::Deux, "2026-12-09 14h30").unwrap();
        assert_eq!(continuer(&banc.b).unwrap().issue, Issue::AJour);
        assert_eq!(lire(&banc.b, "note.md"), "version de A\n");
        assert_eq!(lire(&banc.b, "note (version locale 2026-12-09 14h30).md"), "version de B\n");
        synchroniser(&banc.a, "notes: A2").unwrap();
        assert_eq!(lire(&banc.a, "note (version locale 2026-12-09 14h30).md"), "version de B\n");
    }

    #[test]
    fn abandonner_revient_a_l_etat_d_avant() {
        let banc = banc_en_conflit();
        abandonner(&banc.b).unwrap();
        let e = etat(&banc.b).unwrap();
        assert!(!e.conflit);
        assert_eq!(lire(&banc.b, "note.md"), "version de B\n");
        assert_eq!(journal(&banc.b)[0], "notes: B");
    }

    #[test]
    fn conflit_entre_modification_et_suppression() {
        let banc = banc();
        fs::remove_file(banc.a.join("note.md")).unwrap();
        synchroniser(&banc.a, "notes: suppression").unwrap();
        fs::write(banc.b.join("note.md"), "toujours utile\n").unwrap();
        assert_eq!(synchroniser(&banc.b, "notes: B").unwrap().issue, Issue::Conflit);
        let c = conflits(&banc.b).unwrap();
        assert_eq!((c[0].distante.as_deref(), c[0].locale.as_deref()), (None, Some("toujours utile\n")));
        resoudre(&banc.b, "note.md", Choix::Deux, "x").unwrap();
        assert_eq!(continuer(&banc.b).unwrap().issue, Issue::AJour);
        assert_eq!(lire(&banc.b, "note.md"), "toujours utile\n");
    }

    #[test]
    fn refuse_de_resoudre_un_fichier_hors_conflit_ou_hors_espace() {
        let banc = banc_en_conflit();
        assert!(resoudre(&banc.b, "absent.md", Choix::Locale, "x").is_err());
        assert!(resoudre(&banc.b, "../a/note.md", Choix::Locale, "x").is_err());
        assert!(resoudre(&banc.b, ".git/config", Choix::Distante, "x").is_err());
    }

    fn faux_token() -> String {
        format!("ghp_{}", "aB3dE6gH9jK2mN5pQ8sT1vW4yZ7bC0eF3hJ6")
    }

    #[test]
    fn un_secret_bloque_le_commit_et_rien_n_est_envoye() {
        let banc = banc();
        fs::write(banc.a.join("propre.md"), "rien à signaler").unwrap();
        fs::write(banc.a.join("fuite.md"), format!("# Accès\n\ntoken : {}\n", faux_token())).unwrap();
        let bilan = synchroniser(&banc.a, "notes: fuite").unwrap();
        assert_eq!(bilan.issue, Issue::Secrets);
        assert_eq!(bilan.secrets.len(), 1);
        assert_eq!((bilan.secrets[0].chemin.as_str(), bilan.secrets[0].ligne), ("fuite.md", 3));
        assert_eq!(bilan.secrets[0].regle, "Token GitHub");
        assert_eq!(journal(&banc.a), ["notes: initial"]);
        assert_eq!(bilan.etat.modifications, 2);
        assert!(git_ok(&banc.distant, &["log", "--format=%s"]).unwrap().lines().all(|l| l == "notes: initial"));
    }

    #[test]
    fn un_secret_retire_ou_ignore_debloque_le_commit() {
        let banc = banc();
        fs::write(banc.a.join("fuite.md"), faux_token()).unwrap();
        let bilan = synchroniser(&banc.a, "notes: fuite").unwrap();
        secrets::ignorer(&banc.a, &bilan.secrets[0].empreinte).unwrap();
        assert_eq!(synchroniser(&banc.a, "notes: accepté").unwrap().issue, Issue::AJour);
        assert_eq!(journal(&banc.a)[0], "notes: accepté");

        // Faux secret recomposé ici, pour que les analyseurs de dépôt ne le prennent pas pour un vrai.
        fs::write(banc.a.join("autre.md"), format!("pass{}=Tr0ub{}", "word", "4dor&3")).unwrap();
        assert_eq!(synchroniser(&banc.a, "notes: bis").unwrap().issue, Issue::Secrets);
        fs::write(banc.a.join("autre.md"), "password=<dans le coffre>").unwrap();
        assert_eq!(synchroniser(&banc.a, "notes: nettoyé").unwrap().issue, Issue::AJour);
    }

    #[test]
    fn un_secret_bloque_aussi_le_tout_premier_commit() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("fuite.md"), faux_token()).unwrap();
        assert_eq!(synchroniser(d.path(), "notes: premier").unwrap().issue, Issue::Secrets);
        assert!(!a_des_commits(d.path()).unwrap());
        assert_eq!(etat(d.path()).unwrap().modifications, 1);
    }

    #[test]
    fn rejoint_un_depot_distant_deja_rempli() {
        let banc = banc();
        let c = banc.a.parent().unwrap().join("c");
        fs::create_dir(&c).unwrap();
        definir_distant(&c, Some(banc.distant.to_str().unwrap())).unwrap();
        assert_eq!(synchroniser(&c, "notes: C").unwrap().issue, Issue::AJour);
        assert_eq!(lire(&c, "note.md"), "ligne 1\nligne 2\nligne 3\n");
    }

    #[test]
    fn rejoint_un_depot_distant_avec_des_notes_deja_presentes() {
        let banc = banc();
        let c = banc.a.parent().unwrap().join("c");
        fs::create_dir(&c).unwrap();
        fs::write(c.join("ancienne.md"), "déjà là").unwrap();
        assert_eq!(synchroniser(&c, "notes: avant").unwrap().issue, Issue::Local);
        definir_distant(&c, Some(banc.distant.to_str().unwrap())).unwrap();
        assert_eq!(synchroniser(&c, "notes: C").unwrap().issue, Issue::AJour);
        assert_eq!(lire(&c, "note.md"), "ligne 1\nligne 2\nligne 3\n");
        synchroniser(&banc.a, "notes: A").unwrap();
        assert_eq!(lire(&banc.a, "ancienne.md"), "déjà là");
    }

    #[test]
    fn pendant_un_conflit_le_disque_garde_la_version_locale() {
        let banc = banc_en_conflit();
        assert_eq!(lire(&banc.b, "note.md"), "version de B\n");
    }

    #[test]
    fn les_modifications_faites_pendant_un_conflit_sont_gardees() {
        let banc = banc_en_conflit();
        fs::write(banc.b.join("note.md"), "version de B, retouchée\n").unwrap();
        fs::write(banc.b.join("nouvelle.md"), "écrite pendant le conflit").unwrap();
        assert_eq!(conflits(&banc.b).unwrap()[0].locale.as_deref(), Some("version de B, retouchée\n"));
        resoudre(&banc.b, "note.md", Choix::Locale, "x").unwrap();
        assert_eq!(continuer(&banc.b).unwrap().issue, Issue::AJour);
        synchroniser(&banc.a, "notes: A2").unwrap();
        assert_eq!(lire(&banc.a, "note.md"), "version de B, retouchée\n");
        assert_eq!(lire(&banc.a, "nouvelle.md"), "écrite pendant le conflit");
    }

    #[test]
    fn abandonner_garde_les_modifications_faites_pendant_le_conflit() {
        let banc = banc_en_conflit();
        fs::write(banc.b.join("note.md"), "retouchée\n").unwrap();
        abandonner(&banc.b).unwrap();
        assert_eq!(lire(&banc.b, "note.md"), "retouchée\n");
        assert!(!etat(&banc.b).unwrap().conflit);
    }

    #[test]
    fn plusieurs_commits_en_attente_ne_posent_qu_une_question() {
        let banc = banc();
        fs::write(banc.a.join("note.md"), "version de A\n").unwrap();
        synchroniser(&banc.a, "notes: A").unwrap();
        for n in 1..=3 {
            fs::write(banc.b.join("note.md"), format!("version {n} de B\n")).unwrap();
            fs::write(banc.b.join(format!("b{n}.md")), "x").unwrap();
            assert_eq!(committer(&banc.b, &format!("notes: B{n}")).unwrap(), Commit::Fait);
        }
        assert_eq!(synchroniser(&banc.b, "notes: B").unwrap().issue, Issue::Conflit);
        assert_eq!(lire(&banc.b, "note.md"), "version 3 de B\n");
        resoudre(&banc.b, "note.md", Choix::Distante, "x").unwrap();
        assert_eq!(continuer(&banc.b).unwrap().issue, Issue::AJour);
        assert_eq!(lire(&banc.b, "note.md"), "version de A\n");
        assert!(banc.b.join("b3.md").exists());
        assert_eq!(journal(&banc.b), ["notes: B", "notes: A", "notes: initial"]);
    }

    #[test]
    fn une_note_modifiee_pendant_la_synchronisation_ne_la_bloque_pas() {
        let banc = banc();
        fs::write(banc.a.join("de-a.md"), "A").unwrap();
        synchroniser(&banc.a, "notes: A").unwrap();
        fs::write(banc.b.join("de-b.md"), "B").unwrap();
        committer(&banc.b, "notes: B").unwrap();
        // Frappe enregistrée entre le commit et la récupération.
        fs::write(banc.b.join("note.md"), "en cours de frappe\n").unwrap();
        git_ok(&banc.b, &["fetch", "-q", "origin"]).unwrap();
        assert!(rebaser(&banc.b, "origin/main").unwrap());
        assert_eq!(lire(&banc.b, "note.md"), "en cours de frappe\n");
        assert_eq!(lire(&banc.b, "de-a.md"), "A");
    }

    #[test]
    fn ne_touche_pas_au_depot_d_un_autre_projet() {
        let d = tempfile::tempdir().unwrap();
        // Dépôt englobant créé sans passer par `commande`, comme le ferait un autre outil.
        assert!(Command::new("git").current_dir(d.path()).args(["init", "-q"]).status().unwrap().success());
        let dedans = d.path().join("docs");
        fs::create_dir(&dedans).unwrap();
        fs::write(dedans.join("a.md"), "a").unwrap();
        assert!(synchroniser(&dedans, "notes: x").is_err());
        assert_eq!(etat(&dedans).unwrap(), EtatSynchro::default());
        assert!(!dedans.join(".git").exists());
        assert!(git(&dedans, &["status"]).is_ok_and(|s| !s.ok));
    }

    #[test]
    fn range_le_token_par_l_assistant_et_le_relit() {
        let d = tempfile::tempdir().unwrap();
        let coffre = d.path().join("coffre");
        let assistant = format!("credential.helper=store --file={}", crate::systeme::pour_git(&coffre));
        let token = faux_token();
        enregistrer_token_avec(d.path(), "https://github.com/u/notes.git", &token, &assistant).unwrap();
        assert!(fs::read_to_string(&coffre).unwrap().contains("@github.com"));
        // Un assistant qui ne garde rien est signalé.
        let muet = "credential.helper=cache --timeout=0 --socket=/dev/null/absent";
        assert!(enregistrer_token_avec(d.path(), "https://github.com/u/notes.git", &token, muet).is_err());
        assert!(enregistrer_token_avec(d.path(), "git@github.com:u/notes.git", &token, &assistant).is_err());
        assert!(enregistrer_token_avec(d.path(), "https://github.com/u/notes.git", "a b", &assistant).is_err());
    }

    #[test]
    fn explique_les_echecs_courants() {
        assert!(expliquer("git@github.com: Permission denied (publickey).").contains("clé SSH"));
        assert!(expliquer("fatal: could not read Username for 'https://github.com'").contains("token"));
        assert!(expliquer("fatal: Unable to create '/x/.git/index.lock': File exists.").contains("verrou"));
        assert!(expliquer("error: unable to write file: No space left on device").contains("disque est plein"));
        assert!(expliquer("remote: error: GH001: Large files detected.").contains("100 Mo"));
        assert!(expliquer("fatal: unable to access 'https://x/': The requested URL returned error: 403").contains("droit d'écrire"));
        assert_eq!(expliquer("ligne a\n\nfatal: autre chose"), "git : ligne a fatal: autre chose");
    }
}
