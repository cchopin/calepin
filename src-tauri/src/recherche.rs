//! Recherche plein texte : un index en mémoire, reconstruit au démarrage et tenu à jour à chaque
//! enregistrement. La recherche ignore la casse et les accents, et trouve aussi des fragments
//! (`sys.datab` trouve `sys.databases`), ce qui convient aux notes techniques.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

use serde::Serialize;

use crate::liens::{self, Lien};

const TAILLE_MAX: u64 = 2 * 1024 * 1024;
const EXTRAITS_MAX: usize = 3;
const LARGEUR_EXTRAIT: usize = 160;
const MARGE_EXTRAIT: usize = 40;

/// Minuscule sans accent. Chaque caractère en donne exactement un : les positions se correspondent.
fn plier_caractere(c: char) -> char {
    let c = c.to_lowercase().next().unwrap_or(c);
    match c {
        'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' => 'a',
        'ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        'ý' | 'ÿ' => 'y',
        '\u{2019}' => '\'',
        '\u{a0}' | '\u{202f}' => ' ',
        autre => autre,
    }
}

pub fn plier(texte: &str) -> String {
    texte.chars().map(plier_caractere).collect()
}

/// Mots de la requête, pliés. Des guillemets gardent une expression entière.
pub fn termes(requete: &str) -> Vec<String> {
    let mut termes = Vec::new();
    let mut courant = String::new();
    let mut entre_guillemets = false;
    for c in plier(requete).chars() {
        match c {
            '"' => {
                entre_guillemets = !entre_guillemets;
                if !entre_guillemets && !courant.trim().is_empty() {
                    termes.push(courant.trim().to_string());
                    courant.clear();
                }
            }
            c if c.is_whitespace() && !entre_guillemets => {
                if !courant.is_empty() {
                    termes.push(std::mem::take(&mut courant));
                }
            }
            c => courant.push(c),
        }
    }
    if !courant.trim().is_empty() {
        termes.push(courant.trim().to_string());
    }
    termes.dedup();
    termes
}

struct Ligne {
    texte: String,
    pliee: String,
}

struct Note {
    lignes: Vec<Ligne>,
    chemin_plie: String,
    modifie: u64,
    liens: Vec<Lien>,
    tags: Vec<String>,
}

impl Note {
    fn nouvelle(chemin: &str, texte: &str, modifie: u64) -> Self {
        Note {
            lignes: texte
                .lines()
                .map(|l| Ligne {
                    texte: l.to_string(),
                    pliee: plier(l),
                })
                .collect(),
            chemin_plie: plier(chemin.trim_end_matches(".md")),
            modifie,
            liens: liens::extraire(texte),
            tags: liens::tags(texte),
        }
    }
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Extrait {
    /// Numéro de ligne dans la note, à partir de 1.
    pub ligne: usize,
    pub texte: String,
    /// Passages à mettre en évidence dans `texte`, en unités UTF-16 (début, fin).
    pub marques: Vec<(usize, usize)>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Resultat {
    pub espace: String,
    pub chemin: String,
    pub extraits: Vec<Extrait>,
    /// Nombre de lignes de la note qui contiennent au moins un mot cherché.
    pub lignes: usize,
}

#[derive(Serialize, Debug, PartialEq, Clone)]
pub struct NoteListee {
    pub espace: String,
    pub chemin: String,
}

/// Positions, en caractères, des occurrences des termes dans une ligne pliée. Fusionnées et triées.
fn occurrences(pliee: &str, termes: &[String]) -> Vec<(usize, usize)> {
    let mut plages: Vec<(usize, usize)> = Vec::new();
    for terme in termes {
        let longueur = terme.chars().count();
        for (octet, _) in pliee.match_indices(terme.as_str()) {
            let debut = pliee[..octet].chars().count();
            plages.push((debut, debut + longueur));
        }
    }
    plages.sort_unstable();
    let mut fusion: Vec<(usize, usize)> = Vec::new();
    for (debut, fin) in plages {
        match fusion.last_mut() {
            Some(derniere) if debut <= derniere.1 => derniere.1 = derniere.1.max(fin),
            _ => fusion.push((debut, fin)),
        }
    }
    fusion
}

fn extrait(numero: usize, ligne: &Ligne, plages: &[(usize, usize)]) -> Extrait {
    let caracteres: Vec<char> = ligne.texte.chars().collect();
    let premier = plages.first().map(|p| p.0).unwrap_or(0);
    let debut = if caracteres.len() <= LARGEUR_EXTRAIT {
        0
    } else {
        premier.saturating_sub(MARGE_EXTRAIT)
    };
    let fin = (debut + LARGEUR_EXTRAIT).min(caracteres.len());
    let prefixe = if debut > 0 { "…" } else { "" };
    let suffixe = if fin < caracteres.len() { "…" } else { "" };
    let utf16 = |jusque: usize| -> usize {
        prefixe.encode_utf16().count()
            + caracteres[debut..jusque]
                .iter()
                .map(|c| c.len_utf16())
                .sum::<usize>()
    };
    let marques = plages
        .iter()
        .filter(|(d, f)| *d < fin && *f > debut)
        .map(|(d, f)| (utf16((*d).max(debut)), utf16((*f).min(fin))))
        .collect();
    let texte: String = caracteres[debut..fin].iter().collect();
    Extrait {
        ligne: numero,
        texte: format!("{prefixe}{texte}{suffixe}"),
        marques,
    }
}

#[derive(Default)]
pub struct Index {
    notes: BTreeMap<(String, String), Note>,
}

/// Note qui cite une autre note par un lien `[[...]]`.
#[derive(Serialize, Debug, PartialEq)]
pub struct Retrolien {
    pub chemin: String,
    pub ligne: usize,
    pub texte: String,
}

/// Ligne d'une note qui cite le titre d'une autre note sans lien `[[...]]`.
#[derive(Serialize, Debug, PartialEq)]
pub struct Mention {
    pub chemin: String,
    pub ligne: usize,
    pub texte: String,
    /// Place du titre dans la ligne, en caractères.
    pub debut: usize,
    pub fin: usize,
}

const MENTIONS_MAX: usize = 100;

/// Plages d'une ligne où un titre cité ne doit pas devenir un lien : liens `[[...]]`, code entre
/// accents graves, liens et images Markdown, adresses web. En caractères.
fn plages_protegees(ligne: &[char]) -> Vec<(usize, usize)> {
    let mut plages = Vec::new();
    let suite =
        |de: usize, motif: &[char]| (de..ligne.len()).find(|&i| ligne[i..].starts_with(motif));
    let mut i = 0;
    while i < ligne.len() {
        let fin = if ligne[i..].starts_with(&['[', '[']) {
            suite(i + 2, &[']', ']']).map(|f| f + 2)
        } else if ligne[i] == '`' {
            suite(i + 1, &['`']).map(|f| f + 1)
        } else if ligne[i] == '[' {
            // Lien ou image Markdown : le libellé et l'adresse sont protégés ensemble.
            suite(i + 1, &[']'])
                .filter(|f| ligne.get(f + 1) == Some(&'('))
                .and_then(|f| suite(f + 2, &[')']))
                .map(|f| f + 1)
        } else if ligne[i..].starts_with(&['h', 't', 't', 'p']) {
            Some(
                (i..ligne.len())
                    .find(|&j| ligne[j].is_whitespace())
                    .unwrap_or(ligne.len()),
            )
        } else {
            None
        };
        match fin {
            Some(fin) => {
                plages.push((i, fin));
                i = fin;
            }
            None => i += 1,
        }
    }
    plages
}

/// Première citation du titre (plié) dans une ligne pliée, en mot entier et hors des plages protégées.
fn citation(pliee: &[char], titre: &[char]) -> Option<(usize, usize)> {
    if titre.is_empty() || pliee.len() < titre.len() {
        return None;
    }
    let protegees = plages_protegees(pliee);
    (0..=pliee.len() - titre.len()).find_map(|debut| {
        let fin = debut + titre.len();
        // Ni au milieu d'un mot, ni dans un mot composé, un tag, un chemin ou une adresse.
        let colle = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-');
        let entier = (debut == 0 || !(colle(pliee[debut - 1]) || matches!(pliee[debut - 1], '#' | '/' | '\\' | '@' | '.')))
            && (fin == pliee.len() || !(colle(pliee[fin]) || pliee[fin] == '/' || pliee[fin] == '@'))
            // Un point ne colle que s'il est suivi d'une lettre (`titre.conf`), pas en fin de phrase.
            && !(fin + 1 < pliee.len() && pliee[fin] == '.' && pliee[fin + 1].is_alphanumeric());
        (pliee[debut..fin] == *titre && entier && !protegees.iter().any(|(d, f)| debut < *f && fin > *d)).then_some((debut, fin))
    })
}

/// Remplace, dans le texte d'une note, la citation d'un titre par un lien vers `cible`. La ligne
/// doit toujours citer le titre à cet endroit, sinon rien n'est changé (`None`).
pub fn lier(
    texte: &str,
    ligne: usize,
    debut: usize,
    fin: usize,
    titre: &str,
    cible: &str,
) -> Option<String> {
    let mut decalage = 0;
    for (numero, entiere) in texte.split_inclusive('\n').enumerate() {
        if numero + 1 != ligne {
            decalage += entiere.len();
            continue;
        }
        let contenu = entiere.trim_end_matches(['\n', '\r']);
        let caracteres: Vec<char> = contenu.chars().collect();
        let pliee: Vec<char> = plier(contenu).chars().collect();
        let voulu: Vec<char> = plier(titre.trim()).chars().collect();
        if fin > caracteres.len() || debut >= fin || pliee[debut..fin] != *voulu {
            return None;
        }
        // La citation retenue est la même que celle qui a été montrée.
        if citation(&pliee, &voulu) != Some((debut, fin)) {
            return None;
        }
        let ecrit: String = caracteres[debut..fin].iter().collect();
        // Dans un tableau, la barre d'un lien avec libellé est échappée.
        let barre = if contenu.trim_start().starts_with('|') {
            "\\|"
        } else {
            "|"
        };
        let lien = if ecrit == cible {
            format!("[[{cible}]]")
        } else {
            format!("[[{cible}{barre}{ecrit}]]")
        };
        let octet =
            |n: usize| decalage + caracteres[..n].iter().map(|c| c.len_utf8()).sum::<usize>();
        return Some(format!(
            "{}{lien}{}",
            &texte[..octet(debut)],
            &texte[octet(fin)..]
        ));
    }
    None
}

#[derive(Serialize, Debug, PartialEq)]
pub struct TagCompte {
    pub tag: String,
    /// Nombre de notes qui portent le tag.
    pub notes: usize,
}

/// Vrai pour une note de l'arborescence : ni dossier caché (`.carnet`), ni `assets`.
pub fn est_visible(relatif: &str) -> bool {
    relatif
        .split('/')
        .all(|partie| !partie.starts_with('.') && partie != "assets")
}

fn date_de_modification(chemin: &Path) -> u64 {
    fs::metadata(chemin)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|d| d.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl Index {
    pub fn taille(&self) -> usize {
        self.notes.len()
    }

    /// Remplace le texte indexé d'une note.
    pub fn definir(&mut self, espace: &str, chemin: &str, texte: &str, modifie: u64) {
        self.notes.insert(
            (espace.to_string(), chemin.to_string()),
            Note::nouvelle(chemin, texte, modifie),
        );
    }

    fn retirer_sous(&mut self, espace: &str, relatif: &str) {
        let prefixe = format!("{relatif}/");
        self.notes.retain(|(e, c), _| {
            e != espace || !(relatif.is_empty() || c == relatif || c.starts_with(&prefixe))
        });
    }

    fn parcourir(&mut self, espace: &str, racine: &Path, relatif: &str) {
        let chemin = if relatif.is_empty() {
            racine.to_path_buf()
        } else {
            racine.join(relatif)
        };
        let Ok(infos) = fs::metadata(&chemin) else {
            return;
        };
        if infos.is_dir() {
            let Ok(entrees) = fs::read_dir(&chemin) else {
                return;
            };
            for entree in entrees.filter_map(Result::ok) {
                let nom = entree.file_name().to_string_lossy().into_owned();
                if nom.starts_with('.') || nom == "assets" {
                    continue;
                }
                let enfant = if relatif.is_empty() {
                    nom
                } else {
                    format!("{relatif}/{nom}")
                };
                self.parcourir(espace, racine, &enfant);
            }
        } else if infos.is_file()
            && relatif.to_lowercase().ends_with(".md")
            && infos.len() <= TAILLE_MAX
        {
            if let Ok(texte) = fs::read_to_string(&chemin) {
                self.definir(espace, relatif, &texte, date_de_modification(&chemin));
            }
        }
    }

    /// Relit un fichier ou un dossier de l'espace : ce qui a disparu quitte l'index.
    pub fn actualiser(&mut self, espace: &str, racine: &Path, relatif: &str) {
        self.retirer_sous(espace, relatif);
        if est_visible(relatif) {
            self.parcourir(espace, racine, relatif);
        }
    }

    pub fn indexer_espace(&mut self, espace: &str, racine: &Path) {
        self.actualiser(espace, racine, "");
    }

    /// Toutes les notes connues, pour la palette de commandes.
    pub fn notes(&self) -> Vec<NoteListee> {
        self.notes
            .keys()
            .map(|(espace, chemin)| NoteListee {
                espace: espace.clone(),
                chemin: chemin.clone(),
            })
            .collect()
    }

    /// Chemins des notes d'un espace.
    pub fn chemins(&self, espace: &str) -> Vec<String> {
        self.notes
            .keys()
            .filter(|(e, _)| e == espace)
            .map(|(_, c)| c.clone())
            .collect()
    }

    /// Lignes des notes de l'espace dont un lien `[[...]]` désigne `chemin`.
    pub fn retroliens(&self, espace: &str, chemin: &str) -> Vec<Retrolien> {
        let chemins = self.chemins(espace);
        let titre = liens::cle(liens::titre_de(chemin));
        let mut trouves = Vec::new();
        for ((e, source), note) in &self.notes {
            if e != espace {
                continue;
            }
            for lien in &note.liens {
                // Le titre visé doit être le bon avant de chercher laquelle des notes homonymes l'est.
                if liens::cle(liens::titre_de(&lien.cible)) != titre {
                    continue;
                }
                if liens::resoudre(&lien.cible, source, chemins.iter().map(String::as_str))
                    != Some(chemin)
                {
                    continue;
                }
                let texte: String = note
                    .lignes
                    .get(lien.ligne - 1)
                    .map(|l| l.texte.trim())
                    .unwrap_or("")
                    .chars()
                    .take(240)
                    .collect();
                if trouves
                    .last()
                    .is_some_and(|r: &Retrolien| r.chemin == *source && r.ligne == lien.ligne)
                {
                    continue;
                }
                trouves.push(Retrolien {
                    chemin: source.clone(),
                    ligne: lien.ligne,
                    texte,
                });
            }
        }
        trouves
    }

    /// Lignes des autres notes de l'espace qui citent le titre de `chemin` sans lien : une par
    /// ligne, hors en-tête et blocs de code. Un titre de moins de trois caractères n'est pas cherché.
    pub fn mentions(&self, espace: &str, chemin: &str) -> Vec<Mention> {
        let titre: Vec<char> = plier(liens::titre_de(chemin).trim()).chars().collect();
        let mut trouvees = Vec::new();
        if titre.len() < 3 {
            return trouvees;
        }
        let aiguille: String = titre.iter().collect();
        for ((e, source), note) in &self.notes {
            if e != espace || source == chemin {
                continue;
            }
            let mut dans_code = false;
            let mut dans_entete = note
                .lignes
                .first()
                .is_some_and(|l| l.texte.trim_end() == "---");
            for (i, ligne) in note.lignes.iter().enumerate() {
                let debut_ligne = ligne.texte.trim_start();
                if dans_entete {
                    dans_entete = i == 0 || ligne.texte.trim_end() != "---";
                    continue;
                }
                if debut_ligne.starts_with("```") || debut_ligne.starts_with("~~~") {
                    dans_code = !dans_code;
                    continue;
                }
                if dans_code || !ligne.pliee.contains(&aiguille) {
                    continue;
                }
                let pliee: Vec<char> = ligne.pliee.chars().collect();
                let Some((debut, fin)) = citation(&pliee, &titre) else {
                    continue;
                };
                trouvees.push(Mention {
                    chemin: source.clone(),
                    ligne: i + 1,
                    texte: ligne.texte.trim().chars().take(240).collect(),
                    debut,
                    fin,
                });
                if trouvees.len() >= MENTIONS_MAX {
                    return trouvees;
                }
            }
        }
        trouvees
    }

    /// Texte de la note `source` où la citation relevée devient un lien vers la note `cible`.
    /// Le titre seul suffit, sauf si une note homonyme serait trouvée à sa place : le lien porte
    /// alors le chemin. `None` si la ligne ne cite plus le titre à cet endroit.
    pub fn lier_mention(
        &self,
        espace: &str,
        source: &str,
        texte: &str,
        ligne: usize,
        debut: usize,
        fin: usize,
        cible: &str,
    ) -> Option<String> {
        let titre = liens::titre_de(cible);
        let notes = self.chemins(espace);
        let seul = liens::resoudre(titre, source, notes.iter().map(String::as_str)) == Some(cible);
        lier(
            texte,
            ligne,
            debut,
            fin,
            titre,
            if seul { titre } else { liens::sans_md(cible) },
        )
    }

    /// Lignes des notes des autres espaces dont un lien `[[espace:note]]` désigne `chemin`.
    /// `espaces` liste les espaces connus par (identifiant, nom). Renvoie l'espace de chaque
    /// note qui cite.
    pub fn retroliens_externes(
        &self,
        espace: &str,
        espaces: &[(String, String)],
        chemin: &str,
    ) -> Vec<(String, Retrolien)> {
        let chemins = self.chemins(espace);
        let mut trouves: Vec<(String, Retrolien)> = Vec::new();
        for ((e, source), note) in &self.notes {
            if e == espace {
                continue;
            }
            for lien in &note.liens {
                let Some((vise, cible)) = liens::separer_espace(&lien.cible) else {
                    continue;
                };
                if liens::espace_vise(vise, espaces) != Some(espace) {
                    continue;
                }
                if liens::resoudre(cible, "", chemins.iter().map(String::as_str)) != Some(chemin) {
                    continue;
                }
                if trouves
                    .last()
                    .is_some_and(|(de, r)| de == e && r.chemin == *source && r.ligne == lien.ligne)
                {
                    continue;
                }
                let texte: String = note
                    .lignes
                    .get(lien.ligne - 1)
                    .map(|l| l.texte.trim())
                    .unwrap_or("")
                    .chars()
                    .take(240)
                    .collect();
                trouves.push((
                    e.clone(),
                    Retrolien {
                        chemin: source.clone(),
                        ligne: lien.ligne,
                        texte,
                    },
                ));
            }
        }
        trouves
    }

    /// Tags d'un espace ou de tous, les plus employés d'abord.
    pub fn tags(&self, espace: Option<&str>) -> Vec<TagCompte> {
        let mut comptes: BTreeMap<&str, usize> = BTreeMap::new();
        for ((e, _), note) in &self.notes {
            if espace.is_none_or(|voulu| voulu == e) {
                for tag in &note.tags {
                    *comptes.entry(tag).or_default() += 1;
                }
            }
        }
        let mut tags: Vec<TagCompte> = comptes
            .into_iter()
            .map(|(tag, notes)| TagCompte {
                tag: tag.to_string(),
                notes,
            })
            .collect();
        tags.sort_by(|a, b| b.notes.cmp(&a.notes).then(a.tag.cmp(&b.tag)));
        tags
    }

    /// Notes qui portent le tag, ou l'un de ses sous-tags (`projet` couvre `projet/alpha`).
    pub fn notes_du_tag(&self, tag: &str, espace: Option<&str>) -> Vec<NoteListee> {
        let tag = tag.trim_start_matches('#').to_lowercase();
        let prefixe = format!("{tag}/");
        self.notes
            .iter()
            .filter(|((e, _), note)| {
                espace.is_none_or(|voulu| voulu == e)
                    && note
                        .tags
                        .iter()
                        .any(|t| *t == tag || t.starts_with(&prefixe))
            })
            .map(|((e, c), _)| NoteListee {
                espace: e.clone(),
                chemin: c.clone(),
            })
            .collect()
    }

    /// Notes qui contiennent tous les termes (dans leur texte ou leur chemin), les meilleures d'abord.
    pub fn chercher(&self, requete: &str, espace: Option<&str>, limite: usize) -> Vec<Resultat> {
        let termes = termes(requete);
        if termes.is_empty() {
            return Vec::new();
        }
        let mut trouves: Vec<(usize, u64, Resultat)> = Vec::new();
        for ((e, chemin), note) in &self.notes {
            if espace.is_some_and(|voulu| voulu != e) {
                continue;
            }
            let dans_le_chemin = termes
                .iter()
                .filter(|t| note.chemin_plie.contains(t.as_str()))
                .count();
            let tous = termes.iter().all(|t| {
                note.chemin_plie.contains(t.as_str())
                    || note.lignes.iter().any(|l| l.pliee.contains(t.as_str()))
            });
            if !tous {
                continue;
            }
            let mut extraits = Vec::new();
            let mut lignes = 0;
            for (i, ligne) in note.lignes.iter().enumerate() {
                let plages = occurrences(&ligne.pliee, &termes);
                if plages.is_empty() {
                    continue;
                }
                lignes += 1;
                if extraits.len() < EXTRAITS_MAX {
                    extraits.push(extrait(i + 1, ligne, &plages));
                }
            }
            let score = dans_le_chemin * 20 + lignes.min(10);
            trouves.push((
                score,
                note.modifie,
                Resultat {
                    espace: e.clone(),
                    chemin: chemin.clone(),
                    extraits,
                    lignes,
                },
            ));
        }
        trouves.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then(b.1.cmp(&a.1))
                .then(a.2.chemin.cmp(&b.2.chemin))
        });
        trouves
            .into_iter()
            .take(limite)
            .map(|(_, _, r)| r)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index() -> Index {
        let mut index = Index::default();
        index.definir("pro", "mssql/Sauvegardes.md", "# Sauvegardes\n\nVérifier les sauvegardes complètes.\nSELECT name FROM sys.databases;\n", 10);
        index.definir(
            "pro",
            "Réunions/2026-12-09 - Comité sécurité.md",
            "Décision : rotation des clés.\nPoint sur les sauvegardes.\n",
            20,
        );
        index.definir("perso", "Recettes/Crêpes.md", "Farine, œufs, lait.\n", 30);
        index
    }

    fn chemins(resultats: &[Resultat]) -> Vec<&str> {
        resultats.iter().map(|r| r.chemin.as_str()).collect()
    }

    #[test]
    fn plie_la_casse_et_les_accents_caractere_par_caractere() {
        assert_eq!(plier("Vérifié À Noël, ça"), "verifie a noel, ca");
        assert_eq!(plier("ÉLÈVE").chars().count(), 5);
        assert_eq!(plier("l\u{2019}œuf"), "l'œuf");
    }

    #[test]
    fn decoupe_la_requete_et_garde_les_expressions() {
        assert_eq!(termes("  Clés  rotation "), ["cles", "rotation"]);
        assert_eq!(
            termes("\"rotation des clés\" point"),
            ["rotation des cles", "point"]
        );
        assert!(termes("  \"\" ").is_empty());
    }

    #[test]
    fn trouve_sans_tenir_compte_des_accents_ni_de_la_casse() {
        let i = index();
        assert_eq!(
            chemins(&i.chercher("VERIFIER", None, 10)),
            ["mssql/Sauvegardes.md"]
        );
        assert_eq!(
            chemins(&i.chercher("crepes", None, 10)),
            ["Recettes/Crêpes.md"]
        );
        assert!(i.chercher("absent", None, 10).is_empty());
        assert!(i.chercher("   ", None, 10).is_empty());
    }

    #[test]
    fn trouve_des_fragments_de_code() {
        assert_eq!(
            chemins(&index().chercher("sys.datab", None, 10)),
            ["mssql/Sauvegardes.md"]
        );
    }

    #[test]
    fn exige_tous_les_mots_et_classe_le_titre_en_premier() {
        let i = index();
        // « sauvegardes » est dans les deux notes pro ; le titre l'emporte sur la date.
        assert_eq!(
            chemins(&i.chercher("sauvegardes", None, 10)),
            [
                "mssql/Sauvegardes.md",
                "Réunions/2026-12-09 - Comité sécurité.md"
            ]
        );
        assert_eq!(
            chemins(&i.chercher("sauvegardes rotation", None, 10)),
            ["Réunions/2026-12-09 - Comité sécurité.md"]
        );
        // Un mot peut venir du chemin et l'autre du texte.
        assert_eq!(
            chemins(&i.chercher("mssql select", None, 10)),
            ["mssql/Sauvegardes.md"]
        );
        assert_eq!(
            chemins(&i.chercher("\"rotation des clés\"", None, 10)).len(),
            1
        );
        assert!(i.chercher("\"clés des rotation\"", None, 10).is_empty());
    }

    #[test]
    fn filtre_par_espace_et_limite() {
        let i = index();
        assert!(i.chercher("sauvegardes", Some("perso"), 10).is_empty());
        assert_eq!(i.chercher("sauvegardes", Some("pro"), 1).len(), 1);
    }

    #[test]
    fn les_extraits_situent_et_marquent_les_occurrences() {
        let r = &index().chercher("sauvegardes", None, 10)[0];
        assert_eq!(r.lignes, 2);
        assert_eq!(
            r.extraits[0],
            Extrait {
                ligne: 1,
                texte: "# Sauvegardes".into(),
                marques: vec![(2, 13)]
            }
        );
        assert_eq!(r.extraits[1].ligne, 3);
        assert_eq!(r.extraits[1].marques, [(13, 24)]);
    }

    #[test]
    fn un_long_extrait_est_recentre_et_les_marques_suivent() {
        let mut i = Index::default();
        let ligne = format!("{} 😀 cible {}", "a".repeat(200), "b".repeat(200));
        i.definir("e", "n.md", &ligne, 0);
        let e = &i.chercher("cible", None, 1)[0].extraits[0];
        assert!(e.texte.starts_with('…') && e.texte.ends_with('…'));
        let (debut, fin) = e.marques[0];
        let unites: Vec<u16> = e.texte.encode_utf16().collect();
        assert_eq!(String::from_utf16(&unites[debut..fin]).unwrap(), "cible");
    }

    #[test]
    fn releve_les_citations_sans_lien() {
        let mut i = Index::default();
        i.definir(
            "e",
            "Bases/PostgreSQL.md",
            "# PostgreSQL\n\nPostgreSQL est ici.\n",
            0,
        );
        i.definir(
            "e",
            "Journal.md",
            "---\ntags: [postgresql]\n---\nVu postgresql 16 ce matin.\nDéjà lié : [[PostgreSQL]].\n`postgresql.conf` et https://postgresql.org\n```\npostgresql\n```\nLes postgresqls, non. [doc](postgresql/x) Puis PostgreSQL, oui.\n",
            0,
        );
        i.definir("autre", "a.md", "PostgreSQL ailleurs\n", 0);
        let vues: Vec<(String, usize, usize, usize)> = i
            .mentions("e", "Bases/PostgreSQL.md")
            .into_iter()
            .map(|m| (m.chemin, m.ligne, m.debut, m.fin))
            .collect();
        assert_eq!(
            vues,
            [
                ("Journal.md".to_string(), 4, 3, 13),
                ("Journal.md".to_string(), 10, 47, 57)
            ]
        );
        // Un titre trop court n'est pas cherché.
        i.definir("e", "DB.md", "", 0);
        assert!(i.mentions("e", "DB.md").is_empty());
    }

    fn citations(titre: &str, texte: &str) -> Vec<(usize, usize, usize)> {
        let mut i = Index::default();
        i.definir("e", &format!("{titre}.md"), "", 0);
        i.definir("e", "source.md", texte, 0);
        i.mentions("e", &format!("{titre}.md"))
            .into_iter()
            .map(|m| (m.ligne, m.debut, m.fin))
            .collect()
    }

    #[test]
    fn une_citation_est_un_mot_entier_hors_tags_chemins_et_adresses() {
        // Refusées : mot plus long, mot composé, tag, chemin, adresse, fichier, lien, code, image.
        for refusee in [
            "postgresqls",
            "apostgresql",
            "postgresql_conf",
            "postgresql-client",
            "pg-postgresql",
            "#postgresql",
            "#bases/postgresql",
            "postgresql/data",
            "/var/postgresql",
            "C:\\postgresql",
            "moi@postgresql",
            "postgresql@hote",
            "postgresql.conf",
            "www.postgresql",
            "[[PostgreSQL]]",
            "[[Bases/PostgreSQL|pg]]",
            "[[Autre|postgresql]]",
            "`postgresql`",
            "[doc](https://x/postgresql)",
            "[postgresql](https://x)",
            "[la doc postgresql ici](x)",
            "![postgresql](postgresql.png)",
            "https://postgresql.org/docs",
            "    http://postgresql",
            "postgresql16",
        ] {
            assert_eq!(
                citations("PostgreSQL", &format!("avant {refusee} après\n")),
                [],
                "{refusee}"
            );
        }
        // Acceptées, avec la ponctuation française et les accents.
        for (acceptee, debut) in [
            ("PostgreSQL", 0),
            ("(postgresql)", 1),
            ("« PostgreSQL »", 2),
            ("postgresql.", 0),
            ("postgresql, puis", 0),
            ("l'postgresql", 2),
            ("POSTGRESQL !", 0),
            ("**postgresql**", 2),
            ("- [ ] postgresql", 6),
            ("> postgresql", 2),
            ("# postgresql", 2),
            ("| a | postgresql |", 6),
            ("postgresql : oui", 0),
            ("fin postgresql", 4),
        ] {
            assert_eq!(
                citations("PostgreSQL", &format!("{acceptee}\n")),
                [(1, debut, debut + 10)],
                "{acceptee}"
            );
        }
        // Accents et casse ignorés des deux côtés ; titre à plusieurs mots et à ponctuation.
        assert_eq!(
            citations(
                "Élévation de privilèges",
                "voir elevation de privileges ici\n"
            ),
            [(1, 5, 28)]
        );
        assert_eq!(
            citations("C++ (avancé)", "du c++ (avance) partout\n"),
            [(1, 3, 15)]
        );
        assert_eq!(
            citations("Plan 30-60-90", "le plan 30-60-90.\n"),
            [(1, 3, 16)]
        );
        // La première citation libre de la ligne, même après une citation protégée.
        assert_eq!(
            citations("Redis", "[[Redis]] et `redis` puis redis enfin redis\n"),
            [(1, 26, 31)]
        );
        // Caractères hors du plan de base : les positions sont en caractères.
        assert_eq!(citations("Redis", "🚀🚀 redis 🚀\n"), [(1, 3, 8)]);
    }

    #[test]
    fn les_citations_ignorent_entete_et_blocs_de_code() {
        let texte = "---\ntitre: redis\n---\nredis un\n~~~\nredis\n~~~\n```sql\nredis\n```\nredis deux\n---\nredis trois\n";
        assert_eq!(
            citations("Redis", texte)
                .iter()
                .map(|c| c.0)
                .collect::<Vec<_>>(),
            [4, 11, 13]
        );
        // Sans en-tête, une ligne `---` plus bas est un trait, pas un en-tête.
        assert_eq!(citations("Redis", "redis\n---\nredis\n").len(), 2);
        // Un en-tête jamais fermé ne laisse rien passer, un bloc de code jamais fermé non plus.
        assert_eq!(citations("Redis", "---\nredis\nredis\n"), []);
        assert_eq!(citations("Redis", "```\nredis\nredis\n"), []);
        // Note vide, titre vide ou trop court, note qui se cite elle-même.
        assert_eq!(citations("Redis", ""), []);
        assert_eq!(citations("ab", "ab ab\n"), []);
        let mut i = Index::default();
        i.definir("e", "Redis.md", "redis redis\n", 0);
        assert!(i.mentions("e", "Redis.md").is_empty());
        assert!(i.mentions("e", "Absente.md").is_empty());
        assert!(i.mentions("absent", "Redis.md").is_empty());
    }

    #[test]
    fn les_citations_sont_plafonnees() {
        let texte = "redis\n".repeat(500);
        assert_eq!(citations("Redis", &texte).len(), MENTIONS_MAX);
    }

    #[test]
    fn lier_garde_le_reste_du_texte_a_l_octet_pres() {
        // Chaque citation relevée se lie, et le texte ne change qu'à cet endroit.
        for texte in [
            "redis",
            "redis\n",
            "a\nredis",
            "é🚀 redis ü\r\nfin\r\n",
            "\u{feff}# Redis\n",
            "- [ ] voir REDIS (2026-12-10)\n",
            "| a | Redis |\n| b | rédis |\n",
            "x\n\n\nredis.\n\n",
            "[[Redis]] redis\n",
        ] {
            let mut i = Index::default();
            i.definir("e", "Redis.md", "", 0);
            i.definir("e", "s.md", texte, 0);
            let mentions = i.mentions("e", "Redis.md");
            assert!(!mentions.is_empty(), "{texte:?}");
            for m in mentions {
                let apres = lier(texte, m.ligne, m.debut, m.fin, "Redis", "Redis")
                    .unwrap_or_else(|| panic!("{texte:?}"));
                let lignes = |t: &str| t.split('\n').map(str::to_string).collect::<Vec<_>>();
                let (avant_l, apres_l) = (lignes(texte), lignes(&apres));
                assert_eq!(avant_l.len(), apres_l.len(), "{texte:?}");
                for (n, (a, b)) in avant_l.iter().zip(&apres_l).enumerate() {
                    if n + 1 == m.ligne {
                        assert!(b.contains("[[Redis") && b.len() > a.len(), "{b:?}");
                        assert_eq!(
                            b.replace("[[Redis\\|", "")
                                .replace("[[Redis|", "")
                                .replace("[[", "")
                                .replace("]]", "")
                                .to_lowercase()
                                .replace('é', "e"),
                            a.replace("[[", "")
                                .replace("]]", "")
                                .to_lowercase()
                                .replace('é', "e")
                        );
                    } else {
                        assert_eq!(a, b);
                    }
                }
                // Une fois liée, la ligne n'est plus relevée au même endroit, et le lien est indexé.
                let mut j = Index::default();
                j.definir("e", "Redis.md", "", 0);
                j.definir("e", "s.md", &apres, 0);
                assert!(
                    j.retroliens("e", "Redis.md")
                        .iter()
                        .any(|r| r.ligne == m.ligne),
                    "{apres:?}"
                );
                assert!(
                    !j.mentions("e", "Redis.md")
                        .iter()
                        .any(|n| n.ligne == m.ligne),
                    "{apres:?}"
                );
            }
        }
    }

    #[test]
    fn lier_vise_la_bonne_note_parmi_des_homonymes() {
        let mut i = Index::default();
        let journal = "Retour à l'accueil du projet.\n";
        for (chemin, texte) in [
            ("Accueil.md", ""),
            ("Projets/Accueil.md", ""),
            ("Projets/Suivi.md", "Voir accueil.\n"),
            ("Journal.md", journal),
        ] {
            i.definir("e", chemin, texte, 0);
        }
        // Depuis la racine, « Accueil » désignerait la note de la racine : le lien porte le chemin.
        let m = i
            .mentions("e", "Projets/Accueil.md")
            .into_iter()
            .find(|m| m.chemin == "Journal.md")
            .unwrap();
        let apres = i
            .lier_mention(
                "e",
                "Journal.md",
                journal,
                m.ligne,
                m.debut,
                m.fin,
                "Projets/Accueil.md",
            )
            .unwrap();
        assert_eq!(apres, "Retour à l'[[Projets/Accueil|accueil]] du projet.\n");
        // Depuis le même dossier, le titre seul suffit.
        let m = i
            .mentions("e", "Projets/Accueil.md")
            .into_iter()
            .find(|m| m.chemin == "Projets/Suivi.md")
            .unwrap();
        let apres_suivi = i
            .lier_mention(
                "e",
                "Projets/Suivi.md",
                "Voir accueil.\n",
                m.ligne,
                m.debut,
                m.fin,
                "Projets/Accueil.md",
            )
            .unwrap();
        assert_eq!(apres_suivi, "Voir [[Accueil|accueil]].\n");
        // Dans les deux cas, le lien écrit revient bien à la note visée, et à elle seule.
        i.definir("e", "Journal.md", &apres, 0);
        i.definir("e", "Projets/Suivi.md", &apres_suivi, 0);
        let sources = |chemin: &str| {
            i.retroliens("e", chemin)
                .into_iter()
                .map(|r| r.chemin)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            sources("Projets/Accueil.md"),
            ["Journal.md", "Projets/Suivi.md"]
        );
        assert!(sources("Accueil.md").is_empty());
        // Le fichier a changé entre-temps : rien.
        assert_eq!(
            i.lier_mention(
                "e",
                "Journal.md",
                "autre chose\n",
                1,
                11,
                18,
                "Projets/Accueil.md"
            ),
            None
        );
    }

    #[test]
    fn lie_une_citation() {
        let texte = "un\r\nVu postgresql 16 et PostgreSQL.\r\n| Base | Été à PostgreSQL |\n";
        assert_eq!(
            lier(texte, 2, 3, 13, "PostgreSQL", "PostgreSQL").as_deref(),
            Some("un\r\nVu [[PostgreSQL|postgresql]] 16 et PostgreSQL.\r\n| Base | Été à PostgreSQL |\n")
        );
        // Même casse : lien simple. Dans un tableau, la barre du libellé est échappée.
        let apres = lier(texte, 3, 15, 25, "PostgreSQL", "PostgreSQL").unwrap();
        assert!(apres.ends_with("| Base | Été à [[PostgreSQL]] |\n"));
        assert!(lier(texte, 3, 15, 25, "PostgreSQL", "Bases/PostgreSQL")
            .unwrap()
            .contains("[[Bases/PostgreSQL\\|PostgreSQL]]"));
        // La ligne a changé depuis : rien n'est touché.
        assert_eq!(lier(texte, 1, 0, 10, "PostgreSQL", "PostgreSQL"), None);
        assert_eq!(lier(texte, 2, 20, 30, "PostgreSQL", "PostgreSQL"), None);
        assert_eq!(lier(texte, 9, 0, 10, "PostgreSQL", "PostgreSQL"), None);
    }

    #[test]
    fn releve_les_retroliens() {
        let mut i = Index::default();
        i.definir("e", "Plan.md", "le plan\n", 0);
        i.definir("e", "Projets/Plan.md", "autre plan, voir [[Plan]]\n", 0);
        i.definir(
            "e",
            "Projets/a.md",
            "# A\n\nvoir [[plan]] et [[Plan|encore]]\n",
            0,
        );
        i.definir(
            "e",
            "b.md",
            "- lire [[PLAN#Étapes]]\n- et [[Projets/Plan]]\n",
            0,
        );
        i.definir("autre", "c.md", "[[Plan]]\n", 0);
        // Depuis « Projets », le titre seul désigne la note du même dossier.
        assert_eq!(
            i.retroliens("e", "Plan.md"),
            [Retrolien {
                chemin: "b.md".into(),
                ligne: 1,
                texte: "- lire [[PLAN#Étapes]]".into()
            }]
        );
        let vers_projet: Vec<(String, usize)> = i
            .retroliens("e", "Projets/Plan.md")
            .into_iter()
            .map(|r| (r.chemin, r.ligne))
            .collect();
        assert_eq!(
            vers_projet,
            [
                ("Projets/Plan.md".into(), 1),
                ("Projets/a.md".into(), 3),
                ("b.md".into(), 2)
            ]
        );
        assert!(i.retroliens("autre", "Plan.md").is_empty());
    }

    #[test]
    fn releve_les_retroliens_venus_d_autres_espaces() {
        let mut i = Index::default();
        i.definir("pro", "Projets/Plan.md", "le plan\n", 0);
        i.definir("pro", "a.md", "[[Plan]]\n", 0);
        i.definir(
            "perso",
            "b.md",
            "voir [[Pro:Plan]] et [[pro:Projets/Plan|le plan]]\n\npuis [[Travail : plan#Étapes]]\n",
            0,
        );
        i.definir(
            "perso",
            "c.md",
            "[[Plan]] [[autres:Plan]] [[pro:Absente]]\n",
            0,
        );
        let espaces: Vec<(String, String)> =
            [("pro", "Travail"), ("perso", "Maison"), ("autres", "pro")]
                .map(|(a, b)| (a.into(), b.into()))
                .to_vec();
        // « pro » est l'identifiant d'un espace et le nom d'un autre : l'identifiant l'emporte.
        assert!(i
            .retroliens_externes("autres", &espaces, "Projets/Plan.md")
            .is_empty());
        let trouves: Vec<(String, String, usize)> = i
            .retroliens_externes("pro", &espaces, "Projets/Plan.md")
            .into_iter()
            .map(|(e, r)| (e, r.chemin, r.ligne))
            .collect();
        assert_eq!(
            trouves,
            [
                ("perso".into(), "b.md".into(), 1),
                ("perso".into(), "b.md".into(), 3)
            ]
        );
    }

    #[test]
    fn compte_les_tags_et_retrouve_leurs_notes() {
        let mut i = Index::default();
        i.definir(
            "pro",
            "a.md",
            "---\ntags: [mssql, prod]\n---\n#projet/alpha\n",
            0,
        );
        i.definir("pro", "b.md", "#MSSQL et #projet\n", 0);
        i.definir("perso", "c.md", "#mssql\n", 0);
        let comptes = |e| {
            i.tags(e)
                .into_iter()
                .map(|t| (t.tag, t.notes))
                .collect::<Vec<_>>()
        };
        assert_eq!(comptes(None)[0], ("mssql".to_string(), 3));
        assert_eq!(
            comptes(Some("pro")),
            [
                ("mssql".into(), 2),
                ("prod".into(), 1),
                ("projet".into(), 1),
                ("projet/alpha".into(), 1)
            ]
        );
        assert_eq!(
            i.notes_du_tag("#Projet", None)
                .iter()
                .map(|n| n.chemin.as_str())
                .collect::<Vec<_>>(),
            ["a.md", "b.md"]
        );
        assert_eq!(i.notes_du_tag("mssql", Some("perso")).len(), 1);
        assert!(i.notes_du_tag("pro", None).is_empty());
    }

    #[test]
    fn suit_les_fichiers_du_disque() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("Projets/assets")).unwrap();
        fs::create_dir_all(d.path().join(".carnet")).unwrap();
        fs::write(d.path().join("Projets/a.md"), "alpha").unwrap();
        fs::write(d.path().join("Projets/b.md"), "bêta").unwrap();
        fs::write(d.path().join("Projets/assets/c.md"), "alpha caché").unwrap();
        fs::write(d.path().join(".carnet/d.md"), "alpha caché").unwrap();
        fs::write(d.path().join("e.txt"), "alpha").unwrap();
        let mut i = Index::default();
        i.indexer_espace("e", d.path());
        assert_eq!(i.taille(), 2);
        assert_eq!(chemins(&i.chercher("alpha", None, 10)), ["Projets/a.md"]);

        fs::write(d.path().join("Projets/a.md"), "gamma").unwrap();
        i.actualiser("e", d.path(), "Projets/a.md");
        assert!(i.chercher("alpha", None, 10).is_empty());
        assert_eq!(i.chercher("gamma", None, 10).len(), 1);

        // Dossier renommé : l'ancien chemin disparaît, le nouveau est lu en entier.
        fs::rename(d.path().join("Projets"), d.path().join("Archives")).unwrap();
        i.actualiser("e", d.path(), "Projets");
        i.actualiser("e", d.path(), "Archives");
        assert_eq!(
            i.notes()
                .iter()
                .map(|n| n.chemin.as_str())
                .collect::<Vec<_>>(),
            ["Archives/a.md", "Archives/b.md"]
        );

        fs::remove_file(d.path().join("Archives/b.md")).unwrap();
        i.actualiser("e", d.path(), "Archives/b.md");
        assert_eq!(i.taille(), 1);
        i.actualiser("e", d.path(), ".carnet/d.md");
        assert_eq!(i.taille(), 1);
    }
}
