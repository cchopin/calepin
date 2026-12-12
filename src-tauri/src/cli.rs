//! Commandes pour les scripts : `carnet notes`, `carnet read`, `carnet create`... Elles lisent,
//! modifient et synchronisent les notes des espaces sans ouvrir de fenêtre, que Carnet soit lancé
//! ou non, et répondent en JSON sur la sortie standard. Leurs noms, leurs options, les clés de
//! leurs réponses et leurs messages d'erreur sont en anglais dans les deux versions de Carnet. Aucun port n'est ouvert : un script appelle le
//! programme, comme il appellerait `git`.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::Path;

use serde::Serialize;
use serde_json::{json, Value};

use crate::config::{self, Config, Espace};
use crate::erreur::{Erreur, Resultat};
use crate::langue;
use crate::recherche::{self, Index};
use crate::{actions, chiffrement, fichiers, git, journal, liens, modeles, ordre, suivi};

/// Au-delà, une note n'est plus indexée par la recherche : l'entrée standard s'arrête là aussi.
const TEXTE_MAX: u64 = 2 * 1024 * 1024;
const RESULTATS_PAR_DEFAUT: usize = 50;

/// Options suivies d'une valeur, puis options sans valeur.
const OPTIONS: [&str; 5] = ["space", "text", "date", "template", "limit"];
const DRAPEAUX: [&str; 2] = ["stdin", "json"];
/// Premiers arguments à tiret qui demandent l'aide ou la version au lieu d'ouvrir la fenêtre.
const DEMANDES_A_TIRET: [&str; 3] = ["--help", "-h", "--version"];

const AIDE: &str = "\
Carnet on the command line: read, change and sync your notes from a script.

Read
  carnet spaces                         known spaces
  carnet notes [folder]                 notes of the space, or of one of its folders
  carnet tree                           folders and notes, in the order of the sidebar
  carnet read <note>                    text of the note (--json: with its space and path)
  carnet search <words>                 full-text search (--limit <n>, 50 by default)
  carnet actions                        unchecked boxes, with people and due dates
  carnet tags [tag]                     tags and their note counts, or notes carrying a tag
  carnet backlinks <note>               lines of other notes that link to this note

Write
  carnet create <note>                  new note (--template <name>, text optional)
  carnet write <note>                   replaces the text of the note, created if needed
  carnet append <note>                  appends the text to the note, created if needed
  carnet journal                        today's note (--date YYYY-MM-DD), the text is appended
  carnet capture [text]                 appends a dated line to Inbox.md
  carnet folder <folder>                creates a folder
  carnet rename <path> <name>           renames a note or a folder, links follow
  carnet move <path> <folder>           moves into a folder of the space (\"/\": the root)
  carnet delete <path>                  moves a note or a folder to the trash

Sync
  carnet status                         pending changes, commits to push, conflict
  carnet sync                           commits, pulls from the remote repository, then pushes

Options
  --space <name>    target space, by name or identifier. Without it: the space shown in
                    Carnet; for search, actions and tags: every space.
  --text <text>     text to write
  --stdin           reads the text to write from standard input
  --                end of options: what follows is taken as is

A note is named by its path in the space, with or without \".md\": \"Projects/Atlas\".
Answers are JSON on standard output. On failure, the message goes to standard error and the
exit code is 1.

Other commands: carnet version, carnet deverrouiller <folder> (key of an encrypted space).
";

/// Réponse d'une commande : du JSON, ou le texte brut d'une note ou de l'aide.
#[derive(Debug, PartialEq)]
pub enum Reponse {
    Json(Value),
    Texte(String),
}

#[derive(Default)]
struct Demande {
    arguments: Vec<String>,
    options: HashMap<String, String>,
    drapeaux: Vec<String>,
}

/// Sépare les arguments des options. Après `--`, tout est un argument, même ce qui commence
/// par des tirets.
fn analyser(mots: &[String]) -> Resultat<Demande> {
    let mut demande = Demande::default();
    let mut mots = mots.iter();
    let mut libre = false;
    while let Some(mot) = mots.next() {
        match mot.strip_prefix("--").filter(|_| !libre) {
            Some("") => libre = true,
            Some(nom) if OPTIONS.contains(&nom) => {
                let valeur =
                    mots.next().ok_or_else(|| Erreur::message(format!("il manque une valeur après --{nom}")))?;
                demande.options.insert(nom.to_string(), valeur.clone());
            }
            Some(nom) if DRAPEAUX.contains(&nom) => demande.drapeaux.push(nom.to_string()),
            Some(_) => return Err(Erreur::message(format!("option inconnue : {mot}"))),
            None => demande.arguments.push(mot.clone()),
        }
    }
    Ok(demande)
}

/// Chemin dans l'espace tel que Carnet l'écrit : parties séparées par `/`, sans partie vide.
/// Chaque partie doit être un nom que Carnet accepterait, ce qui écarte les fichiers cachés
/// (`.git`, `.carnet`) ; les dossiers `assets` ne contiennent pas de notes. Vide pour la racine.
fn normaliser(chemin: &str) -> Resultat<String> {
    let separateurs: &[char] = if cfg!(windows) { &['/', '\\'] } else { &['/'] };
    let mut parties = Vec::new();
    for partie in chemin.split(separateurs).map(str::trim).filter(|p| !p.is_empty() && *p != ".") {
        parties.push(fichiers::valider_nom(partie)?);
    }
    let normalise = parties.join("/");
    if !recherche::est_visible(&normalise) {
        return Err(Erreur::message(format!("chemin réservé aux pièces jointes : {chemin}")));
    }
    Ok(normalise)
}

fn est_note(chemin: &str) -> bool {
    chemin.to_lowercase().ends_with(".md")
}

/// Dossier et nom d'un chemin (`""` pour la racine).
fn separer(chemin: &str) -> (&str, &str) {
    chemin.rsplit_once('/').unwrap_or(("", chemin))
}

/// Crée le dossier et ceux qui le contiennent, s'ils manquent.
fn creer_dossiers(racine: &Path, dossier: &str) -> Resultat<()> {
    if !dossier.is_empty() {
        std::fs::create_dir_all(fichiers::resoudre(racine, dossier)?)?;
    }
    Ok(())
}

/// `ajout` à la suite de `existant`, chacun sur ses lignes, le tout fini par un saut de ligne.
fn joindre(existant: &str, ajout: &str) -> String {
    let separateur = if existant.is_empty() || existant.ends_with('\n') { "" } else { "\n" };
    let fin = if ajout.ends_with('\n') { "" } else { "\n" };
    format!("{existant}{separateur}{ajout}{fin}")
}

/// Ajoute `texte` à la fin d'une note, créée avec ses dossiers si elle n'existe pas.
fn ajouter_a(racine: &Path, chemin: &str, texte: &str) -> Resultat<()> {
    let existant = if fichiers::resoudre(racine, chemin)?.exists() { fichiers::lire(racine, chemin)? } else { String::new() };
    creer_dossiers(racine, separer(chemin).0)?;
    fichiers::ecrire(racine, chemin, &joindre(&existant, texte))
}

/// Un espace chiffré dont la clé manque ne contient que des fichiers illisibles : y écrire
/// mêlerait du clair au chiffré.
fn est_ouvert(espace: &Espace) -> bool {
    chiffrement::etat(&git::depot_de(&espace.chemin).racine) != chiffrement::Etat::Verrouille
}

/// Clés des réponses, telles que le code les nomme puis telles qu'un script les lit. Les
/// réponses sont bâties avec les types de l'application, dont les champs sont en français ;
/// l'interface des scripts, elle, est en anglais dans les deux versions de Carnet.
const CLES: [(&str, &str); 26] = [
    ("a_envoyer", "to_push"),
    ("actif", "active"),
    ("chemin", "path"),
    ("chiffrement", "encryption"),
    ("conflit", "conflict"),
    ("contenu", "content"),
    ("depot", "repository"),
    ("distant", "remote"),
    ("dossier", "folder"),
    ("echeance", "due"),
    ("enfants", "children"),
    ("espace", "space"),
    ("etat", "status"),
    ("extraits", "excerpts"),
    ("id", "id"),
    ("issue", "outcome"),
    ("ligne", "line"),
    ("lignes", "matching_lines"),
    ("marques", "marks"),
    ("modifications", "changes"),
    ("nom", "name"),
    ("notes", "notes"),
    ("personnes", "people"),
    ("tag", "tag"),
    ("texte", "text"),
    ("titre", "title"),
];

/// Valeurs fixes de l'issue d'une synchronisation et de l'état du chiffrement. Le texte des
/// notes, lui, n'est jamais touché.
const VALEURS: [(&str, &str); 5] =
    [("a-jour", "up-to-date"), ("local", "local"), ("clair", "none"), ("actif", "active"), ("verrouille", "locked")];

fn traduit(table: &[(&str, &str)], mot: &str) -> String {
    table.iter().find(|(francais, _)| *francais == mot).map_or(mot, |(_, anglais)| anglais).to_string()
}

/// Réponse telle qu'un script la lit : clés en anglais, à tous les niveaux.
fn en_anglais(valeur: Value) -> Value {
    match valeur {
        Value::Array(elements) => Value::Array(elements.into_iter().map(en_anglais).collect()),
        Value::Object(champs) => Value::Object(
            champs
                .into_iter()
                .map(|(cle, valeur)| {
                    let valeur = match valeur {
                        Value::String(mot) if cle == "issue" || cle == "chiffrement" => Value::String(traduit(&VALEURS, &mot)),
                        autre => en_anglais(autre),
                    };
                    (traduit(&CLES, &cle), valeur)
                })
                .collect(),
        ),
        autre => autre,
    }
}

fn verrouille(espace: &Espace) -> Erreur {
    Erreur::message(format!("espace verrouillé : la clé de « {} » manque, ouvrez Carnet pour la donner", espace.nom))
}

/// Exécute une opération Git dans le dépôt de l'espace, seule dans ce dépôt : si Carnet ou une
/// autre commande y travaille, elle attend son tour.
fn dans_depot<T>(espace: &Espace, operation: impl FnOnce(&git::Depot) -> Resultat<T>) -> Resultat<T> {
    let depot = git::depot_de(&espace.chemin);
    let _verrou = git::verrouiller(&depot.racine);
    operation(&depot)
}

fn notes_de(noeuds: &[fichiers::Noeud], chemins: &mut Vec<String>) {
    for noeud in noeuds {
        if noeud.dossier {
            notes_de(&noeud.enfants, chemins);
        } else {
            chemins.push(noeud.chemin.clone());
        }
    }
}

fn maintenant() -> chrono::NaiveDateTime {
    chrono::Local::now().naive_local()
}

fn situee(espace: &Espace, chemin: &str) -> Reponse {
    Reponse::Json(json!({ "espace": espace.id, "chemin": chemin }))
}

fn en_json(valeur: impl Serialize) -> Resultat<Reponse> {
    Ok(Reponse::Json(serde_json::to_value(valeur)?))
}

#[derive(Serialize)]
struct ActionSituee {
    espace: String,
    #[serde(flatten)]
    action: actions::Action,
}

struct Contexte<'a> {
    config: &'a Config,
    demande: Demande,
    entree: &'a mut dyn Read,
}

impl<'a> Contexte<'a> {
    fn argument(&self, rang: usize, quoi: &str) -> Resultat<&str> {
        self.demande
            .arguments
            .get(rang)
            .map(String::as_str)
            .ok_or_else(|| Erreur::message(format!("argument manquant : {quoi}")))
    }

    /// Un chemin écrit sans guillemets arrive coupé à ses espaces : mieux vaut refuser que
    /// d'agir sur son premier mot.
    fn au_plus(&self, nombre: usize) -> Resultat<()> {
        if self.demande.arguments.len() > nombre {
            return Err(Erreur::message(
                "trop d'arguments : un chemin ou un texte qui contient des espaces se met entre guillemets",
            ));
        }
        Ok(())
    }

    /// Espace nommé par `--space`, par son identifiant ou son nom, sans casse ni accents.
    fn espace_demande(&self) -> Resultat<Option<&'a Espace>> {
        let Some(voulu) = self.demande.options.get("space") else { return Ok(None) };
        let connus: Vec<(String, String)> = self.config.espaces.iter().map(|e| (e.id.clone(), e.nom.clone())).collect();
        let id = liens::espace_vise(voulu, &connus).ok_or_else(|| Erreur::message(format!("espace inconnu : {voulu}")))?;
        Ok(Some(self.config.espace(id)?))
    }

    /// Espace d'une commande qui vise une note : celui de `--space`, sinon celui que Carnet
    /// affiche, sinon le seul qui existe.
    fn espace(&self) -> Resultat<&'a Espace> {
        let config = self.config;
        let espace = match self.espace_demande()? {
            Some(espace) => espace,
            None => match (&config.espace_actif, config.espaces.as_slice()) {
                (Some(actif), _) => config.espace(actif)?,
                (None, [seul]) => seul,
                _ => return Err(Erreur::message("aucun espace choisi : ajoutez --space <nom>")),
            },
        };
        if !est_ouvert(espace) {
            return Err(verrouille(espace));
        }
        Ok(espace)
    }

    /// Espaces d'une commande qui les parcourt tous : celui de `--space`, sinon tous ceux
    /// qui sont lisibles.
    fn espaces(&self) -> Resultat<Vec<&'a Espace>> {
        match self.espace_demande()? {
            Some(_) => Ok(vec![self.espace()?]),
            None => Ok(self.config.espaces.iter().filter(|e| est_ouvert(e)).collect()),
        }
    }

    fn index(espaces: &[&Espace]) -> Index {
        let mut index = Index::default();
        for espace in espaces {
            index.indexer_espace(&espace.id, &espace.chemin);
        }
        index
    }

    /// Chemin de note donné en argument, l'extension `.md` ajoutée si elle manque.
    fn note(&self, rang: usize) -> Resultat<String> {
        let donne = self.argument(rang, "chemin de la note")?;
        let mut chemin = normaliser(donne)?;
        if chemin.is_empty() {
            return Err(Erreur::message("chemin de note invalide"));
        }
        if !est_note(&chemin) {
            chemin.push_str(".md");
        }
        Ok(chemin)
    }

    fn note_existante(&self, espace: &Espace, rang: usize) -> Resultat<String> {
        let chemin = self.note(rang)?;
        if !fichiers::resoudre(&espace.chemin, &chemin)?.is_file() {
            return Err(Erreur::message(format!("note introuvable : {chemin}")));
        }
        Ok(chemin)
    }

    /// Note ou dossier existant donné en argument. Une note peut s'écrire sans `.md`.
    fn element(&self, espace: &Espace, rang: usize) -> Resultat<String> {
        let donne = self.argument(rang, "chemin de la note ou du dossier")?;
        let chemin = normaliser(donne)?;
        // Rien d'autre qu'une note ou un dossier : un fichier voisin n'est pas l'affaire d'un script.
        let existe = |c: &str| {
            fichiers::resoudre(&espace.chemin, c).is_ok_and(|absolu| absolu.is_dir() || (est_note(c) && absolu.is_file()))
        };
        let note = format!("{chemin}.md");
        match chemin.as_str() {
            "" => Err(Erreur::message(format!("élément introuvable : {donne}"))),
            c if existe(c) => Ok(chemin),
            _ if existe(&note) => Ok(note),
            _ => Err(Erreur::message(format!("élément introuvable : {donne}"))),
        }
    }

    /// Texte à écrire : celui de l'entrée standard avec `--stdin`, sinon celui de `--text`.
    fn texte(&mut self) -> Resultat<Option<String>> {
        if !self.demande.drapeaux.iter().any(|d| d == "stdin") {
            return Ok(self.demande.options.get("text").cloned());
        }
        let mut texte = String::new();
        (&mut self.entree).take(TEXTE_MAX + 1).read_to_string(&mut texte)?;
        if texte.len() as u64 > TEXTE_MAX {
            return Err(Erreur::message("texte trop long : 2 Mo au plus"));
        }
        Ok(Some(texte))
    }

    fn texte_voulu(&mut self) -> Resultat<String> {
        self.texte()?.ok_or_else(|| {
            Erreur::message("aucun texte : donnez --text <texte>, ou --stdin pour lire l'entrée standard")
        })
    }

    // --- Lire ---

    fn lister_espaces(&self) -> Resultat<Reponse> {
        self.au_plus(0)?;
        let actif = self.config.espace_actif.as_deref();
        let espaces: Vec<Value> = self
            .config
            .espaces
            .iter()
            .map(|e| json!({ "id": e.id, "nom": e.nom, "chemin": e.chemin, "actif": actif == Some(e.id.as_str()) }))
            .collect();
        Ok(Reponse::Json(Value::Array(espaces)))
    }

    fn arbre(&self) -> Resultat<Vec<fichiers::Noeud>> {
        let racine = &self.espace()?.chemin;
        let mut arbre = fichiers::lister(racine)?;
        ordre::appliquer(racine, &mut arbre);
        Ok(arbre)
    }

    fn lister_notes(&self) -> Resultat<Reponse> {
        self.au_plus(1)?;
        let dossier = normaliser(self.demande.arguments.first().map_or("", String::as_str))?;
        let mut chemins = Vec::new();
        notes_de(&self.arbre()?, &mut chemins);
        let prefixe = format!("{dossier}/");
        let notes: Vec<Value> = chemins
            .iter()
            .filter(|c| dossier.is_empty() || c.starts_with(&prefixe))
            .map(|c| json!({ "chemin": c, "titre": liens::titre_de(c) }))
            .collect();
        Ok(Reponse::Json(Value::Array(notes)))
    }

    fn lire(&self) -> Resultat<Reponse> {
        self.au_plus(1)?;
        let espace = self.espace()?;
        let chemin = self.note_existante(espace, 0)?;
        let contenu = fichiers::lire(&espace.chemin, &chemin)?;
        if self.demande.drapeaux.iter().any(|d| d == "json") {
            return Ok(Reponse::Json(json!({ "espace": espace.id, "chemin": chemin, "contenu": contenu })));
        }
        Ok(Reponse::Texte(contenu))
    }

    fn chercher(&self) -> Resultat<Reponse> {
        self.argument(0, "mots à chercher")?;
        let limite = match self.demande.options.get("limit") {
            Some(texte) => texte.parse().map_err(|_| Erreur::message(format!("limite invalide : {texte}")))?,
            None => RESULTATS_PAR_DEFAUT,
        };
        let index = Self::index(&self.espaces()?);
        en_json(index.chercher(&self.demande.arguments.join(" "), None, limite))
    }

    fn lister_actions(&self) -> Resultat<Reponse> {
        self.au_plus(0)?;
        let mut toutes = Vec::new();
        for espace in self.espaces()? {
            // Un espace illisible (disque absent) ne masque pas les autres.
            let actions = actions::lister(&espace.chemin).unwrap_or_default();
            toutes.extend(actions.into_iter().map(|action| ActionSituee { espace: espace.id.clone(), action }));
        }
        en_json(toutes)
    }

    fn tags(&self) -> Resultat<Reponse> {
        self.au_plus(1)?;
        let index = Self::index(&self.espaces()?);
        match self.demande.arguments.first() {
            Some(tag) => en_json(index.notes_du_tag(tag.trim_start_matches('#'), None)),
            None => en_json(index.tags(None)),
        }
    }

    fn retroliens(&self) -> Resultat<Reponse> {
        self.au_plus(1)?;
        let espace = self.espace()?;
        let chemin = self.note_existante(espace, 0)?;
        // Les autres espaces peuvent citer la note par `[[espace:note]]`.
        let tous: Vec<&Espace> =
            self.config.espaces.iter().filter(|e| e.id == espace.id || est_ouvert(e)).collect();
        let connus: Vec<(String, String)> = tous.iter().map(|e| (e.id.clone(), e.nom.clone())).collect();
        en_json(Self::index(&tous).retroliens_situes(&espace.id, &connus, &chemin))
    }

    // --- Écrire ---

    /// Le texte donné fait la note. Sans texte, c'est le modèle du dossier ; avec `--template`,
    /// le modèle vient d'abord et le texte à sa suite.
    fn creer(&mut self) -> Resultat<Reponse> {
        self.au_plus(1)?;
        let espace = self.espace()?;
        let racine = &espace.chemin;
        let chemin = self.note(0)?;
        if fichiers::resoudre(racine, &chemin)?.exists() {
            return Err(Erreur::message(format!("cette note existe déjà : {chemin}")));
        }
        let (dossier, nom) = separer(&chemin);
        let voulu = self.demande.options.get("template").cloned();
        let texte = self.texte()?;
        let modele = match (&voulu, &texte) {
            (None, Some(_)) => None,
            _ => modeles::texte_pour(racine, dossier, voulu.as_deref())?,
        };
        creer_dossiers(racine, dossier)?;
        let cree = fichiers::creer_note(racine, dossier, nom)?;
        let mut contenu = modele.map(|m| modeles::remplir(&m, liens::titre_de(&cree), maintenant())).unwrap_or_default();
        if let Some(texte) = texte {
            contenu = joindre(&contenu, &texte);
        }
        if !contenu.is_empty() {
            fichiers::ecrire(racine, &cree, &contenu)?;
        }
        Ok(situee(espace, &cree))
    }

    fn ecrire(&mut self) -> Resultat<Reponse> {
        self.au_plus(1)?;
        let espace = self.espace()?;
        let chemin = self.note(0)?;
        let texte = self.texte_voulu()?;
        creer_dossiers(&espace.chemin, separer(&chemin).0)?;
        fichiers::ecrire(&espace.chemin, &chemin, &joindre("", &texte))?;
        Ok(situee(espace, &chemin))
    }

    fn ajouter(&mut self) -> Resultat<Reponse> {
        self.au_plus(1)?;
        let espace = self.espace()?;
        let chemin = self.note(0)?;
        ajouter_a(&espace.chemin, &chemin, &self.texte_voulu()?)?;
        Ok(situee(espace, &chemin))
    }

    fn journal(&mut self) -> Resultat<Reponse> {
        self.au_plus(0)?;
        let espace = self.espace()?;
        let date = self.demande.options.get("date").cloned();
        let texte = self.texte()?;
        let chemin = journal::ouvrir_au(&espace.chemin, date.as_deref(), maintenant())?;
        if let Some(texte) = texte {
            ajouter_a(&espace.chemin, &chemin, &texte)?;
        }
        Ok(situee(espace, &chemin))
    }

    /// Le texte peut suivre la commande, sans option : `carnet capture rappeler Paul`.
    fn capturer(&mut self) -> Resultat<Reponse> {
        let espace = self.espace()?;
        let texte = match self.demande.arguments.as_slice() {
            [] => self.texte_voulu()?,
            mots => mots.join(" "),
        };
        journal::capturer(&espace.chemin, &texte, maintenant())?;
        Ok(situee(espace, journal::BOITE))
    }

    fn dossier(&self) -> Resultat<Reponse> {
        self.au_plus(1)?;
        let espace = self.espace()?;
        let chemin = normaliser(self.argument(0, "chemin du dossier")?)?;
        creer_dossiers(&espace.chemin, &chemin)?;
        Ok(situee(espace, &chemin))
    }

    /// Renomme ou déplace, puis corrige ce qui désignait l'ancien chemin, comme dans Carnet.
    fn en_suivant(
        &self,
        espace: &Espace,
        chemin: &str,
        operation: impl FnOnce(&Path) -> Resultat<String>,
    ) -> Resultat<Reponse> {
        let releve = suivi::relever(&Self::index(&[espace]), &espace.id, chemin);
        let nouveau = operation(&espace.chemin)?;
        suivi::appliquer(&espace.chemin, chemin, &nouveau, Some(releve));
        Ok(situee(espace, &nouveau))
    }

    fn renommer(&self) -> Resultat<Reponse> {
        self.au_plus(2)?;
        let espace = self.espace()?;
        let chemin = self.element(espace, 0)?;
        let nom = self.argument(1, "nouveau nom")?;
        self.en_suivant(espace, &chemin, |racine| fichiers::renommer(racine, &chemin, nom))
    }

    fn deplacer(&self) -> Resultat<Reponse> {
        self.au_plus(2)?;
        let espace = self.espace()?;
        let chemin = self.element(espace, 0)?;
        let destination = normaliser(self.argument(1, "dossier de destination")?)?;
        self.en_suivant(espace, &chemin, |racine| fichiers::deplacer(racine, &chemin, &destination))
    }

    fn supprimer(&self) -> Resultat<Reponse> {
        self.au_plus(1)?;
        let espace = self.espace()?;
        let chemin = self.element(espace, 0)?;
        fichiers::supprimer(&espace.chemin, &chemin)?;
        Ok(situee(espace, &chemin))
    }

    // --- Synchroniser ---

    fn etat_synchro(&self) -> Resultat<Reponse> {
        self.au_plus(0)?;
        let espace = self.espace()?;
        let etat = dans_depot(espace, |depot| git::etat(&depot.racine))?;
        Ok(Reponse::Json(json!({ "espace": espace.id, "etat": etat })))
    }

    /// Même synchronisation que dans Carnet. Ce qu'un script ne peut pas trancher (conflit,
    /// secret trouvé, clé manquante) est un échec : rien n'est envoyé et Carnet prend le relais.
    fn synchroniser(&self) -> Resultat<Reponse> {
        self.au_plus(0)?;
        let espace = self.espace()?;
        let message = git::message_du_moment();
        let bilan = dans_depot(espace, |depot| git::synchroniser(&depot.racine, &message).map(|b| depot.situer(b)))?;
        match bilan.issue {
            git::Issue::AJour | git::Issue::Local => {
                Ok(Reponse::Json(json!({ "espace": espace.id, "issue": bilan.issue, "etat": bilan.etat })))
            }
            git::Issue::Conflit => {
                Err(Erreur::message("synchronisation arrêtée par un conflit : ouvrez Carnet pour le régler"))
            }
            git::Issue::Secrets => {
                let lieux: Vec<String> = bilan.secrets.iter().map(|s| format!("{}:{}", s.chemin, s.ligne)).collect();
                Err(Erreur::message(format!("synchronisation refusée, un secret a été trouvé : {}", lieux.join(", "))))
            }
            git::Issue::Verrouille => Err(verrouille(espace)),
        }
    }
}

fn aide() -> Reponse {
    Reponse::Texte(AIDE.to_string())
}

/// Exécute une commande : son nom, puis ses arguments et ses options.
pub fn executer(mots: &[String], config: &Config, entree: &mut dyn Read) -> Resultat<Reponse> {
    let Some((commande, suite)) = mots.split_first() else { return Ok(aide()) };
    // Les modèles d'un espace servent dans tous les autres.
    modeles::definir_espaces(config.espaces.iter().map(|e| (e.id.clone(), e.chemin.clone())).collect());
    let mut contexte = Contexte { config, demande: analyser(suite)?, entree };
    let reponse = match commande.as_str() {
        "help" | "--help" | "-h" => Ok(aide()),
        "version" | "--version" => Ok(Reponse::Texte(format!("{}\n", env!("CARGO_PKG_VERSION")))),
        "spaces" => contexte.lister_espaces(),
        "notes" => contexte.lister_notes(),
        "tree" => contexte.au_plus(0).and_then(|()| en_json(contexte.arbre()?)),
        "read" => contexte.lire(),
        "search" => contexte.chercher(),
        "actions" => contexte.lister_actions(),
        "tags" => contexte.tags(),
        "backlinks" => contexte.retroliens(),
        "create" => contexte.creer(),
        "write" => contexte.ecrire(),
        "append" => contexte.ajouter(),
        "journal" => contexte.journal(),
        "capture" => contexte.capturer(),
        "folder" => contexte.dossier(),
        "rename" => contexte.renommer(),
        "move" => contexte.deplacer(),
        "delete" => contexte.supprimer(),
        "status" => contexte.etat_synchro(),
        "sync" => contexte.synchroniser(),
        _ => Err(Erreur::message(format!("commande inconnue : {commande} (« carnet help » donne la liste)"))),
    }?;
    Ok(match reponse {
        Reponse::Json(valeur) => Reponse::Json(en_anglais(valeur)),
        texte => texte,
    })
}

/// `carnet <commande> ...` : répond à un script sans ouvrir de fenêtre. Renvoie le code de
/// sortie, ou `None` s'il faut lancer l'application (aucun argument, ou une option comme
/// `--discret`).
pub fn lancer_si_demande() -> Option<i32> {
    let mots: Vec<String> = std::env::args().skip(1).collect();
    let premier = mots.first()?;
    if premier.starts_with('-') && !DEMANDES_A_TIRET.contains(&premier.as_str()) {
        return None;
    }
    let resultat = (|| -> Resultat<Reponse> {
        // La configuration est seulement lue : une commande ne change ni les espaces ni les réglages.
        let config = config::charger(&config::dossier_config()?)?;
        langue::definir(langue::voulue(config.langue.as_deref(), langue::ORIGINE));
        executer(&mots, &config, &mut std::io::stdin().lock())
    })();
    Some(match resultat {
        Ok(reponse) => {
            let texte = match reponse {
                Reponse::Texte(texte) => texte,
                Reponse::Json(valeur) => format!("{valeur:#}\n"),
            };
            // Un lecteur qui ferme le tube avant la fin (`| head`) n'est pas une erreur.
            let mut sortie = std::io::stdout().lock();
            let _ = sortie.write_all(texte.as_bytes()).and_then(|()| sortie.flush());
            0
        }
        Err(e) => {
            eprintln!("carnet: {}", langue::erreur_en_anglais(&e.to_string()));
            1
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    struct Essai {
        _dossier: tempfile::TempDir,
        config: Config,
    }

    /// Deux espaces dans un dossier temporaire, « pro » étant celui que Carnet affiche.
    fn essai() -> Essai {
        let dossier = tempfile::tempdir().unwrap();
        let espace = |id: &str| {
            let chemin = dossier.path().join(id);
            fs::create_dir_all(&chemin).unwrap();
            Espace { id: id.into(), nom: id.into(), chemin, distant: None, icone: None }
        };
        let config = Config { espaces: vec![espace("pro"), espace("perso")], espace_actif: Some("pro".into()), ..Config::default() };
        Essai { _dossier: dossier, config }
    }

    impl Essai {
        fn racine(&self, espace: &str) -> std::path::PathBuf {
            self.config.espace(espace).unwrap().chemin.clone()
        }

        fn poser(&self, espace: &str, chemin: &str, texte: &str) {
            let fichier = self.racine(espace).join(chemin);
            fs::create_dir_all(fichier.parent().unwrap()).unwrap();
            fs::write(fichier, texte).unwrap();
        }

        fn contenu(&self, espace: &str, chemin: &str) -> String {
            fs::read_to_string(self.racine(espace).join(chemin)).unwrap()
        }

        fn lancer_avec(&self, mots: &[&str], entree: &str) -> Resultat<Reponse> {
            let mots: Vec<String> = mots.iter().map(|m| m.to_string()).collect();
            executer(&mots, &self.config, &mut entree.as_bytes())
        }

        fn json(&self, mots: &[&str]) -> Value {
            match self.lancer_avec(mots, "").unwrap() {
                Reponse::Json(valeur) => valeur,
                Reponse::Texte(texte) => panic!("texte inattendu : {texte}"),
            }
        }

        fn erreur(&self, mots: &[&str]) -> String {
            self.lancer_avec(mots, "").unwrap_err().to_string()
        }
    }

    #[test]
    fn liste_les_espaces_et_les_notes() {
        let e = essai();
        e.poser("pro", "Projets/Atlas.md", "# Atlas");
        e.poser("pro", "Accueil.md", "");
        e.poser("pro", "Projets/assets/image.md", "pas une note");
        e.poser("perso", "Courses.md", "");
        let espaces = e.json(&["spaces"]);
        assert_eq!(espaces[0]["id"], "pro");
        assert_eq!(espaces[0]["active"], true);
        assert_eq!(espaces[1]["active"], false);
        assert_eq!(
            e.json(&["notes"]),
            json!([{ "path": "Projets/Atlas.md", "title": "Atlas" }, { "path": "Accueil.md", "title": "Accueil" }])
        );
        assert_eq!(e.json(&["notes", "Projets"]), json!([{ "path": "Projets/Atlas.md", "title": "Atlas" }]));
        assert_eq!(e.json(&["notes", "--space", "Perso"]), json!([{ "path": "Courses.md", "title": "Courses" }]));
        assert_eq!(e.json(&["tree"])[0]["children"][0]["path"], "Projets/Atlas.md");
    }

    #[test]
    fn lit_une_note_avec_ou_sans_extension() {
        let e = essai();
        e.poser("pro", "Projets/Atlas.md", "# Atlas\n");
        assert_eq!(e.lancer_avec(&["read", "Projets/Atlas"], "").unwrap(), Reponse::Texte("# Atlas\n".into()));
        assert_eq!(
            e.json(&["read", "/Projets/Atlas.md", "--json"]),
            json!({ "space": "pro", "path": "Projets/Atlas.md", "content": "# Atlas\n" })
        );
        assert_eq!(e.erreur(&["read", "Absente"]), "note introuvable : Absente.md");
        assert_eq!(e.erreur(&["read", "Projets", "Atlas"]).split(" : ").next(), Some("trop d'arguments"));
    }

    #[test]
    fn ne_sort_pas_de_l_espace_et_ne_touche_pas_aux_fichiers_caches() {
        let e = essai();
        e.poser("pro", ".carnet/reglages.json", "{}");
        e.poser("perso", "Secret.md", "");
        assert_eq!(e.erreur(&["read", "../perso/Secret"]), "le nom ne peut pas commencer par un point");
        assert_eq!(e.erreur(&["write", ".carnet/reglages.json", "--text", "x"]), "le nom ne peut pas commencer par un point");
        assert_eq!(e.erreur(&["write", ".gitattributes", "--text", "x"]), "le nom ne peut pas commencer par un point");
        assert_eq!(e.erreur(&["delete", ".git"]), "le nom ne peut pas commencer par un point");
        assert_eq!(e.erreur(&["write", "assets/x", "--text", "x"]), "chemin réservé aux pièces jointes : assets/x");
        assert_eq!(e.erreur(&["delete", "/"]), "élément introuvable : /");
        e.poser("pro", "tableur.csv", "a;b");
        assert_eq!(e.erreur(&["rename", "tableur.csv", "autre"]), "élément introuvable : tableur.csv");
        assert_eq!(e.contenu("pro", ".carnet/reglages.json"), "{}");
    }

    #[test]
    fn cherche_dans_tous_les_espaces_ou_dans_un_seul() {
        let e = essai();
        e.poser("pro", "Atlas.md", "hébergement du projet\n- [ ] @paul choisir l'hébergeur (2026-12-20)\n#infra");
        e.poser("perso", "Maison.md", "hebergement des invités #infra");
        let partout = e.json(&["search", "hebergement"]);
        assert_eq!(partout.as_array().unwrap().len(), 2);
        let pro = e.json(&["search", "hébergement", "du", "projet", "--space", "pro"]);
        assert_eq!(pro.as_array().unwrap().len(), 1);
        assert_eq!(pro[0]["path"], "Atlas.md");
        assert_eq!(e.json(&["search", "hebergement", "--limit", "1"]).as_array().unwrap().len(), 1);
        assert_eq!(e.erreur(&["search", "x", "--limit", "beaucoup"]), "limite invalide : beaucoup");
        assert_eq!(
            e.json(&["actions"]),
            json!([{ "space": "pro", "path": "Atlas.md", "line": 2, "text": "@paul choisir l'hébergeur", "people": ["paul"], "due": "2026-12-20" }])
        );
        assert_eq!(e.json(&["tags"]), json!([{ "tag": "infra", "notes": 2 }]));
        assert_eq!(e.json(&["tags", "#infra", "--space", "perso"]), json!([{ "space": "perso", "path": "Maison.md" }]));
    }

    #[test]
    fn donne_les_retroliens_des_autres_espaces_aussi() {
        let e = essai();
        e.poser("pro", "Atlas.md", "");
        e.poser("pro", "Point.md", "suite de [[Atlas]]");
        e.poser("perso", "Idées.md", "voir [[pro:Atlas]]");
        assert_eq!(
            e.json(&["backlinks", "Atlas"]),
            json!([
                { "space": "pro", "path": "Point.md", "line": 1, "text": "suite de [[Atlas]]" },
                { "space": "perso", "path": "Idées.md", "line": 1, "text": "voir [[pro:Atlas]]" }
            ])
        );
    }

    #[test]
    fn cree_une_note_avec_ses_dossiers_sans_ecraser() {
        let e = essai();
        assert_eq!(e.json(&["create", "Projets/2027/Atlas", "--text", "# Atlas"]), json!({ "space": "pro", "path": "Projets/2027/Atlas.md" }));
        assert_eq!(e.contenu("pro", "Projets/2027/Atlas.md"), "# Atlas\n");
        assert_eq!(e.erreur(&["create", "Projets/2027/Atlas"]), "cette note existe déjà : Projets/2027/Atlas.md");
        // Sans texte ni modèle de dossier, la note est vide.
        e.json(&["create", "Vide"]);
        assert_eq!(e.contenu("pro", "Vide.md"), "");
        assert_eq!(e.erreur(&["create", "Autre", "--template", "inexistant"]), "modèle introuvable : inexistant");
    }

    #[test]
    fn cree_depuis_un_modele_puis_ajoute_le_texte() {
        let e = essai();
        e.poser("pro", ".carnet/modeles/fiche.md", "# {{titre}}\n");
        assert_eq!(
            e.lancer_avec(&["create", "Camille", "--template", "fiche", "--stdin"], "Arrivée en janvier").unwrap(),
            Reponse::Json(json!({ "space": "pro", "path": "Camille.md" }))
        );
        assert_eq!(e.contenu("pro", "Camille.md"), "# Camille\nArrivée en janvier\n");
    }

    #[test]
    fn ecrit_et_ajoute_du_texte() {
        let e = essai();
        e.json(&["write", "Notes/Liste", "--text", "un"]);
        assert_eq!(e.contenu("pro", "Notes/Liste.md"), "un\n");
        e.lancer_avec(&["append", "Notes/Liste", "--stdin"], "deux\n").unwrap();
        e.json(&["append", "Notes/Liste", "--text", "trois"]);
        assert_eq!(e.contenu("pro", "Notes/Liste.md"), "un\ndeux\ntrois\n");
        e.json(&["write", "Notes/Liste.md", "--text", "tout neuf"]);
        assert_eq!(e.contenu("pro", "Notes/Liste.md"), "tout neuf\n");
        assert_eq!(e.erreur(&["write", "Notes/Liste"]).split(" : ").next(), Some("aucun texte"));
        // Un texte qui commence par des tirets passe après `--`.
        e.json(&["append", "Notes/Liste", "--text", "--", "--"]);
        assert_eq!(e.erreur(&["append", "Notes/Liste", "--inconnue"]), "option inconnue : --inconnue");
        let trop = "x".repeat(TEXTE_MAX as usize + 1);
        assert_eq!(e.lancer_avec(&["write", "Trop", "--stdin"], &trop).unwrap_err().to_string(), "texte trop long : 2 Mo au plus");
    }

    #[test]
    fn ouvre_le_journal_et_capture() {
        let e = essai();
        let jour = e.json(&["journal", "--date", "2026-12-24", "--text", "- veille de fête"]);
        assert_eq!(jour, json!({ "space": "pro", "path": "Journal/2026/2026-12-24.md" }));
        assert!(e.contenu("pro", "Journal/2026/2026-12-24.md").ends_with("- veille de fête\n"));
        assert_eq!(e.erreur(&["journal", "--date", "demain"]), "date de journal invalide : demain");
        assert_eq!(e.json(&["capture", "rappeler", "Paul", "--space", "perso"]), json!({ "space": "perso", "path": "Inbox.md" }));
        assert!(e.contenu("perso", "Inbox.md").ends_with(" : rappeler Paul\n"));
        e.lancer_avec(&["capture", "--stdin"], "- [ ] une case\n").unwrap();
        assert!(e.contenu("pro", "Inbox.md").ends_with(" : - [ ] une case\n"));
    }

    #[test]
    fn renomme_et_deplace_en_corrigeant_les_liens() {
        let e = essai();
        e.poser("pro", "Atlas.md", "");
        e.poser("pro", "Point.md", "suite de [[Atlas]]");
        assert_eq!(e.json(&["rename", "Atlas", "Projet Atlas"]), json!({ "space": "pro", "path": "Projet Atlas.md" }));
        assert_eq!(e.contenu("pro", "Point.md"), "suite de [[Projet Atlas]]");
        assert_eq!(e.json(&["folder", "Projets/Archives"]), json!({ "space": "pro", "path": "Projets/Archives" }));
        assert_eq!(
            e.json(&["move", "Projet Atlas.md", "Projets/Archives"]),
            json!({ "space": "pro", "path": "Projets/Archives/Projet Atlas.md" })
        );
        assert_eq!(e.json(&["move", "Projets/Archives", "/"]), json!({ "space": "pro", "path": "Archives" }));
        assert!(e.racine("pro").join("Archives/Projet Atlas.md").is_file());
        assert_eq!(e.erreur(&["move", "Point", "Nulle part"]), "dossier introuvable : Nulle part");
        assert_eq!(e.erreur(&["delete", "Absente"]), "élément introuvable : Absente");
    }

    #[test]
    fn synchronise_un_espace_sans_depot_distant_et_bloque_un_secret() {
        let e = essai();
        e.poser("pro", "Note.md", "une note\n");
        assert_eq!(e.json(&["status"])["status"]["repository"], false);
        let bilan = e.json(&["sync"]);
        assert_eq!(bilan["outcome"], "local");
        assert_eq!(bilan["status"]["changes"], 0);
        // Le secret arrête tout : rien n'entre dans l'historique.
        e.poser("pro", "Acces.md", "token : ghp_0123456789abcdefghijklmnopqrstuvwxyzAB\n");
        assert_eq!(e.erreur(&["sync"]), "synchronisation refusée, un secret a été trouvé : Acces.md:1");
        assert_eq!(e.json(&["status"])["status"]["changes"], 1);
    }

    #[test]
    fn choisit_l_espace() {
        let mut e = essai();
        assert_eq!(e.erreur(&["notes", "--space", "ailleurs"]), "espace inconnu : ailleurs");
        assert_eq!(e.erreur(&["notes", "--space"]), "il manque une valeur après --space");
        e.config.espace_actif = None;
        assert_eq!(e.erreur(&["notes"]), "aucun espace choisi : ajoutez --space <nom>");
        e.config.espaces.truncate(1);
        assert_eq!(e.json(&["notes"]), json!([]));
    }

    #[test]
    fn repond_a_l_aide_et_refuse_une_commande_inconnue() {
        let e = essai();
        assert!(matches!(e.lancer_avec(&["help"], "").unwrap(), Reponse::Texte(t) if t.contains("carnet delete")));
        assert!(matches!(e.lancer_avec(&["--help"], "").unwrap(), Reponse::Texte(_)));
        assert_eq!(e.lancer_avec(&["version"], "").unwrap(), Reponse::Texte(format!("{}\n", env!("CARGO_PKG_VERSION"))));
        assert_eq!(e.json(&["status"])["status"]["encryption"], "none");
        assert_eq!(e.erreur(&["lirre", "Note"]), "commande inconnue : lirre (« carnet help » donne la liste)");
        for ligne in AIDE.lines() {
            assert!(ligne.chars().count() <= 96, "ligne d'aide trop longue : {ligne}");
        }
    }
}
