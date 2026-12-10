//! Liens internes `[[note]]` et tags (`tags:` de l'en-tête, `#tag` dans le texte).
//! L'en-tête YAML, les blocs de code et le code en ligne ne comptent jamais.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use crate::recherche::plier;

static LIEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[\[([^\[\]|\n]+)(?:\|[^\[\]\n]*)?\]\]").unwrap());
static TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|[\s(])#(\p{L}[\p{L}\d_/-]*)").unwrap());
static NOM_DE_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[\p{L}\d][\p{L}\d_/-]*$").unwrap());

/// Forme de comparaison d'un titre ou d'un chemin : sans casse ni accents, composés ou non.
pub fn cle(texte: &str) -> String {
    plier(texte)
        .chars()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .collect::<String>()
        .trim()
        .to_string()
}

pub fn sans_md(chemin: &str) -> &str {
    let n = chemin.len();
    if n >= 3 && chemin.is_char_boundary(n - 3) && chemin[n - 3..].eq_ignore_ascii_case(".md") {
        &chemin[..n - 3]
    } else {
        chemin
    }
}

pub fn titre_de(chemin: &str) -> &str {
    sans_md(chemin.rsplit('/').next().unwrap_or(chemin))
}

fn dossier_de(chemin: &str) -> &str {
    chemin.rfind('/').map(|i| &chemin[..i]).unwrap_or("")
}

#[derive(PartialEq, Clone, Copy)]
enum Genre {
    Entete,
    Code,
    Texte,
}

/// Découpe une note en lignes (saut de ligne compris) rangées par nature.
fn lignes(texte: &str) -> Vec<(Genre, &str)> {
    let mut sortie = Vec::new();
    let brutes: Vec<&str> = texte.split_inclusive('\n').collect();
    let nue = |l: &str| l.trim_end_matches(['\n', '\r']).to_string();
    let mut debut = 0;
    if brutes.first().is_some_and(|l| nue(l) == "---") {
        if let Some(fin) = brutes
            .iter()
            .skip(1)
            .position(|l| matches!(nue(l).as_str(), "---" | "..."))
        {
            debut = fin + 2;
            sortie.extend(brutes[..debut].iter().map(|l| (Genre::Entete, *l)));
        }
    }
    let mut cloture: Option<char> = None;
    for ligne in &brutes[debut..] {
        let marque = ligne.trim_start();
        let ouvre = ['`', '~']
            .into_iter()
            .find(|c| marque.starts_with(&c.to_string().repeat(3)));
        match (cloture, ouvre) {
            (None, Some(c)) => {
                cloture = Some(c);
                sortie.push((Genre::Code, *ligne));
            }
            (Some(attendue), Some(c)) if c == attendue => {
                cloture = None;
                sortie.push((Genre::Code, *ligne));
            }
            (Some(_), _) => sortie.push((Genre::Code, *ligne)),
            (None, None) => sortie.push((Genre::Texte, *ligne)),
        }
    }
    sortie
}

/// Remplace le code en ligne par des espaces, octet pour octet : les positions restent celles de la ligne.
fn sans_code(ligne: &str) -> String {
    let octets = ligne.as_bytes();
    let mut sortie = octets.to_vec();
    let mut i = 0;
    while i < octets.len() {
        if octets[i] != b'`' {
            i += 1;
            continue;
        }
        let n = octets[i..].iter().take_while(|o| **o == b'`').count();
        let mut j = i + n;
        let mut fin = None;
        while j < octets.len() {
            if octets[j] == b'`' {
                let m = octets[j..].iter().take_while(|o| **o == b'`').count();
                if m == n {
                    fin = Some(j + m);
                    break;
                }
                j += m;
            } else {
                j += 1;
            }
        }
        match fin {
            Some(fin) => {
                sortie[i..fin].fill(b' ');
                i = fin;
            }
            None => i += n,
        }
    }
    // Seuls des octets entiers de caractères ont été remplacés par des espaces.
    String::from_utf8(sortie).unwrap_or_else(|_| ligne.to_string())
}

/// Sépare `cible#ancre` : la cible nettoyée, et l'ancre avec son dièse.
fn separer(brut: &str) -> (&str, &str) {
    match brut.find('#') {
        Some(i) => (brut[..i].trim(), &brut[i..]),
        // Dans un tableau, la barre du libellé est échappée (`[[note\|libellé]]`) : la barre
        // oblique reste avec la suite du lien, hors de la cible.
        None => match brut.strip_suffix('\\') {
            Some(cible) => (cible.trim(), &brut[cible.len()..]),
            None => (brut.trim(), ""),
        },
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Lien {
    /// Numéro de ligne, à partir de 1.
    pub ligne: usize,
    /// Note visée, sans libellé ni ancre.
    pub cible: String,
}

pub fn extraire(texte: &str) -> Vec<Lien> {
    let mut liens = Vec::new();
    for (i, (genre, ligne)) in lignes(texte).into_iter().enumerate() {
        if genre != Genre::Texte || !ligne.contains("[[") {
            continue;
        }
        for trouve in LIEN.captures_iter(&sans_code(ligne)) {
            let (cible, _) = separer(trouve.get(1).unwrap().as_str());
            if !cible.is_empty() {
                liens.push(Lien {
                    ligne: i + 1,
                    cible: cible.to_string(),
                });
            }
        }
    }
    liens
}

fn nettoyer_tag(brut: &str) -> Option<String> {
    let tag = brut
        .trim()
        .trim_matches(['"', '\''])
        .trim()
        .trim_start_matches('#')
        .trim_end_matches(['/', '-']);
    NOM_DE_TAG.is_match(tag).then(|| tag.to_lowercase())
}

/// Tags d'une note, en minuscules, sans dièse, triés et sans doublon.
pub fn tags(texte: &str) -> Vec<String> {
    let mut trouves = BTreeSet::new();
    let toutes = lignes(texte);
    let entete: Vec<&str> = toutes
        .iter()
        .filter(|(g, _)| *g == Genre::Entete)
        .map(|(_, l)| l.trim_end())
        .collect();
    for (i, ligne) in entete.iter().enumerate() {
        let Some(valeur) = ligne.strip_prefix("tags:") else {
            continue;
        };
        let valeur = valeur.trim();
        if valeur.is_empty() {
            // Liste YAML sur les lignes suivantes.
            for suivante in entete[i + 1..]
                .iter()
                .take_while(|l| l.starts_with([' ', '\t', '-']))
            {
                if let Some(element) = suivante.trim_start().strip_prefix('-') {
                    trouves.extend(nettoyer_tag(element));
                }
            }
        } else {
            let interieur = valeur.trim_start_matches('[').trim_end_matches(']');
            let separateur: &[char] = if valeur.contains(',') || valeur.starts_with('[') {
                &[',']
            } else {
                &[' ']
            };
            trouves.extend(interieur.split(separateur).filter_map(nettoyer_tag));
        }
    }
    for (genre, ligne) in &toutes {
        if *genre != Genre::Texte || !ligne.contains('#') {
            continue;
        }
        for trouve in TAG.captures_iter(&sans_code(ligne)) {
            trouves.extend(nettoyer_tag(trouve.get(1).unwrap().as_str()));
        }
    }
    trouves.into_iter().collect()
}

/// Note visée par `[[cible]]` écrit dans la note `depuis`, parmi les notes de l'espace.
/// Un titre seul désigne la note de ce titre ; s'il y en a plusieurs, celle du même dossier,
/// puis la plus proche de la racine. Avec un `/`, la cible est une fin de chemin.
pub fn resoudre<'a>(
    cible: &str,
    depuis: &str,
    notes: impl IntoIterator<Item = &'a str>,
) -> Option<&'a str> {
    let voulue = cle(sans_md(cible.trim().trim_start_matches('/')));
    if voulue.is_empty() {
        return None;
    }
    let fin = format!("/{voulue}");
    let par_chemin = voulue.contains('/');
    let dossier = dossier_de(depuis);
    notes
        .into_iter()
        .filter(|note| {
            if par_chemin {
                let chemin = cle(sans_md(note));
                chemin == voulue || chemin.ends_with(&fin)
            } else {
                cle(titre_de(note)) == voulue
            }
        })
        .min_by_key(|note| {
            (
                dossier_de(note) != dossier,
                note.matches('/').count(),
                note.to_string(),
            )
        })
}

/// Réécrit les cibles des liens : `nouvelle(cible)` donne la cible de remplacement, ou `None` pour
/// la garder. Libellés et ancres sont conservés. `None` si rien ne change.
pub fn reecrire(texte: &str, nouvelle: impl Fn(&str) -> Option<String>) -> Option<String> {
    let mut sortie = String::with_capacity(texte.len());
    let mut change = false;
    for (genre, ligne) in lignes(texte) {
        if genre != Genre::Texte || !ligne.contains("[[") {
            sortie.push_str(ligne);
            continue;
        }
        let mut curseur = 0;
        for trouve in LIEN.captures_iter(&sans_code(ligne)) {
            let groupe = trouve.get(1).unwrap();
            let (cible, ancre) = separer(groupe.as_str());
            if cible.is_empty() {
                continue;
            }
            if let Some(remplacement) = nouvelle(cible) {
                sortie.push_str(&ligne[curseur..groupe.start()]);
                sortie.push_str(&remplacement);
                sortie.push_str(ancre);
                curseur = groupe.end();
                change = true;
            }
        }
        sortie.push_str(&ligne[curseur..]);
    }
    change.then_some(sortie)
}

/// Après le renommage ou le déplacement d'une note (`ancien` vers `nouveau`, déjà fait sur le
/// disque), corrige dans `sources` les liens qui ne la désigneraient plus. `notes_avant` est la
/// liste des notes de l'espace avant l'opération. Renvoie les notes réécrites.
pub fn corriger(
    racine: &Path,
    sources: &[String],
    notes_avant: &[String],
    ancien: &str,
    nouveau: &str,
) -> Vec<String> {
    let apres: Vec<&str> = notes_avant
        .iter()
        .map(|n| if n == ancien { nouveau } else { n.as_str() })
        .collect();
    let avant: Vec<&str> = notes_avant.iter().map(String::as_str).collect();
    let mut reecrites = Vec::new();
    for source in sources {
        let ici = if source == ancien {
            nouveau
        } else {
            source.as_str()
        };
        let Ok(texte) = fs::read_to_string(racine.join(ici)) else {
            continue;
        };
        let corrige = reecrire(&texte, |cible| {
            if resoudre(cible, source, avant.iter().copied()) != Some(ancien) {
                return None;
            }
            if resoudre(cible, ici, apres.iter().copied()) == Some(nouveau) {
                return None;
            }
            let titre = titre_de(nouveau);
            let suffit = resoudre(titre, ici, apres.iter().copied()) == Some(nouveau);
            Some(if suffit {
                titre.to_string()
            } else {
                sans_md(nouveau).to_string()
            })
        });
        if let Some(corrige) = corrige {
            if crate::fichiers::ecrire(racine, ici, &corrige).is_ok() {
                reecrites.push(ici.to_string());
            }
        }
    }
    reecrites
}

/// Coupe une cible `espace:note` en deux. `None` si la cible ne nomme pas d'espace.
pub fn separer_espace(cible: &str) -> Option<(&str, &str)> {
    let (espace, note) = cible.split_once(':')?;
    let (espace, note) = (espace.trim(), note.trim());
    (!espace.is_empty() && !note.is_empty() && !espace.contains('/')).then_some((espace, note))
}

/// Espace désigné par le préfixe d'un lien `[[espace:note]]`, parmi les espaces connus donnés
/// par (identifiant, nom) : un identifiant l'emporte sur un nom, comme dans l'interface.
pub fn espace_vise<'a>(prefixe: &str, espaces: &'a [(String, String)]) -> Option<&'a str> {
    let voulu = cle(prefixe);
    espaces
        .iter()
        .find(|(id, _)| cle(id) == voulu)
        .or_else(|| espaces.iter().find(|(_, nom)| cle(nom) == voulu))
        .map(|(id, _)| id.as_str())
}

/// Après le renommage d'un espace, corrige dans les notes d'un espace (`racine`, `notes`) les liens
/// `[[ancien nom:note]]` qui désignaient `id` et ne le désigneraient plus. `avant` et `apres` sont
/// les espaces connus, par (identifiant, nom), avant et après le renommage. Renvoie les notes réécrites.
pub fn corriger_espace(
    racine: &Path,
    notes: &[String],
    id: &str,
    avant: &[(String, String)],
    apres: &[(String, String)],
) -> Vec<String> {
    let Some(nouveau) = apres
        .iter()
        .find(|(i, _)| i == id)
        .map(|(_, nom)| nom.as_str())
    else {
        return Vec::new();
    };
    let mut reecrites = Vec::new();
    for note in notes {
        let Ok(texte) = fs::read_to_string(racine.join(note)) else {
            continue;
        };
        let corrige = reecrire(&texte, |cible| {
            let (prefixe, reste) = separer_espace(cible)?;
            (espace_vise(prefixe, avant) == Some(id) && espace_vise(prefixe, apres) != Some(id))
                .then(|| format!("{nouveau}:{reste}"))
        });
        if let Some(corrige) = corrige {
            if crate::fichiers::ecrire(racine, note, &corrige).is_ok() {
                reecrites.push(note.clone());
            }
        }
    }
    reecrites
}

/// Après le renommage ou le déplacement d'un dossier (`ancien` vers `nouveau`, déjà fait sur le
/// disque), corrige dans toutes les notes de l'espace les liens que l'opération a détournés :
/// ceux qui visent une note du dossier, et ceux des notes du dossier dont le voisinage a changé.
/// `notes_avant` est la liste des notes avant l'opération. Renvoie les notes réécrites.
pub fn corriger_dossier(
    racine: &Path,
    notes_avant: &[String],
    ancien: &str,
    nouveau: &str,
) -> Vec<String> {
    let prefixe = format!("{ancien}/");
    let deplace = |chemin: &str| match chemin.strip_prefix(&prefixe) {
        Some(reste) => format!("{nouveau}/{reste}"),
        None => chemin.to_string(),
    };
    let apres: Vec<String> = notes_avant.iter().map(|n| deplace(n)).collect();
    let mut reecrites = Vec::new();
    for source in notes_avant {
        let ici = deplace(source);
        let Ok(texte) = fs::read_to_string(racine.join(&ici)) else {
            continue;
        };
        let corrige = reecrire(&texte, |cible| {
            let visee = deplace(resoudre(
                cible,
                source,
                notes_avant.iter().map(String::as_str),
            )?);
            if resoudre(cible, &ici, apres.iter().map(String::as_str)) == Some(visee.as_str()) {
                return None;
            }
            let titre = titre_de(&visee);
            let suffit =
                resoudre(titre, &ici, apres.iter().map(String::as_str)) == Some(visee.as_str());
            Some(if suffit {
                titre.to_string()
            } else {
                sans_md(&visee).to_string()
            })
        });
        if let Some(corrige) = corrige {
            if crate::fichiers::ecrire(racine, &ici, &corrige).is_ok() {
                reecrites.push(ici);
            }
        }
    }
    reecrites
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_lien_a_libelle_dans_un_tableau_garde_sa_cible() {
        let texte = "| a | [[Plan\\|le plan]] |\n";
        assert_eq!(
            extraire(texte),
            [Lien {
                ligne: 1,
                cible: "Plan".into()
            }]
        );
        let apres = reecrire(texte, |cible| {
            (cible == "Plan").then(|| "Projet".to_string())
        });
        assert_eq!(apres.as_deref(), Some("| a | [[Projet\\|le plan]] |\n"));
    }

    #[test]
    fn les_liens_suivent_un_espace_renomme() {
        let d = tempfile::tempdir().unwrap();
        let racine = d.path();
        let texte = "[[Boulot:Plan]] [[boulot:Plan#partie|le plan]] [[pro:Plan]] [[Maison:Liste]] [[Plan]]\n`[[Boulot:Code]]`\n";
        fs::write(racine.join("a.md"), texte).unwrap();
        fs::write(racine.join("b.md"), "rien [[Maison:Liste]]\n").unwrap();
        let paires =
            |noms: [(&str, &str); 2]| noms.map(|(a, b)| (a.to_string(), b.to_string())).to_vec();
        let avant = paires([("pro", "Boulot"), ("perso", "Maison")]);
        let apres = paires([("pro", "Travail"), ("perso", "Maison")]);
        let notes = vec![
            "a.md".to_string(),
            "b.md".to_string(),
            "absente.md".to_string(),
        ];

        assert_eq!(
            corriger_espace(racine, &notes, "pro", &avant, &apres),
            ["a.md"]
        );
        // Le lien par identifiant marche toujours : il n'est pas touché. Le code non plus.
        assert_eq!(
            fs::read_to_string(racine.join("a.md")).unwrap(),
            "[[Travail:Plan]] [[Travail:Plan#partie|le plan]] [[pro:Plan]] [[Maison:Liste]] [[Plan]]\n`[[Boulot:Code]]`\n"
        );
        // Rien à refaire au second passage.
        assert!(corriger_espace(racine, &notes, "pro", &avant, &apres).is_empty());
    }

    #[test]
    fn les_liens_suivent_un_dossier_renomme() {
        let d = tempfile::tempdir().unwrap();
        let racine = d.path();
        fs::create_dir_all(racine.join("Chantiers")).unwrap();
        fs::create_dir_all(racine.join("Archives")).unwrap();
        // Après le renommage de « Projets » en « Chantiers ».
        fs::write(
            racine.join("index.md"),
            "[[Projets/Plan]] [[Plan]] [[Projets/Plan|le plan]] [[Coffre]] [[Absente]]\n",
        )
        .unwrap();
        fs::write(
            racine.join("Chantiers/Plan.md"),
            "Voir [[Notes]] et [[Projets/Notes#partie]]\n",
        )
        .unwrap();
        fs::write(racine.join("Chantiers/Notes.md"), "rien\n").unwrap();
        fs::write(racine.join("Archives/Plan.md"), "vieux\n").unwrap();
        fs::write(racine.join("Coffre.md"), "x\n").unwrap();
        let avant: Vec<String> = [
            "index.md",
            "Projets/Plan.md",
            "Projets/Notes.md",
            "Archives/Plan.md",
            "Coffre.md",
        ]
        .map(String::from)
        .to_vec();

        let mut reecrites = corriger_dossier(racine, &avant, "Projets", "Chantiers");
        reecrites.sort();
        assert_eq!(reecrites, ["Chantiers/Plan.md", "index.md"]);
        let index = fs::read_to_string(racine.join("index.md")).unwrap();
        // Le lien par chemin suit le dossier ; les autres n'avaient pas besoin de changer.
        assert!(
            index.contains("[[Chantiers/Plan]]") && index.contains("[[Chantiers/Plan|le plan]]"),
            "{index}"
        );
        assert!(index.contains("[[Coffre]]") && index.contains("[[Absente]]"));
        assert!(!index.contains("Projets/"));
        let plan = fs::read_to_string(racine.join("Chantiers/Plan.md")).unwrap();
        assert!(
            plan.contains("[[Notes]]") && !plan.contains("Projets/"),
            "{plan}"
        );
        // Rien à refaire au second passage.
        let apres: Vec<String> = [
            "index.md",
            "Chantiers/Plan.md",
            "Chantiers/Notes.md",
            "Archives/Plan.md",
            "Coffre.md",
        ]
        .map(String::from)
        .to_vec();
        assert!(corriger_dossier(racine, &apres, "Vide", "Autre").is_empty());
    }

    fn cibles(texte: &str) -> Vec<(usize, String)> {
        extraire(texte)
            .into_iter()
            .map(|l| (l.ligne, l.cible))
            .collect()
    }

    #[test]
    fn la_cle_ignore_casse_et_accents_composes_ou_non() {
        assert_eq!(cle(" Comité Sécurité "), "comite securite");
        assert_eq!(cle("Comite\u{301}"), "comite");
        assert_eq!(titre_de("Réunions/Point.MD"), "Point");
        assert_eq!(sans_md("é"), "é");
    }

    #[test]
    fn extrait_les_liens_avec_libelle_et_ancre() {
        let texte = "Voir [[Sauvegardes]] et [[mssql/Index|les index]].\n\n[[ Plan #Étapes ]] puis [[#ici]] et [[]].\n";
        assert_eq!(
            cibles(texte),
            [
                (1, "Sauvegardes".into()),
                (1, "mssql/Index".into()),
                (3, "Plan".into())
            ]
        );
    }

    #[test]
    fn ignore_l_entete_et_le_code() {
        let texte = "---\ntitre: \"[[non]]\"\n---\n`[[non]]` mais [[oui]] et ``a ` [[non]]``\n```sql\nSELECT [[non]]\n```\n~~~\n[[non]]\n```\n~~~\n[[encore]]\n";
        assert_eq!(cibles(texte), [(4, "oui".into()), (12, "encore".into())]);
    }

    #[test]
    fn releve_les_tags_de_l_entete_et_du_texte() {
        let texte = "---\ntags: [MSSQL, \"sécurité\", #prod]\n---\n# Titre\n\nUn #Incident (#p1) et #projet/alpha-, pas #123 ni a#b ni http://x/#ancre ni `#code`.\n";
        assert_eq!(
            tags(texte),
            [
                "incident",
                "mssql",
                "p1",
                "prod",
                "projet/alpha",
                "sécurité"
            ]
        );
    }

    #[test]
    fn lit_les_autres_ecritures_de_tags() {
        assert_eq!(
            tags("---\ntags:\n  - a\n  - \"b c\"\n  - d\ndate: x\n---\n"),
            ["a", "d"]
        );
        assert_eq!(tags("---\ntags: un deux\n---\n"), ["deux", "un"]);
        assert_eq!(tags("---\ntags: seul\n---\n"), ["seul"]);
        assert!(tags("tags: [a]\n\n# Titre sans tag\n").is_empty());
    }

    #[test]
    fn resout_par_titre_puis_par_proximite() {
        let notes = [
            "Plan.md",
            "Projets/Plan.md",
            "Projets/Alpha/Plan.md",
            "Réunions/Comité sécurité.md",
        ];
        assert_eq!(
            resoudre("comite securite", "a.md", notes),
            Some("Réunions/Comité sécurité.md")
        );
        assert_eq!(resoudre("Plan", "a.md", notes), Some("Plan.md"));
        assert_eq!(
            resoudre("Plan", "Projets/b.md", notes),
            Some("Projets/Plan.md")
        );
        assert_eq!(
            resoudre("plan.md", "Projets/Alpha/c.md", notes),
            Some("Projets/Alpha/Plan.md")
        );
        assert_eq!(resoudre("Absent", "a.md", notes), None);
        assert_eq!(resoudre("  ", "a.md", notes), None);
    }

    #[test]
    fn resout_par_fin_de_chemin() {
        let notes = ["Plan.md", "Projets/Plan.md", "Projets/Alpha/Plan.md"];
        assert_eq!(
            resoudre("alpha/plan", "a.md", notes),
            Some("Projets/Alpha/Plan.md")
        );
        assert_eq!(
            resoudre("/Projets/Plan", "a.md", notes),
            Some("Projets/Plan.md")
        );
        assert_eq!(resoudre("ha/Plan", "a.md", notes), None);
    }

    #[test]
    fn reecrit_les_cibles_sans_toucher_au_reste() {
        let texte = "---\nx: [[A]]\n---\n[[A]], [[A|libellé]], [[ A #s ]], `[[A]]`, [[B]]\r\n";
        let corrige = reecrire(texte, |c| (c == "A").then(|| "Nouveau".to_string())).unwrap();
        assert_eq!(corrige, "---\nx: [[A]]\n---\n[[Nouveau]], [[Nouveau|libellé]], [[Nouveau#s ]], `[[A]]`, [[B]]\r\n");
        assert_eq!(reecrire(texte, |_| None), None);
    }

    #[test]
    fn corrige_les_liens_apres_un_renommage() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("Projets")).unwrap();
        fs::write(
            d.path().join("a.md"),
            "[[Vieux]] et [[Projets/Vieux|ici]] et [[Autre]]\n",
        )
        .unwrap();
        fs::write(d.path().join("Projets/Neuf.md"), "moi : [[vieux]]\n").unwrap();
        fs::write(d.path().join("Autre.md"), "rien\n").unwrap();
        let avant = [
            "a.md".to_string(),
            "Projets/Vieux.md".to_string(),
            "Autre.md".to_string(),
        ];
        let sources = [
            "a.md".to_string(),
            "Projets/Vieux.md".to_string(),
            "Autre.md".to_string(),
        ];
        let reecrites = corriger(
            d.path(),
            &sources,
            &avant,
            "Projets/Vieux.md",
            "Projets/Neuf.md",
        );
        assert_eq!(reecrites, ["a.md", "Projets/Neuf.md"]);
        assert_eq!(
            fs::read_to_string(d.path().join("a.md")).unwrap(),
            "[[Neuf]] et [[Neuf|ici]] et [[Autre]]\n"
        );
        assert_eq!(
            fs::read_to_string(d.path().join("Projets/Neuf.md")).unwrap(),
            "moi : [[Neuf]]\n"
        );
    }

    #[test]
    fn un_deplacement_ne_touche_que_les_liens_casses() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("Archives")).unwrap();
        fs::write(d.path().join("a.md"), "[[Plan]] et [[Projets/Plan]]\n").unwrap();
        fs::write(d.path().join("Plan.md"), "").unwrap();
        // Deux notes « Plan » après le déplacement : le titre seul désignerait l'autre.
        let avant = [
            "a.md".to_string(),
            "Plan.md".to_string(),
            "Projets/Plan.md".to_string(),
        ];
        let reecrites = corriger(
            d.path(),
            &["a.md".to_string()],
            &avant,
            "Projets/Plan.md",
            "Archives/Plan.md",
        );
        assert_eq!(reecrites, ["a.md"]);
        assert_eq!(
            fs::read_to_string(d.path().join("a.md")).unwrap(),
            "[[Plan]] et [[Archives/Plan]]\n"
        );
    }
}
