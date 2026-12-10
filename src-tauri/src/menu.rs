//! Barre de menus, dans la langue de l'interface. Les entrées propres à Carnet sont relayées
//! à l'interface par l'événement `menu`.

use tauri::menu::{AboutMetadata, Menu, MenuBuilder, MenuItemBuilder, PredefinedMenuItem, SubmenuBuilder};
use tauri::{AppHandle, Emitter, Wry};

use crate::langue::tr as t;

pub const EVENEMENT: &str = "menu";

pub fn construire(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let application = SubmenuBuilder::new(app, "Carnet")
        .item(&PredefinedMenuItem::about(app, Some(t("À propos de Carnet")), Some(AboutMetadata::default()))?)
        .separator()
        .item(&MenuItemBuilder::with_id("reglages", t("Réglages...")).accelerator("CmdOrCtrl+,").build(app)?)
        .separator()
        .item(&PredefinedMenuItem::hide(app, Some(t("Masquer Carnet")))?)
        .item(&PredefinedMenuItem::hide_others(app, Some(t("Masquer les autres")))?)
        .item(&PredefinedMenuItem::show_all(app, Some(t("Tout afficher")))?)
        .separator()
        // Entrée propre à Carnet : les notes sont enregistrées et synchronisées avant de quitter.
        .item(&MenuItemBuilder::with_id("quitter", t("Quitter Carnet")).accelerator("CmdOrCtrl+Q").build(app)?)
        .build()?;

    let fichier = SubmenuBuilder::new(app, t("Fichier"))
        .item(&MenuItemBuilder::with_id("nouvelle-note", t("Nouvelle note")).accelerator("CmdOrCtrl+N").build(app)?)
        // Sans raccourci affiché : celui de la note de réunion est global et réglable.
        .item(&MenuItemBuilder::with_id("note-modele", t("Nouvelle note depuis un modèle...")).build(app)?)
        .item(&MenuItemBuilder::with_id("note-reunion", t("Note de réunion")).build(app)?)
        .item(&MenuItemBuilder::with_id("journal", t("Journal du jour")).accelerator("CmdOrCtrl+J").build(app)?)
        .item(&MenuItemBuilder::with_id("capture-rapide", t("Capture rapide...")).build(app)?)
        .item(
            &MenuItemBuilder::with_id("nouveau-dossier", t("Nouveau dossier"))
                .accelerator("CmdOrCtrl+Shift+N")
                .build(app)?,
        )
        .separator()
        .item(&MenuItemBuilder::with_id("enregistrer", t("Enregistrer")).accelerator("CmdOrCtrl+S").build(app)?)
        .item(&MenuItemBuilder::with_id("fermer-onglet", t("Fermer l'onglet")).accelerator("CmdOrCtrl+W").build(app)?)
        .item(&MenuItemBuilder::with_id("renommer-note", t("Renommer la note...")).build(app)?)
        .item(&MenuItemBuilder::with_id("favori", t("Ajouter ou retirer des favoris")).build(app)?)
        .separator()
        .item(
            &MenuItemBuilder::with_id("synchroniser", t("Synchroniser maintenant"))
                .accelerator("CmdOrCtrl+Shift+S")
                .build(app)?,
        )
        .item(&MenuItemBuilder::with_id("depot-distant", t("Dépôt distant...")).build(app)?)
        .item(&MenuItemBuilder::with_id("chiffrement", t("Chiffrement de l'espace...")).build(app)?)
        .separator()
        .item(&MenuItemBuilder::with_id("compte-rendu", t("Compte rendu par mail...")).build(app)?)
        .separator()
        .item(
            &MenuItemBuilder::with_id("historique", t("Historique de la note..."))
                .accelerator("CmdOrCtrl+Shift+H")
                .build(app)?,
        )
        .item(&MenuItemBuilder::with_id("exporter-html", t("Exporter en HTML...")).build(app)?)
        .item(&MenuItemBuilder::with_id("exporter-pdf", t("Exporter en PDF...")).build(app)?)
        .item(&MenuItemBuilder::with_id("exporter-md", t("Exporter en Markdown...")).build(app)?)
        .separator()
        .item(&MenuItemBuilder::with_id("partager", t("Partager par un lien...")).build(app)?)
        .build()?;

    let edition = SubmenuBuilder::new(app, t("Édition"))
        .item(&PredefinedMenuItem::undo(app, Some(t("Annuler")))?)
        .item(&PredefinedMenuItem::redo(app, Some(t("Rétablir")))?)
        .separator()
        .item(&PredefinedMenuItem::cut(app, Some(t("Couper")))?)
        .item(&PredefinedMenuItem::copy(app, Some(t("Copier")))?)
        .item(&PredefinedMenuItem::paste(app, Some(t("Coller")))?)
        .item(&PredefinedMenuItem::select_all(app, Some(t("Tout sélectionner")))?)
        .separator()
        .item(
            &MenuItemBuilder::with_id("chercher-note", t("Rechercher dans la note")).accelerator("CmdOrCtrl+F").build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("rechercher", t("Rechercher dans les notes"))
                .accelerator("CmdOrCtrl+Shift+F")
                .build(app)?,
        )
        .build()?;

    let diagramme = |id: &str, libelle: &str| MenuItemBuilder::with_id(format!("diagramme-{id}"), libelle).build(app);
    let diagrammes = SubmenuBuilder::new(app, t("Diagramme"))
        .item(&diagramme("flowchart", t("Organigramme"))?)
        .item(&diagramme("sequence", t("Séquence"))?)
        .item(&diagramme("gantt", t("Gantt"))?)
        .item(&diagramme("er", t("Entités et relations"))?)
        .item(&diagramme("etat", t("États"))?)
        .build()?;

    let insertion = SubmenuBuilder::new(app, t("Insertion"))
        .item(
            &MenuItemBuilder::with_id("inserer-tableau", t("Tableau..."))
                .accelerator("CmdOrCtrl+Alt+T")
                .build(app)?,
        )
        .item(&diagrammes)
        .build()?;

    let format = SubmenuBuilder::new(app, t("Format"))
        .item(&MenuItemBuilder::with_id("format-gras", t("Gras")).accelerator("CmdOrCtrl+B").build(app)?)
        .item(&MenuItemBuilder::with_id("format-italique", t("Italique")).accelerator("CmdOrCtrl+I").build(app)?)
        .item(&MenuItemBuilder::with_id("format-code", t("Code")).accelerator("CmdOrCtrl+E").build(app)?)
        .item(&MenuItemBuilder::with_id("format-barre", t("Barré")).accelerator("CmdOrCtrl+Shift+X").build(app)?)
        .separator()
        // Sans raccourci de menu : Cmd+Entrée sert aussi à valider la capture rapide.
        .item(&MenuItemBuilder::with_id("format-case", t("Cocher ou décocher la case")).build(app)?)
        .build()?;

    let affichage = SubmenuBuilder::new(app, t("Affichage"))
        .item(&MenuItemBuilder::with_id("palette", t("Palette de commandes")).accelerator("CmdOrCtrl+K").build(app)?)
        .item(&MenuItemBuilder::with_id("plan", t("Plan de la note")).accelerator("CmdOrCtrl+Shift+O").build(app)?)
        .item(
            &MenuItemBuilder::with_id("volet-lateral", t("Afficher ou masquer la barre latérale"))
                .accelerator("CmdOrCtrl+Alt+S")
                .build(app)?,
        )
        .separator()
        .item(
            &MenuItemBuilder::with_id("actions-ouvertes", t("Actions ouvertes"))
                .accelerator("CmdOrCtrl+Shift+A")
                .build(app)?,
        )
        .item(&MenuItemBuilder::with_id("tags", t("Tags")).accelerator("CmdOrCtrl+Shift+T").build(app)?)
        .item(&MenuItemBuilder::with_id("retroliens", t("Rétroliens")).accelerator("CmdOrCtrl+Shift+B").build(app)?)
        .separator()
        .item(
            &MenuItemBuilder::with_id("note-precedente", t("Note précédente"))
                .accelerator("CmdOrCtrl+Alt+Left")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("note-suivante", t("Note suivante"))
                .accelerator("CmdOrCtrl+Alt+Right")
                .build(app)?,
        )
        .build()?;

    let fenetre = SubmenuBuilder::new(app, t("Fenêtre"))
        .item(&PredefinedMenuItem::minimize(app, Some(t("Réduire")))?)
        .item(&PredefinedMenuItem::fullscreen(app, Some(t("Plein écran")))?)
        .build()?;

    let aide = SubmenuBuilder::new(app, t("Aide"))
        .item(&MenuItemBuilder::with_id("raccourcis", t("Raccourcis clavier")).build(app)?)
        .item(&MenuItemBuilder::with_id("espace-exemple", t("Espace d'exemple")).build(app)?)
        .separator()
        .item(&MenuItemBuilder::with_id("mise-a-jour", t("Chercher une nouvelle version...")).build(app)?)
        .build()?;

    MenuBuilder::new(app).items(&[&application, &fichier, &edition, &format, &insertion, &affichage, &fenetre, &aide]).build()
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
