//! Import d'un coffre Obsidian dans un nouvel espace.
//!
//! Le coffre est seulement lu : tout est copié. Les liens `[[note]]`, les tags et l'en-tête YAML
//! ont le même sens dans les deux applications et restent tels quels. Seul est converti ce que
//! Carnet ne lit pas : les inclusions `![[...]]`, les adresses qu'Obsidian retrouve par le seul nom
//! du fichier, la taille des images, les modèles et l'emplacement des notes quotidiennes.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use chrono::NaiveDate;
use percent_encoding::percent_decode_str;
use regex::{Captures, Regex};
use serde::Serialize;

use crate::erreur::{Erreur, Resultat};
use crate::liens::{cle, dossier_de, lignes, sans_code, sans_md, titre_de, Genre};
use crate::modeles;

/// `![[cible|libellé]]` ou `[[cible|libellé]]`.
static WIKI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(!?)\[\[([^\[\]|\n]+)(?:\|([^\[\]\n]*))?\]\]").unwrap());
/// `![texte](adresse "titre")` ou `[texte](adresse)`.
static MARKDOWN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(!?)\[([^\[\]\n]*)\]\((<[^<>\n]*>|[^()<>\s]*(?:\([^()\s]*\)[^()\s]*)*)(\s+"[^"\n]*")?\)"#).unwrap());
/// Taille d'affichage d'une image : `300` ou `300x200`.
static TAILLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\d+(?:x\d+)?\s*$").unwrap());
static SCHEMA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(?:[a-z][a-z0-9+.-]*:|//)").unwrap());
static VARIABLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{\{\s*(title|date|time)\s*(?::[^{}\n]*)?\}\}").unwrap());

const IMAGES: [&str; 8] = ["png", "jpg", "jpeg", "gif", "webp", "svg", "bmp", "avif"];
/// GitHub refuse un fichier plus gros.
const TAILLE_GITHUB: u64 = 100 * 1024 * 1024;
/// Au-delà, une note n'est pas chargée en mémoire : elle est copiée telle quelle.
const TAILLE_NOTE: u64 = 20 * 1024 * 1024;
const TAILLE_REGLAGE: u64 = 1024 * 1024;

/// Ce que l'import a fait, et ce qui demande un coup d'œil.
#[derive(Serialize, Default, Debug)]
pub struct Bilan {
    pub notes: usize,
    pub pieces: usize,
    pub modeles: usize,
    /// Notes quotidiennes rangées dans le journal.
    pub journal: usize,
    /// Liens et images réécrits.
    pub liens: usize,
    /// Notes incluses dans une autre (`![[note]]`), devenues de simples liens.
    pub inclusions: usize,
    /// Liens symboliques, laissés de côté.
    pub ignores: usize,
    /// « note : fichier » des images et pièces jointes absentes du coffre.
    pub introuvables: Vec<String>,
    /// Notes qui ne sont pas du texte UTF-8, copiées telles quelles.
    pub illisibles: Vec<String>,
    /// Modèles illisibles ou trop longs, qui n'ont pas été copiés.
    pub non_repris: Vec<String>,
    /// Notes trop longues pour être converties, copiées telles quelles.
    pub demesurees: Vec<String>,
    /// Fichiers trop gros pour GitHub.
    pub trop_gros: Vec<String>,
}

/// Fichiers d'un ensemble, retrouvés par leur nom comme le font Obsidian et Carnet.
struct Annuaire {
    par_nom: HashMap<String, Vec<(String, String)>>,
}

impl Annuaire {
    fn nouveau<'a>(chemins: impl Iterator<Item = &'a str>) -> Self {
        let mut par_nom: HashMap<String, Vec<(String, String)>> = HashMap::new();
        for chemin in chemins {
            let complet = cle(chemin);
            let nom = complet.rsplit('/').next().unwrap_or(&complet).to_string();
            par_nom.entry(nom).or_default().push((complet, chemin.to_string()));
        }
        Annuaire { par_nom }
    }

    /// Fichier que désigne `cible` (nom, ou fin de chemin) depuis le dossier `depuis`, avec la
    /// préférence de `liens::resoudre` : chemin complet, même dossier, puis le plus près de la racine.
    fn trouver(&self, cible: &str, depuis: &str) -> Option<&str> {
        let voulue = cle(cible.trim().trim_start_matches('/'));
        let memes = self.par_nom.get(voulue.rsplit('/').next()?)?;
        let fin = format!("/{voulue}");
        memes
            .iter()
            .filter(|(complet, _)| *complet == voulue || complet.ends_with(&fin))
            .min_by_key(|(complet, c)| (voulue.contains('/') && *complet != voulue, dossier_de(c) != depuis, c.matches('/').count(), c))
            .map(|(_, chemin)| chemin.as_str())
    }
}

/// Chemin dans le coffre d'une adresse relative au dossier `depuis`. `None` si elle en sort.
fn joindre(depuis: &str, adresse: &str) -> Option<String> {
    let mut parties: Vec<&str> = if adresse.starts_with('/') { vec![] } else { depuis.split('/').filter(|p| !p.is_empty()).collect() };
    for partie in adresse.split('/') {
        match partie {
            "" | "." => {}
            ".." => {
                parties.pop()?;
            }
            p => parties.push(p),
        }
    }
    Some(parties.join("/"))
}

/// Adresse de `cible` écrite depuis le dossier `depuis`, encodée comme le fait l'éditeur.
fn adresse(depuis: &str, cible: &str) -> String {
    let de: Vec<&str> = depuis.split('/').filter(|p| !p.is_empty()).collect();
    let vers: Vec<&str> = cible.split('/').collect();
    let communs = de.iter().zip(&vers[..vers.len() - 1]).take_while(|(a, b)| a == b).count();
    let chemin = [vec![".."; de.len() - communs], vers[communs..].to_vec()].concat().join("/");
    let mut sortie = String::with_capacity(chemin.len());
    encoder(&chemin, &mut sortie);
    sortie
}

/// Encode ce qui aurait un autre sens dans une adresse : `%` et `#` ; `|`, qui couperait une cellule
/// de tableau ; `:`, qui ferait d'un fichier nommé « https:exemple » une adresse du web ; un saut de
/// ligne ou une parenthèse, qui sortirait du lien.
fn encoder(texte: &str, sortie: &mut String) {
    for c in texte.chars() {
        if " ()<>%#?|:\\".contains(c) || c.is_ascii_control() {
            sortie.push_str(&format!("%{:02X}", c as u32));
        } else {
            sortie.push(c);
        }
    }
}

/// Plan de l'import : où va chaque fichier du coffre.
struct Plan {
    /// Ancien chemin vers nouveau chemin, modèles exceptés.
    places: BTreeMap<String, String>,
    /// Modèles : ancien chemin vers nom du modèle.
    modeles: BTreeMap<String, String>,
    journal: usize,
    avant: Annuaire,
    apres: Annuaire,
}

fn est_note(chemin: &str) -> bool {
    sans_md(chemin).len() != chemin.len()
}

/// Réglage d'un module d'Obsidian, `None` s'il est absent.
fn reglage(coffre: &Path, fichier: &str, nom: &str) -> Option<String> {
    let chemin = coffre.join(".obsidian").join(fichier);
    // Un tube ou un lien vers un fichier sans fin bloquerait la lecture.
    if !chemin.symlink_metadata().ok().is_some_and(|i| i.is_file() && i.len() <= TAILLE_REGLAGE) {
        return None;
    }
    let texte = fs::read_to_string(chemin).ok()?;
    let valeur: serde_json::Value = serde_json::from_str(&texte).ok()?;
    Some(valeur.get(nom)?.as_str()?.trim_matches('/').to_string()).filter(|v| !v.is_empty())
}

fn sous(chemin: &str, dossier: &str) -> bool {
    chemin.strip_prefix(dossier).is_some_and(|reste| reste.starts_with('/'))
}

/// Premier chemin libre : « a.md », « a 2.md »... Les Mac ne distinguent pas la casse.
fn libre(pris: &mut HashSet<String>, voulu: String) -> String {
    let (base, extension) = match voulu.rfind('.').filter(|i| *i > voulu.rfind('/').map_or(0, |j| j + 1)) {
        Some(i) => voulu.split_at(i),
        None => (voulu.as_str(), ""),
    };
    let (mut choisi, mut n) = (voulu.clone(), 2);
    while !pris.insert(cle(&choisi)) {
        choisi = format!("{base} {n}{extension}");
        n += 1;
    }
    choisi
}

/// Place d'une note quotidienne dans le journal de Carnet, si c'en est une.
fn place_du_journal(note: &str, quotidien: Option<&str>) -> Option<String> {
    let range = match quotidien {
        Some(dossier) => sous(note, dossier),
        None => !note.contains('/'),
    };
    let titre = titre_de(note);
    let date = NaiveDate::parse_from_str(titre, "%Y-%m-%d").ok().filter(|d| range && d.format("%Y-%m-%d").to_string() == titre)?;
    Some(format!("Journal/{}/{titre}.md", date.format("%Y")))
}

impl Plan {
    fn etablir(coffre: &Path, fichiers: &[String]) -> Plan {
        let dossier_modeles = reglage(coffre, "templates.json", "folder");
        let quotidien = reglage(coffre, "daily-notes.json", "folder");
        let (modeles_trouves, reste): (Vec<&String>, Vec<&String>) =
            fichiers.iter().partition(|f| est_note(f) && dossier_modeles.as_deref().is_some_and(|d| sous(f, d)));
        let (notes, pieces): (Vec<&String>, Vec<&String>) = reste.into_iter().partition(|f| est_note(f));

        // Les notes restées à leur place d'abord : une note quotidienne ne prend la place de personne.
        let mut pris: HashSet<String> = notes.iter().map(|n| cle(n)).collect();
        let mut places = BTreeMap::new();
        let mut journal = 0;
        for note in &notes {
            let place = place_du_journal(note, quotidien.as_deref()).filter(|p| pris.insert(cle(p)));
            journal += usize::from(place.is_some());
            places.insert(note.to_string(), place.unwrap_or_else(|| note.to_string()));
        }
        for place in places.values_mut() {
            // Carnet cache les dossiers `assets` : une note n'y serait plus visible.
            if dossier_de(place).split('/').any(|p| p == "assets") {
                let parties: Vec<&str> = place.split('/').map(|p| if p == "assets" { "assets (notes)" } else { p }).collect();
                *place = libre(&mut pris, parties.join("/"));
            }
        }

        // Dossiers qui gardent des notes, à toute profondeur.
        let mut avec_notes: BTreeSet<&str> = BTreeSet::new();
        for place in places.values() {
            let mut dossier = dossier_de(place);
            while !dossier.is_empty() && avec_notes.insert(dossier) {
                dossier = dossier_de(dossier);
            }
        }
        let places_des_pieces: Vec<(String, String)> =
            pieces.iter().map(|p| (p.to_string(), libre(&mut pris, place_de_piece(p, &avec_notes)))).collect();
        places.extend(places_des_pieces);

        // Les modèles d'un espace servent dans tous : aucun ne remplace un modèle fourni.
        let mut noms: HashSet<String> = modeles::fournis().iter().map(|(nom, _)| cle(nom)).collect();
        let modeles = modeles_trouves.iter().map(|m| (m.to_string(), libre(&mut noms, titre_de(m).replace('.', "-")))).collect();

        let avant = Annuaire::nouveau(places.keys().map(String::as_str));
        let apres = Annuaire::nouveau(places.values().map(String::as_str));
        Plan { places, modeles, journal, avant, apres }
    }

    /// Fichier du coffre visé par une cible de lien `[[...]]`, note d'abord.
    fn viser(&self, cible: &str, depuis: &str) -> Option<&str> {
        let complet = if cible.starts_with("./") || cible.starts_with("../") { joindre(depuis, cible)? } else { cible.to_string() };
        self.avant
            .trouver(&format!("{}.md", sans_md(&complet)), depuis)
            .or_else(|| self.avant.trouver(&complet, depuis))
    }

    /// Fichier du coffre visé par une adresse Markdown : relative, puis depuis la racine, puis par son nom.
    fn viser_adresse(&self, cible: &str, depuis: &str) -> Option<&str> {
        let exact = |chemin: String| self.places.get_key_value(&chemin).map(|(ancien, _)| ancien.as_str());
        joindre(depuis, cible).and_then(exact).or_else(|| joindre("", cible).and_then(exact)).or_else(|| self.viser(cible, depuis))
    }
}

/// Place d'une pièce jointe. Un dossier sans aucune note apparaîtrait vide dans l'arborescence :
/// il va dans le dossier `assets` voisin, que Carnet ne montre pas.
fn place_de_piece(piece: &str, avec_notes: &BTreeSet<&str>) -> String {
    let dossier = dossier_de(piece);
    if dossier.split('/').any(|p| p == "assets") {
        return piece.to_string();
    }
    let mut fins = dossier.match_indices('/').map(|(i, _)| i).chain((!dossier.is_empty()).then_some(dossier.len()));
    match fins.find(|fin| !avec_notes.contains(&piece[..*fin])) {
        Some(fin) => match piece[..fin].rfind('/') {
            Some(i) => format!("{}/assets{}", &piece[..i], &piece[i..]),
            None => format!("assets/{piece}"),
        },
        None => piece.to_string(),
    }
}

/// Conversion d'une note : elle était à `ancien`, elle sera à `nouveau`.
struct Conversion<'a> {
    plan: &'a Plan,
    ancien: &'a str,
    nouveau: &'a str,
    bilan: &'a mut Bilan,
}

impl Conversion<'_> {
    fn texte(&mut self, texte: &str) -> String {
        let mut sortie = String::with_capacity(texte.len());
        for (genre, ligne) in lignes(texte) {
            if genre != Genre::Texte || !ligne.contains('[') {
                sortie.push_str(ligne);
                continue;
            }
            // Les adresses d'abord : celles que produit la seconde passe sont déjà les bonnes.
            let ligne = self.remplacer(ligne, &MARKDOWN, Self::markdown);
            sortie.push_str(&self.remplacer(&ligne, &WIKI, Self::wiki));
        }
        sortie
    }

    /// Remplace chaque lien hors du code en ligne ; `None` le laisse tel quel.
    fn remplacer(&mut self, ligne: &str, motif: &Regex, f: fn(&mut Self, &[&str], bool) -> Option<String>) -> String {
        let nue = sans_code(ligne);
        let tableau = ligne.trim_start().starts_with('|');
        let mut sortie = String::with_capacity(ligne.len());
        let mut curseur = 0;
        for trouve in motif.captures_iter(&nue) {
            let entier = trouve.get(0).unwrap().range();
            // Les positions viennent de la ligne sans code, le texte de la vraie ligne.
            let groupes: Vec<&str> = trouve.iter().skip(1).map(|g| g.map_or("", |g| &ligne[g.range()])).collect();
            if let Some(nouveau) = f(self, &groupes, tableau) {
                sortie.push_str(&ligne[curseur..entier.start]);
                sortie.push_str(&nouveau);
                curseur = entier.end;
                self.bilan.liens += 1;
            }
        }
        sortie.push_str(&ligne[curseur..]);
        sortie
    }

    fn introuvable(&mut self, cible: &str) {
        self.bilan.introuvables.push(format!("{} : {cible}", sans_md(self.nouveau)));
    }

    fn wiki(&mut self, groupes: &[&str], tableau: bool) -> Option<String> {
        let inclus = groupes[0] == "!";
        // Dans un tableau, la barre du libellé est échappée : `[[note\|libellé]]`.
        let brut = groupes[1].strip_suffix('\\').unwrap_or(groupes[1]);
        let (cible, ancre) = brut.find('#').map_or((brut, ""), |i| brut.split_at(i));
        let cible = cible.trim();
        if cible.is_empty() {
            return None;
        }
        let plan = self.plan;
        let Some(fichier) = plan.viser(cible, dossier_de(self.ancien)) else {
            if inclus {
                self.introuvable(cible);
            }
            return None;
        };
        let place = &plan.places[fichier];
        let libelle = groupes[2];
        if est_note(fichier) {
            return self.vers_note(inclus, cible, ancre, libelle, place, tableau);
        }
        let nom = place.rsplit('/').next().unwrap_or(place);
        let adresse = adresse(dossier_de(self.nouveau), place);
        let extension = nom.rsplit('.').next().unwrap_or("").to_lowercase();
        let image = inclus && IMAGES.contains(&extension.as_str());
        let texte = libelle.split('|').map(|l| l.trim_end_matches('\\')).find(|l| !l.trim().is_empty() && !(inclus && TAILLE.is_match(l)));
        let mut suite = String::new();
        if let Some(ancre) = ancre.strip_prefix('#') {
            suite.push('#');
            encoder(ancre, &mut suite);
        }
        Some(if image {
            let defaut = nom.rsplit_once('.').map_or(nom, |(base, _)| base);
            format!("![{}]({adresse})", texte.unwrap_or(defaut))
        } else {
            format!("[{}]({adresse}{suite})", texte.unwrap_or(nom))
        })
    }

    fn vers_note(&mut self, inclus: bool, cible: &str, ancre: &str, libelle: &str, place: &str, tableau: bool) -> Option<String> {
        self.bilan.inclusions += usize::from(inclus);
        let barre = if tableau { "\\|" } else { "|" };
        // Carnet mènera-t-il à la même note ? Sinon, le lien donne son chemin complet.
        let mene = self.plan.apres.trouver(&format!("{}.md", sans_md(cible)), dossier_de(self.nouveau));
        if mene == Some(place) {
            let suite = if libelle.is_empty() { String::new() } else { format!("{barre}{libelle}") };
            return inclus.then(|| format!("[[{cible}{ancre}{suite}]]"));
        }
        let libelle = if libelle.is_empty() { titre_de(place) } else { libelle };
        Some(format!("[[{}{ancre}{barre}{libelle}]]", sans_md(place)))
    }

    fn markdown(&mut self, groupes: &[&str], _tableau: bool) -> Option<String> {
        let image = groupes[0] == "!";
        // `![texte|300](image.png)` : la taille finirait dans le texte de l'image.
        let texte = match groupes[1].rsplit_once('|') {
            Some((texte, taille)) if image && TAILLE.is_match(taille) => texte.trim_end_matches('\\'),
            _ => groupes[1],
        };
        let ecrite = groupes[2].trim_start_matches('<').trim_end_matches('>');
        let nouvelle = if ecrite.is_empty() || SCHEMA.is_match(ecrite) { None } else { self.readresser(ecrite, image) };
        if nouvelle.is_none() && texte == groupes[1] {
            return None;
        }
        Some(format!("{}[{texte}]({}{})", groupes[0], nouvelle.as_deref().unwrap_or(groupes[2]), groupes[3]))
    }

    /// Nouvelle adresse d'un fichier du coffre, ou `None` si celle qui est écrite reste juste.
    fn readresser(&mut self, ecrite: &str, image: bool) -> Option<String> {
        let (chemin, ancre) = ecrite.find('#').map_or((ecrite, ""), |i| ecrite.split_at(i));
        let chemin = percent_decode_str(chemin).decode_utf8().ok()?;
        if chemin.is_empty() {
            return None;
        }
        let plan = self.plan;
        let Some(fichier) = plan.viser_adresse(&chemin, dossier_de(self.ancien)) else {
            if image {
                self.introuvable(&chemin);
            }
            return None;
        };
        let place = &plan.places[fichier];
        let depuis = dossier_de(self.nouveau);
        (joindre(depuis, &chemin).as_ref() != Some(place)).then(|| format!("{}{ancre}", adresse(depuis, place)))
    }
}

/// Variables des modèles d'Obsidian, dans l'écriture de Carnet. Un format de date est abandonné.
fn convertir_modele(texte: &str) -> String {
    VARIABLE
        .replace_all(texte, |c: &Captures| match &c[1] {
            "title" => "{{titre}}",
            "date" => "{{date}}",
            _ => "{{heure}}",
        })
        .into_owned()
}

/// Fichiers visibles du coffre, en chemins relatifs. Les liens symboliques sont comptés, pas suivis.
fn parcourir(coffre: &Path, dossier: &Path, trouves: &mut Vec<String>, bilan: &mut Bilan) -> Resultat<()> {
    for entree in fs::read_dir(dossier)? {
        let entree = entree?;
        if entree.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let genre = entree.file_type()?;
        if genre.is_symlink() {
            bilan.ignores += 1;
        } else if genre.is_dir() {
            parcourir(coffre, &entree.path(), trouves, bilan)?;
        } else if genre.is_file() {
            trouves.push(crate::fichiers::relatif(coffre, &entree.path()));
        }
    }
    Ok(())
}

/// Vérifie les deux dossiers avant d'écrire quoi que ce soit.
fn verifier(coffre: &Path, destination: &Path) -> Resultat<()> {
    if !coffre.join(".obsidian").is_dir() {
        return Err(Erreur::message("ce dossier n'est pas un coffre Obsidian : choisissez celui qui contient le dossier caché .obsidian"));
    }
    if destination.symlink_metadata().is_ok() && fs::read_dir(destination)?.next().is_some() {
        return Err(Erreur::message("le dossier du nouvel espace doit être vide ou ne pas exister"));
    }
    let mut existant = destination;
    while !existant.exists() {
        existant = existant.parent().ok_or_else(|| Erreur::message("le chemin de l'espace doit être absolu"))?;
    }
    if existant.canonicalize()?.starts_with(coffre.canonicalize()?) {
        return Err(Erreur::message("le nouvel espace ne peut pas être rangé dans le coffre Obsidian"));
    }
    Ok(())
}

/// Copie en cours : ce qu'elle a créé, pour pouvoir le retirer sans toucher au reste.
struct Copie<'a> {
    coffre: &'a Path,
    destination: &'a Path,
    crees: Vec<PathBuf>,
}

impl Copie<'_> {
    /// Fichier neuf de l'espace : ni écrasement, ni lien suivi. Il garde de l'original la date, la
    /// marque « téléchargé d'Internet » et les droits de lecture, jamais celui de s'exécuter.
    fn creer(&mut self, relatif: &str, original: &str, remplir: impl FnOnce(&mut fs::File) -> std::io::Result<()>) -> Resultat<()> {
        crate::fichiers::creer_dossiers(self.destination, dossier_de(relatif))?;
        let chemin = crate::fichiers::resoudre(self.destination, relatif)?;
        let mut fichier = fs::OpenOptions::new().write(true).create_new(true).open(&chemin)?;
        self.crees.push(chemin.clone());
        let source = self.coffre.join(original);
        let infos = fs::metadata(&source)?;
        // Avant le contenu : un fichier privé ne doit être lisible à aucun moment.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fichier.set_permissions(fs::Permissions::from_mode(infos.permissions().mode() & 0o644 | 0o600))?;
        }
        remplir(&mut fichier)?;
        if let Ok(date) = infos.modified() {
            fichier.set_modified(date)?;
        }
        drop(fichier);
        garder_la_quarantaine(&source, &chemin)
    }

    fn tout(&mut self, plan: &Plan, bilan: &mut Bilan) -> Resultat<()> {
        for (ancien, nouveau) in &plan.places {
            let source = self.coffre.join(ancien);
            let taille = fs::metadata(&source)?.len();
            if taille > TAILLE_GITHUB {
                bilan.trop_gros.push(nouveau.clone());
            }
            let note = est_note(ancien);
            *if note { &mut bilan.notes } else { &mut bilan.pieces } += 1;
            if !note || taille > TAILLE_NOTE {
                if note {
                    bilan.demesurees.push(nouveau.clone());
                }
                self.creer(nouveau, ancien, |f| std::io::copy(&mut fs::File::open(&source)?, f).map(drop))?;
                continue;
            }
            let octets = match String::from_utf8(fs::read(&source)?) {
                Ok(texte) => Conversion { plan, ancien, nouveau, bilan: &mut *bilan }.texte(&texte).into_bytes(),
                Err(e) => {
                    bilan.illisibles.push(nouveau.clone());
                    e.into_bytes()
                }
            };
            self.creer(nouveau, ancien, |f| f.write_all(&octets))?;
        }
        self.modeles(plan, bilan)
    }

    fn modeles(&mut self, plan: &Plan, bilan: &mut Bilan) -> Resultat<()> {
        for (ancien, nom) in &plan.modeles {
            let source = self.coffre.join(ancien);
            if fs::metadata(&source)?.len() > TAILLE_NOTE {
                bilan.non_repris.push(ancien.clone());
                continue;
            }
            let Ok(texte) = String::from_utf8(fs::read(&source)?) else {
                bilan.non_repris.push(ancien.clone());
                continue;
            };
            bilan.modeles += 1;
            let chemin = format!("{}/{nom}.md", modeles::DOSSIER);
            self.creer(&chemin, ancien, |f| f.write_all(convertir_modele(&texte).as_bytes()))?;
        }
        Ok(())
    }

    /// Retire les fichiers créés, puis leurs dossiers s'ils sont vides : un fichier arrivé
    /// d'ailleurs entre-temps reste à sa place.
    fn annuler(&self, existait: bool) {
        for fichier in &self.crees {
            let _ = fs::remove_file(fichier);
        }
        for fichier in &self.crees {
            let mut dossier = fichier.parent();
            while let Some(d) = dossier.filter(|d| d.starts_with(self.destination) && (!existait || *d != self.destination)) {
                if fs::remove_dir(d).is_err() {
                    break;
                }
                dossier = d.parent();
            }
        }
        if !existait {
            let _ = fs::remove_dir(self.destination);
        }
    }
}

/// Sans cette marque, macOS et Windows n'avertiraient plus à l'ouverture d'un programme reçu.
fn garder_la_quarantaine(source: &Path, copie: &Path) -> Resultat<()> {
    #[cfg(target_os = "macos")]
    {
        const MARQUE: &str = "com.apple.quarantine";
        if let Some(valeur) = xattr::get(source, MARQUE)? {
            xattr::set(copie, MARQUE, &valeur)?;
        }
    }
    #[cfg(windows)]
    {
        let flux = |chemin: &Path| {
            let mut nom = chemin.as_os_str().to_owned();
            nom.push(":Zone.Identifier");
            PathBuf::from(nom)
        };
        if let Ok(valeur) = fs::read(flux(source)) {
            fs::OpenOptions::new().write(true).create(true).truncate(true).open(flux(copie))?.write_all(&valeur)?;
        }
    }
    let _ = (source, copie);
    Ok(())
}

/// Copie le coffre dans `destination`, dossier vide ou absent. En cas d'échec, la copie commencée
/// est retirée ; le coffre, lui, n'est jamais modifié.
pub fn importer(coffre: &Path, destination: &Path) -> Resultat<Bilan> {
    verifier(coffre, destination)?;
    let mut bilan = Bilan::default();
    let mut fichiers = Vec::new();
    parcourir(coffre, coffre, &mut fichiers, &mut bilan)?;
    let plan = Plan::etablir(coffre, &fichiers);
    bilan.journal = plan.journal;
    let existait = destination.exists();
    fs::create_dir_all(destination)?;
    let mut copie = Copie { coffre, destination, crees: Vec::new() };
    if let Err(e) = copie.tout(&plan, &mut bilan) {
        copie.annuler(existait);
        return Err(Erreur::message(format!("import interrompu, rien n'a été gardé : {e}")));
    }
    Ok(bilan)
}
