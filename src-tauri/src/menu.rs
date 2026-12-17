//! Barre de menus, dans la langue de l'interface. Les entrées propres à Carnet sont relayées
//! à l'interface par l'événement `menu`.

use tauri::menu::{AboutMetadata, CheckMenuItemBuilder, Menu, MenuBuilder, MenuItem, MenuItemBuilder, PredefinedMenuItem, Submenu, SubmenuBuilder};
use tauri::{AppHandle, Emitter, Manager, Wry};

use crate::langue::tr as t;

pub const EVENEMENT: &str = "menu";

type Sousmenu = tauri::Result<Submenu<Wry>>;

/// Entrée propre à Carnet, sans raccourci affiché.
fn entree(app: &AppHandle, id: &str, libelle: &str) -> tauri::Result<MenuItem<Wry>> {
    MenuItemBuilder::with_id(id, libelle).build(app)
}

/// Entrée propre à Carnet, avec son raccourci.
fn raccourci(app: &AppHandle, id: &str, libelle: &str, touches: &str) -> tauri::Result<MenuItem<Wry>> {
    MenuItemBuilder::with_id(id, libelle).accelerator(touches).build(app)
}

/// Met en place la barre de menus, ou la remplace quand la langue change.
pub fn installer(app: &AppHandle) -> tauri::Result<()> {
    app.set_menu(construire(app)?).map(|_| ())
}

fn construire(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    MenuBuilder::new(app)
        .items(&[
            &application(app)?,
            &fichier(app)?,
            &edition(app)?,
            &format(app)?,
            &insertion(app)?,
            &affichage(app)?,
            &fenetre(app)?,
            &aide(app)?,
        ])
        .build()
}

fn application(app: &AppHandle) -> Sousmenu {
    SubmenuBuilder::new(app, "Carnet")
        .item(&PredefinedMenuItem::about(app, Some(t("À propos de Carnet")), Some(AboutMetadata::default()))?)
        .separator()
        .item(&raccourci(app, "reglages", t("Réglages..."), "CmdOrCtrl+,")?)
        .item(&langues(app)?)
        .separator()
        .item(&PredefinedMenuItem::hide(app, Some(t("Masquer Carnet")))?)
        .item(&PredefinedMenuItem::hide_others(app, Some(t("Masquer les autres")))?)
        .item(&PredefinedMenuItem::show_all(app, Some(t("Tout afficher")))?)
        .separator()
        // Entrée propre à Carnet : les notes sont enregistrées et synchronisées avant de quitter.
        .item(&raccourci(app, "quitter", t("Quitter Carnet"), "CmdOrCtrl+Q")?)
        .build()
}

/// Choix de la langue. « Français » et « English » restent écrits dans leur langue : chacun
/// retrouve la sienne, même depuis une interface qu'il ne lit pas.
fn langues(app: &AppHandle) -> Sousmenu {
    let reglage = app.state::<crate::commandes::Etat>().config.lock().unwrap().reglage_langue();
    let choix = |code: &str, libelle: &str| {
        CheckMenuItemBuilder::with_id(format!("langue-{code}"), libelle).checked(reglage == code).build(app)
    };
    SubmenuBuilder::new(app, t("Langue"))
        .item(&choix(crate::langue::SYSTEME, t("Langue du système"))?)
        .separator()
        .item(&choix("fr", "Français")?)
        .item(&choix("en", "English")?)
        .build()
}

fn fichier(app: &AppHandle) -> Sousmenu {
    SubmenuBuilder::new(app, t("Fichier"))
        .item(&raccourci(app, "nouvelle-note", t("Nouvelle note"), "CmdOrCtrl+N")?)
        // Sans raccourci affiché : celui de la note de réunion est global et réglable.
        .item(&entree(app, "note-modele", t("Nouvelle note depuis un modèle..."))?)
        .item(&entree(app, "note-reunion", t("Note de réunion"))?)
        .item(&raccourci(app, "journal", t("Journal du jour"), "CmdOrCtrl+J")?)
        .item(&raccourci(app, "journal-date", t("Journal à une date..."), "CmdOrCtrl+Shift+J")?)
        .item(&entree(app, "capture-rapide", t("Capture rapide..."))?)
        .item(&raccourci(app, "nouveau-dossier", t("Nouveau dossier"), "CmdOrCtrl+Shift+N")?)
        .separator()
        .item(&raccourci(app, "enregistrer", t("Enregistrer"), "CmdOrCtrl+S")?)
        .item(&raccourci(app, "fermer-onglet", t("Fermer l'onglet"), "CmdOrCtrl+W")?)
        .item(&entree(app, "renommer-note", t("Renommer la note..."))?)
        .item(&entree(app, "favori", t("Ajouter ou retirer des favoris"))?)
        .separator()
        .item(&raccourci(app, "synchroniser", t("Synchroniser maintenant"), "CmdOrCtrl+Shift+S")?)
        .item(&entree(app, "depot-distant", t("Dépôt distant..."))?)
        .item(&entree(app, "chiffrement", t("Chiffrement de l'espace..."))?)
        .separator()
        .item(&entree(app, "compte-rendu", t("Compte rendu par mail..."))?)
        .separator()
        .item(&raccourci(app, "historique", t("Historique de la note..."), "CmdOrCtrl+Shift+H")?)
        .item(&entree(app, "exporter-html", t("Exporter en HTML..."))?)
        .item(&entree(app, "exporter-pdf", t("Exporter en PDF..."))?)
        .item(&entree(app, "exporter-md", t("Exporter en Markdown..."))?)
        .separator()
        .item(&entree(app, "partager", t("Partager par un lien..."))?)
        .build()
}

fn edition(app: &AppHandle) -> Sousmenu {
    SubmenuBuilder::new(app, t("Édition"))
        .item(&PredefinedMenuItem::undo(app, Some(t("Annuler")))?)
        .item(&PredefinedMenuItem::redo(app, Some(t("Rétablir")))?)
        .separator()
        .item(&PredefinedMenuItem::cut(app, Some(t("Couper")))?)
        .item(&PredefinedMenuItem::copy(app, Some(t("Copier")))?)
        .item(&PredefinedMenuItem::paste(app, Some(t("Coller")))?)
        .item(&PredefinedMenuItem::select_all(app, Some(t("Tout sélectionner")))?)
        .separator()
        .item(&raccourci(app, "chercher-note", t("Rechercher dans la note"), "CmdOrCtrl+F")?)
        .item(&raccourci(app, "rechercher", t("Rechercher dans les notes"), "CmdOrCtrl+Shift+F")?)
        .build()
}

fn format(app: &AppHandle) -> Sousmenu {
    SubmenuBuilder::new(app, t("Format"))
        .item(&raccourci(app, "format-gras", t("Gras"), "CmdOrCtrl+B")?)
        .item(&raccourci(app, "format-italique", t("Italique"), "CmdOrCtrl+I")?)
        .item(&raccourci(app, "format-code", t("Code"), "CmdOrCtrl+E")?)
        .item(&raccourci(app, "format-barre", t("Barré"), "CmdOrCtrl+Shift+X")?)
        .separator()
        // Sans raccourci de menu : Cmd+Entrée sert aussi à valider la capture rapide.
        .item(&entree(app, "format-case", t("Cocher ou décocher la case"))?)
        .build()
}

fn diagrammes(app: &AppHandle) -> Sousmenu {
    SubmenuBuilder::new(app, t("Diagramme"))
        .item(&entree(app, "diagramme-flowchart", t("Organigramme"))?)
        .item(&entree(app, "diagramme-sequence", t("Séquence"))?)
        .item(&entree(app, "diagramme-gantt", t("Gantt"))?)
        .item(&entree(app, "diagramme-er", t("Entités et relations"))?)
        .item(&entree(app, "diagramme-etat", t("États"))?)
        .build()
}

fn insertion(app: &AppHandle) -> Sousmenu {
    SubmenuBuilder::new(app, t("Insertion"))
        .item(&raccourci(app, "inserer-tableau", t("Tableau..."), "CmdOrCtrl+Alt+T")?)
        .item(&diagrammes(app)?)
        .build()
}

/// Menu du clic droit dans le texte d'une note : presse-papiers, insertion, mise en forme.
/// Ses entrées portent les identifiants de la barre de menus et sont relayées comme elles ; les
/// raccourcis n'y sont pas répétés.
pub fn editeur(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    MenuBuilder::new(app)
        .item(&PredefinedMenuItem::cut(app, Some(t("Couper")))?)
        .item(&PredefinedMenuItem::copy(app, Some(t("Copier")))?)
        .item(&PredefinedMenuItem::paste(app, Some(t("Coller")))?)
        .item(&PredefinedMenuItem::select_all(app, Some(t("Tout sélectionner")))?)
        .separator()
        .item(&entree(app, "inserer-tableau", t("Tableau..."))?)
        .item(&diagrammes(app)?)
        .separator()
        .item(&entree(app, "format-gras", t("Gras"))?)
        .item(&entree(app, "format-italique", t("Italique"))?)
        .item(&entree(app, "format-code", t("Code"))?)
        .item(&entree(app, "format-barre", t("Barré"))?)
        .item(&entree(app, "format-case", t("Cocher ou décocher la case"))?)
        .build()
}

fn affichage(app: &AppHandle) -> Sousmenu {
    SubmenuBuilder::new(app, t("Affichage"))
        .item(&raccourci(app, "palette", t("Palette de commandes"), "CmdOrCtrl+K")?)
        .item(&raccourci(app, "plan", t("Plan de la note"), "CmdOrCtrl+Shift+O")?)
        .item(&raccourci(app, "volet-lateral", t("Afficher ou masquer la barre latérale"), "CmdOrCtrl+Alt+S")?)
        .separator()
        .item(&raccourci(app, "pli-section", t("Replier ou déplier la section"), "CmdOrCtrl+Alt+R")?)
        .item(&entree(app, "pli-tout", t("Replier toutes les sections"))?)
        .item(&entree(app, "pli-rien", t("Déplier toutes les sections"))?)
        .separator()
        .item(&raccourci(app, "actions-ouvertes", t("Actions ouvertes"), "CmdOrCtrl+Shift+A")?)
        .item(&raccourci(app, "tags", t("Tags"), "CmdOrCtrl+Shift+T")?)
        .item(&raccourci(app, "retroliens", t("Rétroliens"), "CmdOrCtrl+Shift+B")?)
        .separator()
        .item(&raccourci(app, "note-precedente", t("Note précédente"), "CmdOrCtrl+Alt+Left")?)
        .item(&raccourci(app, "note-suivante", t("Note suivante"), "CmdOrCtrl+Alt+Right")?)
        .build()
}

fn fenetre(app: &AppHandle) -> Sousmenu {
    SubmenuBuilder::new(app, t("Fenêtre"))
        .item(&PredefinedMenuItem::minimize(app, Some(t("Réduire")))?)
        .item(&PredefinedMenuItem::fullscreen(app, Some(t("Plein écran")))?)
        .build()
}

fn aide(app: &AppHandle) -> Sousmenu {
    SubmenuBuilder::new(app, t("Aide"))
        .item(&entree(app, "raccourcis", t("Raccourcis clavier"))?)
        .item(&entree(app, "espace-exemple", t("Espace d'exemple"))?)
        .separator()
        .item(&entree(app, "mise-a-jour", t("Chercher une nouvelle version..."))?)
        .build()
}

pub fn relayer(app: &AppHandle, identifiant: &str) {
    if identifiant == "capture-rapide" {
        crate::barre_menus::montrer_capture(app, None);
        return;
    }
    if identifiant.starts_with("barre-") {
        return; // menu de l'icône de la barre de menus, traité par elle
    }
    let _ = app.emit(EVENEMENT, identifiant);
}
