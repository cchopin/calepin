//! Langue de l'interface. Le français est la langue du code : les textes y sont écrits en
//! français et servent de clé ; `tr` rend leur traduction quand l'interface est en anglais.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::LazyLock;

use regex::Regex;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Langue {
    Fr,
    En,
}

static ANGLAIS: AtomicBool = AtomicBool::new(false);

pub fn actuelle() -> Langue {
    if ANGLAIS.load(Ordering::Relaxed) { Langue::En } else { Langue::Fr }
}

pub fn definir(langue: Langue) {
    ANGLAIS.store(langue == Langue::En, Ordering::Relaxed);
}

impl Langue {
    pub fn code(self) -> &'static str {
        match self {
            Langue::Fr => "fr",
            Langue::En => "en",
        }
    }
}

/// Réglage « langue du système » : l'interface suit la langue de macOS ou de Windows.
pub const SYSTEME: &str = "systeme";

/// Réglage de langue valide : « fr », « en » ou « systeme ».
pub fn reglage_valide(reglage: &str) -> bool {
    matches!(reglage, "fr" | "en" | SYSTEME)
}

/// Langue que demande un réglage. Tout ce qui n'est ni « fr » ni « en » suit le système.
pub fn voulue(reglage: &str) -> Langue {
    match reglage {
        "fr" => Langue::Fr,
        "en" => Langue::En,
        _ => preferee(sys_locale::get_locales()),
    }
}

/// Première langue que Carnet connaît parmi celles du système, de la préférée à la dernière
/// (« fr-CA », « en_GB »...). Anglais si aucune n'est connue.
fn preferee(langues: impl Iterator<Item = String>) -> Langue {
    langues
        .filter_map(|etiquette| match etiquette.split(['-', '_']).next()?.to_lowercase().as_str() {
            "fr" => Some(Langue::Fr),
            "en" => Some(Langue::En),
            _ => None,
        })
        .next()
        .unwrap_or(Langue::En)
}

/// Texte dans la langue en cours. Un texte sans traduction reste en français.
pub fn tr(texte: &'static str) -> &'static str {
    traduire(texte, actuelle())
}

pub fn traduire(texte: &'static str, langue: Langue) -> &'static str {
    match langue {
        Langue::Fr => texte,
        Langue::En => anglais(texte).unwrap_or(texte),
    }
}

/// Modèles français à trous (`{0}`, `{1}`...) des messages d'erreur et leur traduction : la
/// table de l'interface, lue ici pour répondre en anglais aux commandes des scripts.
static ERREURS: LazyLock<Vec<(Regex, String)>> = LazyLock::new(|| {
    #[derive(serde::Deserialize)]
    struct Section {
        messages: Vec<(String, String)>,
    }
    let sections: Vec<Section> =
        serde_json::from_str(include_str!("../../src/lib/langues/erreurs-en.json")).unwrap_or_default();
    let trou = Regex::new(r"\{\d+\}").unwrap();
    sections
        .into_iter()
        .flat_map(|section| section.messages)
        .filter_map(|(modele, traduction)| {
            let morceaux: Vec<String> = trou.split(&modele).map(regex::escape).collect();
            Regex::new(&format!("(?s)^{}$", morceaux.join("(.+?)"))).ok().map(|motif| (motif, traduction))
        })
        .collect()
});

static TROU: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{(\d+)\}").unwrap());

/// Message d'erreur en anglais, quelle que soit la langue de l'interface. Les messages sont
/// écrits en français dans le code ; les valeurs insérées sont traduites à leur tour quand ce
/// sont des messages, et un message inconnu est rendu tel quel.
pub fn erreur_en_anglais(message: &str) -> String {
    traduire_erreur(message, 0)
}

fn traduire_erreur(message: &str, profondeur: usize) -> String {
    if profondeur > 3 {
        return message.to_string();
    }
    for (motif, traduction) in ERREURS.iter() {
        let Some(trouve) = motif.captures(message) else { continue };
        return TROU
            .replace_all(traduction, |trou: &regex::Captures<'_>| {
                let rang = trou[1].parse::<usize>().ok().and_then(|n| trouve.get(n + 1));
                rang.map_or_else(|| trou[0].to_string(), |valeur| traduire_erreur(valeur.as_str(), profondeur + 1))
            })
            .into_owned();
    }
    message.to_string()
}

/// Textes des menus, de l'icône de la barre de menus et des dialogues du système.
fn anglais(texte: &str) -> Option<&'static str> {
    Some(match texte {
        // Menu de l'application
        "À propos de Carnet" => "About Carnet",
        "Réglages..." => "Settings...",
        "Masquer Carnet" => "Hide Carnet",
        "Masquer les autres" => "Hide Others",
        "Tout afficher" => "Show All",
        "Quitter Carnet" => "Quit Carnet",
        "Langue" => "Language",
        "Langue du système" => "System language",
        // Fichier
        "Fichier" => "File",
        "Nouvelle note" => "New note",
        "Nouvelle note depuis un modèle..." => "New note from a template...",
        "Note de réunion" => "Meeting note",
        "Journal du jour" => "Today's journal",
        "Journal à une date..." => "Journal for a date...",
        "Capture rapide..." => "Quick capture...",
        "Capture rapide" => "Quick capture",
        "Nouveau dossier" => "New folder",
        "Enregistrer" => "Save",
        "Fermer l'onglet" => "Close tab",
        "Renommer la note..." => "Rename note...",
        "Ajouter ou retirer des favoris" => "Add to or remove from favorites",
        "Synchroniser maintenant" => "Sync now",
        "Dépôt distant..." => "Remote repository...",
        "Chiffrement de l'espace..." => "Space encryption...",
        "Compte rendu par mail..." => "Email summary...",
        "Historique de la note..." => "Note history...",
        "Exporter en HTML..." => "Export as HTML...",
        "Exporter en PDF..." => "Export as PDF...",
        "Exporter en Markdown..." => "Export as Markdown...",
        "Partager par un lien..." => "Share by link...",
        // Édition
        "Édition" => "Edit",
        "Annuler" => "Undo",
        "Rétablir" => "Redo",
        "Couper" => "Cut",
        "Copier" => "Copy",
        "Coller" => "Paste",
        "Tout sélectionner" => "Select All",
        "Rechercher dans la note" => "Find in note",
        "Rechercher dans les notes" => "Search all notes",
        // Format et insertion
        "Format" => "Format",
        "Gras" => "Bold",
        "Italique" => "Italic",
        "Code" => "Code",
        "Barré" => "Strikethrough",
        "Cocher ou décocher la case" => "Check or uncheck the box",
        "Insertion" => "Insert",
        "Tableau..." => "Table...",
        "Diagramme" => "Diagram",
        "Organigramme" => "Flowchart",
        "Séquence" => "Sequence",
        "Gantt" => "Gantt",
        "Entités et relations" => "Entities and relationships",
        "États" => "States",
        // Affichage
        "Affichage" => "View",
        "Palette de commandes" => "Command palette",
        "Plan de la note" => "Note outline",
        "Afficher ou masquer la barre latérale" => "Show or hide the sidebar",
        "Replier ou déplier la section" => "Fold or unfold the section",
        "Replier toutes les sections" => "Fold all sections",
        "Déplier toutes les sections" => "Unfold all sections",
        "Actions ouvertes" => "Open actions",
        "Tags" => "Tags",
        "Rétroliens" => "Backlinks",
        "Note précédente" => "Previous note",
        "Note suivante" => "Next note",
        // Fenêtre et aide
        "Fenêtre" => "Window",
        "Réduire" => "Minimize",
        "Plein écran" => "Full Screen",
        "Aide" => "Help",
        "Raccourcis clavier" => "Keyboard shortcuts",
        "Espace d'exemple" => "Example space",
        "Chercher une nouvelle version..." => "Check for a new version...",
        // Icône de la barre de menus
        "Ouvrir Carnet" => "Open Carnet",
        "Carnet : capture rapide" => "Carnet: quick capture",
        // Dialogue du lancement
        "Configuration illisible" => "Unreadable configuration",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traduit_les_erreurs_en_anglais_valeurs_comprises() {
        assert!(ERREURS.len() > 150, "table des traductions illisible");
        assert_eq!(erreur_en_anglais("espace inconnu : pro"), "unknown space: pro");
        assert_eq!(
            erreur_en_anglais("note du jour non créée : accès au fichier impossible : disque plein"),
            "today's note was not created: the file cannot be accessed: disque plein"
        );
        assert_eq!(erreur_en_anglais("argument manquant : nouveau nom"), "missing argument: new name");
        assert_eq!(erreur_en_anglais("message jamais vu"), "message jamais vu");
    }

    #[test]
    fn un_choix_prime_sur_la_langue_du_systeme() {
        assert_eq!(voulue("en"), Langue::En);
        assert_eq!(voulue("fr"), Langue::Fr);
        assert!(reglage_valide(SYSTEME) && !reglage_valide("de") && !reglage_valide(""));
    }

    #[test]
    fn la_langue_du_systeme_est_la_premiere_connue() {
        let preferee = |langues: &[&str]| preferee(langues.iter().map(|l| l.to_string()));
        assert_eq!(preferee(&["fr-FR", "en-US"]), Langue::Fr);
        assert_eq!(preferee(&["en-GB", "fr-FR"]), Langue::En);
        assert_eq!(preferee(&["de-CH", "fr-CH", "en-US"]), Langue::Fr);
        assert_eq!(preferee(&["fr"]), Langue::Fr);
        assert_eq!(preferee(&["FR_ca"]), Langue::Fr);
        // Ni français ni anglais, ou rien d'annoncé : l'anglais. « fro » n'est pas « fr ».
        assert_eq!(preferee(&["ja-JP", "fro"]), Langue::En);
        assert_eq!(preferee(&[]), Langue::En);
    }

    #[test]
    fn un_texte_sans_traduction_reste_en_francais() {
        assert_eq!(traduire("Fichier", Langue::En), "File");
        assert_eq!(traduire("Fichier", Langue::Fr), "Fichier");
        assert_eq!(traduire("Texte inconnu", Langue::En), "Texte inconnu");
    }

    /// Tous les libellés des menus ont une traduction.
    #[test]
    fn les_menus_sont_entierement_traduits() {
        let motif = regex::Regex::new(r#"\bt\("((?:[^"\\]|\\.)*)"\)"#).unwrap();
        for source in [include_str!("menu.rs"), include_str!("barre_menus.rs")] {
            let libelles: Vec<&str> = motif.captures_iter(source).map(|c| c.get(1).unwrap().as_str()).collect();
            assert!(libelles.len() > 3);
            for libelle in libelles {
                assert!(anglais(libelle).is_some(), "sans traduction : {libelle}");
            }
        }
    }
}
