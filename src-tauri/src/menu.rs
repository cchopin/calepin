//! Barre de menus en français. Les entrées propres à Carnet sont relayées
//! à l'interface par l'événement `menu`.

use tauri::menu::{
    AboutMetadata, Menu, MenuBuilder, MenuItemBuilder, PredefinedMenuItem, SubmenuBuilder,
};
use tauri::{AppHandle, Emitter, Wry};

pub const EVENEMENT: &str = "menu";

pub fn construire(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let application = SubmenuBuilder::new(app, "Carnet")
        .item(&PredefinedMenuItem::about(
            app,
            Some("À propos de Carnet"),
            Some(AboutMetadata::default()),
        )?)
        .separator()
        .item(
            &MenuItemBuilder::with_id("reglages", "Réglages...")
                .accelerator("CmdOrCtrl+,")
                .build(app)?,
        )
        .separator()
        .item(&PredefinedMenuItem::hide(app, Some("Masquer Carnet"))?)
        .item(&PredefinedMenuItem::hide_others(
            app,
            Some("Masquer les autres"),
        )?)
        .item(&PredefinedMenuItem::show_all(app, Some("Tout afficher"))?)
        .separator()
        // Entrée propre à Carnet : les notes sont enregistrées et synchronisées avant de quitter.
        .item(
            &MenuItemBuilder::with_id("quitter", "Quitter Carnet")
                .accelerator("CmdOrCtrl+Q")
                .build(app)?,
        )
        .build()?;

    let fichier = SubmenuBuilder::new(app, "Fichier")
        .item(
            &MenuItemBuilder::with_id("nouvelle-note", "Nouvelle note")
                .accelerator("CmdOrCtrl+N")
                .build(app)?,
        )
        // Sans raccourci affiché : celui de la note de réunion est global et réglable.
        .item(
            &MenuItemBuilder::with_id("note-modele", "Nouvelle note depuis un modèle...")
                .build(app)?,
        )
        .item(&MenuItemBuilder::with_id("note-reunion", "Note de réunion").build(app)?)
        .item(
            &MenuItemBuilder::with_id("journal", "Journal du jour")
                .accelerator("CmdOrCtrl+J")
                .build(app)?,
        )
        .item(&MenuItemBuilder::with_id("capture-rapide", "Capture rapide...").build(app)?)
        .item(
            &MenuItemBuilder::with_id("nouveau-dossier", "Nouveau dossier")
                .accelerator("CmdOrCtrl+Shift+N")
                .build(app)?,
        )
        .separator()
        .item(
            &MenuItemBuilder::with_id("enregistrer", "Enregistrer")
                .accelerator("CmdOrCtrl+S")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("fermer-onglet", "Fermer l'onglet")
                .accelerator("CmdOrCtrl+W")
                .build(app)?,
        )
        .item(&MenuItemBuilder::with_id("renommer-note", "Renommer la note...").build(app)?)
        .item(&MenuItemBuilder::with_id("favori", "Ajouter ou retirer des favoris").build(app)?)
        .separator()
        .item(
            &MenuItemBuilder::with_id("synchroniser", "Synchroniser maintenant")
                .accelerator("CmdOrCtrl+Shift+S")
                .build(app)?,
        )
        .item(&MenuItemBuilder::with_id("depot-distant", "Dépôt distant...").build(app)?)
        .item(&MenuItemBuilder::with_id("chiffrement", "Chiffrement de l'espace...").build(app)?)
        .separator()
        .item(&MenuItemBuilder::with_id("compte-rendu", "Compte rendu par mail...").build(app)?)
        .separator()
        .item(
            &MenuItemBuilder::with_id("historique", "Historique de la note...")
                .accelerator("CmdOrCtrl+Shift+H")
                .build(app)?,
        )
        .item(&MenuItemBuilder::with_id("exporter-html", "Exporter en HTML...").build(app)?)
        .item(&MenuItemBuilder::with_id("exporter-pdf", "Exporter en PDF...").build(app)?)
        .item(&MenuItemBuilder::with_id("exporter-md", "Exporter en Markdown...").build(app)?)
        .separator()
        .item(&MenuItemBuilder::with_id("partager", "Partager par un lien...").build(app)?)
        .build()?;

    let edition = SubmenuBuilder::new(app, "Édition")
        .item(&PredefinedMenuItem::undo(app, Some("Annuler"))?)
        .item(&PredefinedMenuItem::redo(app, Some("Rétablir"))?)
        .separator()
        .item(&PredefinedMenuItem::cut(app, Some("Couper"))?)
        .item(&PredefinedMenuItem::copy(app, Some("Copier"))?)
        .item(&PredefinedMenuItem::paste(app, Some("Coller"))?)
        .item(&PredefinedMenuItem::select_all(
            app,
            Some("Tout sélectionner"),
        )?)
        .separator()
        .item(
            &MenuItemBuilder::with_id("chercher-note", "Rechercher dans la note")
                .accelerator("CmdOrCtrl+F")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("rechercher", "Rechercher dans les notes")
                .accelerator("CmdOrCtrl+Shift+F")
                .build(app)?,
        )
        .build()?;

    let diagramme = |id: &str, libelle: &str| {
        MenuItemBuilder::with_id(format!("diagramme-{id}"), libelle).build(app)
    };
    let diagrammes = SubmenuBuilder::new(app, "Diagramme")
        .item(&diagramme("flowchart", "Organigramme")?)
        .item(&diagramme("sequence", "Séquence")?)
        .item(&diagramme("gantt", "Gantt")?)
        .item(&diagramme("er", "Entités et relations")?)
        .item(&diagramme("etat", "États")?)
        .build()?;

    let insertion = SubmenuBuilder::new(app, "Insertion")
        .item(
            &MenuItemBuilder::with_id("inserer-tableau", "Tableau...")
                .accelerator("CmdOrCtrl+Alt+T")
                .build(app)?,
        )
        .item(&diagrammes)
        .build()?;

    let format = SubmenuBuilder::new(app, "Format")
        .item(
            &MenuItemBuilder::with_id("format-gras", "Gras")
                .accelerator("CmdOrCtrl+B")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("format-italique", "Italique")
                .accelerator("CmdOrCtrl+I")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("format-code", "Code")
                .accelerator("CmdOrCtrl+E")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("format-barre", "Barré")
                .accelerator("CmdOrCtrl+Shift+X")
                .build(app)?,
        )
        .separator()
        // Sans raccourci de menu : Cmd+Entrée sert aussi à valider la capture rapide.
        .item(&MenuItemBuilder::with_id("format-case", "Cocher ou décocher la case").build(app)?)
        .build()?;

    let affichage = SubmenuBuilder::new(app, "Affichage")
        .item(
            &MenuItemBuilder::with_id("palette", "Palette de commandes")
                .accelerator("CmdOrCtrl+K")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("plan", "Plan de la note")
                .accelerator("CmdOrCtrl+Shift+O")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("volet-lateral", "Afficher ou masquer la barre latérale")
                .accelerator("CmdOrCtrl+Alt+S")
                .build(app)?,
        )
        .separator()
        .item(
            &MenuItemBuilder::with_id("actions-ouvertes", "Actions ouvertes")
                .accelerator("CmdOrCtrl+Shift+A")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("tags", "Tags")
                .accelerator("CmdOrCtrl+Shift+T")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("retroliens", "Rétroliens")
                .accelerator("CmdOrCtrl+Shift+B")
                .build(app)?,
        )
        .separator()
        .item(
            &MenuItemBuilder::with_id("note-precedente", "Note précédente")
                .accelerator("CmdOrCtrl+Alt+Left")
                .build(app)?,
        )
        .item(
            &MenuItemBuilder::with_id("note-suivante", "Note suivante")
                .accelerator("CmdOrCtrl+Alt+Right")
                .build(app)?,
        )
        .build()?;

    let fenetre = SubmenuBuilder::new(app, "Fenêtre")
        .item(&PredefinedMenuItem::minimize(app, Some("Réduire"))?)
        .item(&PredefinedMenuItem::fullscreen(app, Some("Plein écran"))?)
        .build()?;

    let aide = SubmenuBuilder::new(app, "Aide")
        .item(&MenuItemBuilder::with_id("raccourcis", "Raccourcis clavier").build(app)?)
        .build()?;

    MenuBuilder::new(app)
        .items(&[
            &application,
            &fichier,
            &edition,
            &format,
            &insertion,
            &affichage,
            &fenetre,
            &aide,
        ])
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
