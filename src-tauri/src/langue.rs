//! Langue de l'interface. Le français est la langue du code : les textes y sont écrits en
//! français et servent de clé ; `tr` rend leur traduction quand l'interface est en anglais.

use std::sync::atomic::{AtomicBool, Ordering};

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

/// Langue d'origine de cette version de Carnet. Carnet est publié en deux versions, française
/// et anglaise : la seconde est compilée avec `CARNET_LANGUE=en`.
pub const ORIGINE: Langue = origine(option_env!("CARNET_LANGUE"));

const fn origine(variable: Option<&str>) -> Langue {
    match variable {
        Some(v) if matches!(v.as_bytes(), b"en") => Langue::En,
        _ => Langue::Fr,
    }
}

/// Réglage de langue valide : « fr » ou « en ».
pub fn reglage_valide(reglage: &str) -> bool {
    matches!(reglage, "fr" | "en")
}

/// Langue à retenir : celle du réglage s'il y en a un, sinon `origine`, celle de la version installée.
pub fn voulue(reglage: Option<&str>, origine: Langue) -> Langue {
    match reglage {
        Some("fr") => Langue::Fr,
        Some("en") => Langue::En,
        _ => origine,
    }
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
    fn le_reglage_prime_sur_la_version_installee() {
        assert_eq!(voulue(Some("en"), Langue::Fr), Langue::En);
        assert_eq!(voulue(Some("fr"), Langue::En), Langue::Fr);
    }

    #[test]
    fn sans_reglage_la_langue_est_celle_de_la_version() {
        assert_eq!(voulue(None, Langue::Fr), Langue::Fr);
        assert_eq!(voulue(None, Langue::En), Langue::En);
        assert_eq!(voulue(Some("xx"), Langue::En), Langue::En);
        assert_eq!(origine(Some("en")), Langue::En);
        assert_eq!(origine(Some("fr")), Langue::Fr);
        assert_eq!(origine(None), Langue::Fr);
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
