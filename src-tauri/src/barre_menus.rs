//! Icône de la barre de menus de macOS et fenêtre de capture rapide.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::image::Image;
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use crate::langue::tr as t;
use tauri::menu::Menu;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const FENETRE: &str = "capture";
const LARGEUR: f64 = 400.0;
const HAUTEUR: f64 = 214.0;
const ICONE: &[u8] = include_bytes!("../icons/barre-de-menus.png");

fn fenetre(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(FENETRE)
}

/// Dernière fermeture : un clic sur l'icône ferme d'abord la fenêtre (perte du focus), il ne doit
/// pas la rouvrir dans la foulée.
static FERMEE_A: Mutex<Option<Instant>> = Mutex::new(None);

pub fn masquer_capture(app: &AppHandle) {
    if let Some(fenetre) = fenetre(app) {
        if fenetre.is_visible().unwrap_or(false) {
            *FERMEE_A.lock().unwrap() = Some(Instant::now());
        }
        let _ = fenetre.hide();
    }
}

/// Montre la fenêtre de capture : sous l'icône si sa position est connue, sinon en haut de l'écran.
pub fn montrer_capture(app: &AppHandle, sous: Option<(f64, f64)>) {
    let Some(fenetre) = fenetre(app) else { return };
    let echelle = fenetre.scale_factor().unwrap_or(1.0);
    match sous {
        Some((x, y)) => {
            let gauche = (x - LARGEUR * echelle / 2.0).max(8.0 * echelle);
            let _ = fenetre.set_position(PhysicalPosition::new(gauche, y + 6.0 * echelle));
        }
        None => {
            if let Ok(Some(ecran)) = fenetre.primary_monitor() {
                let x = ecran.position().x as f64 + (ecran.size().width as f64 - LARGEUR * echelle) / 2.0;
                let y = ecran.position().y as f64 + ecran.size().height as f64 * 0.2;
                let _ = fenetre.set_position(PhysicalPosition::new(x, y));
            }
        }
    }
    let _ = fenetre.show();
    let _ = fenetre.set_focus();
    // L'interface de capture repart d'un champ vide et relit la liste des espaces.
    let _ = fenetre.emit("capture-ouverte", ());
}

fn basculer_capture(app: &AppHandle, sous: Option<(f64, f64)>) {
    let vient_de_fermer =
        FERMEE_A.lock().unwrap().is_some_and(|instant| instant.elapsed() < Duration::from_millis(400));
    match fenetre(app) {
        Some(f) if f.is_visible().unwrap_or(false) => masquer_capture(app),
        _ if vient_de_fermer => {}
        _ => montrer_capture(app, sous),
    }
}

pub fn montrer_principale(app: &AppHandle) {
    if let Some(principale) = app.get_webview_window("main") {
        let _ = principale.unminimize();
        let _ = principale.show();
        let _ = principale.set_focus();
    }
}

const ICONE_BARRE: &str = "carnet";

fn menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    MenuBuilder::new(app)
        .item(&MenuItemBuilder::with_id("barre-capture", t("Capture rapide")).build(app)?)
        .item(&MenuItemBuilder::with_id("barre-reunion", t("Note de réunion")).build(app)?)
        .separator()
        .item(&MenuItemBuilder::with_id("barre-ouvrir", t("Ouvrir Carnet")).build(app)?)
        .item(&MenuItemBuilder::with_id("barre-quitter", t("Quitter Carnet")).build(app)?)
        .build()
}

/// Remet l'icône, son menu et la fenêtre de capture dans la langue en cours.
pub fn traduire(app: &AppHandle) -> tauri::Result<()> {
    if let Some(icone) = app.tray_by_id(ICONE_BARRE) {
        icone.set_menu(Some(menu(app)?))?;
        icone.set_tooltip(Some(t("Carnet : capture rapide")))?;
    }
    if let Some(fenetre) = fenetre(app) {
        fenetre.set_title(t("Capture rapide"))?;
        fenetre.emit("langue-changee", ())?;
    }
    Ok(())
}

pub fn installer(app: &AppHandle) -> tauri::Result<()> {
    // Fenêtre créée cachée dès le lancement : elle s'affiche ensuite sans délai.
    WebviewWindowBuilder::new(app, FENETRE, WebviewUrl::App("index.html".into()))
        .title(t("Capture rapide"))
        .inner_size(LARGEUR, HAUTEUR)
        .resizable(false)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .build()?;

    let menu = menu(app)?;

    TrayIconBuilder::with_id(ICONE_BARRE)
        // Image modèle : macOS l'adapte au thème clair ou sombre de la barre de menus.
        .icon_templated(Image::from_bytes(ICONE)?)
        .tooltip(t("Carnet : capture rapide"))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, evenement| match evenement.id().as_ref() {
            "barre-capture" => montrer_capture(app, None),
            "barre-reunion" => crate::commandes::note_reunion_demandee(app),
            "barre-ouvrir" => montrer_principale(app),
            "barre-quitter" => {
                montrer_principale(app);
                let _ = app.emit(crate::menu::EVENEMENT, "quitter");
            }
            _ => {}
        })
        .on_tray_icon_event(|icone, evenement| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, rect, .. } =
                evenement
            {
                let position = rect.position.to_physical::<f64>(1.0);
                let taille = rect.size.to_physical::<f64>(1.0);
                basculer_capture(icone.app_handle(), Some((position.x + taille.width / 2.0, position.y + taille.height)));
            }
        })
        .build(app)?;
    Ok(())
}
