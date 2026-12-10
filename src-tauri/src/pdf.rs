//! Export PDF : la page affichée par la fenêtre est imprimée dans un fichier par le système
//! d'impression de macOS, sans dialogue. La mise en page pour l'impression vient de l'interface.

use std::path::Path;
use std::time::{Duration, Instant};

use tauri::WebviewWindow;

use crate::erreur::{Erreur, Resultat};

const ATTENTE_MAX: Duration = Duration::from_secs(40);

#[cfg(target_os = "macos")]
mod natif {
    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, Sel};
    use objc2::{class, msg_send};
    use objc2_foundation::{NSRect, NSString, NSURL};

    #[link(name = "AppKit", kind = "framework")]
    unsafe extern "C" {
        static NSPrintJobDisposition: &'static NSString;
        static NSPrintSaveJob: &'static NSString;
        static NSPrintJobSavingURL: &'static NSString;
    }

    /// Marge de la page, en points.
    const MARGE: f64 = 54.0;

    /// Imprime la page dans un fichier PDF.
    ///
    /// # Safety
    ///
    /// À appeler sur le fil principal, avec `webview` un WKWebView et `fenetre` sa NSWindow, tous
    /// deux vivants pendant l'appel.
    pub unsafe fn imprimer(webview: *mut AnyObject, fenetre: *mut AnyObject, chemin: &str) {
        // SAFETY: l'appelant garantit le fil principal et des objets vivants du bon type ; chaque
        // message envoyé correspond à une méthode d'AppKit ou de WebKit avec ces types d'arguments.
        unsafe {
            let partage: *mut AnyObject = msg_send![class!(NSPrintInfo), sharedPrintInfo];
            let info: Retained<AnyObject> = msg_send![partage, copy];
            let reglages: *mut AnyObject = msg_send![&*info, dictionary];
            let url = NSURL::fileURLWithPath(&NSString::from_str(chemin));
            let _: () = msg_send![reglages, setObject: NSPrintSaveJob, forKey: NSPrintJobDisposition];
            let _: () = msg_send![reglages, setObject: &*url, forKey: NSPrintJobSavingURL];
            let _: () = msg_send![&*info, setTopMargin: MARGE];
            let _: () = msg_send![&*info, setBottomMargin: MARGE];
            let _: () = msg_send![&*info, setLeftMargin: MARGE];
            let _: () = msg_send![&*info, setRightMargin: MARGE];
            let _: () = msg_send![&*info, setHorizontallyCentered: false];
            let _: () = msg_send![&*info, setVerticallyCentered: false];

            let operation: *mut AnyObject = msg_send![webview, printOperationWithPrintInfo: &*info];
            let _: () = msg_send![operation, setShowsPrintPanel: false];
            let _: () = msg_send![operation, setShowsProgressPanel: false];
            // Sans cadre, la vue d'impression d'une page web produit des pages vides.
            let vue: *mut AnyObject = msg_send![operation, view];
            let cadre: NSRect = msg_send![webview, bounds];
            let _: () = msg_send![vue, setFrame: cadre];
            let _: () = msg_send![
                operation,
                runOperationModalForWindow: fenetre,
                delegate: std::ptr::null_mut::<AnyObject>(),
                didRunSelector: None::<Sel>,
                contextInfo: std::ptr::null_mut::<std::ffi::c_void>()
            ];
        }
    }
}

/// Imprime la page de la fenêtre dans `chemin`, et attend que le fichier soit écrit.
pub fn imprimer(fenetre: &WebviewWindow, chemin: &Path) -> Resultat<()> {
    let _ = std::fs::remove_file(chemin);
    #[cfg(target_os = "macos")]
    {
        let cible = chemin.to_string_lossy().into_owned();
        fenetre
            // SAFETY: `with_webview` exécute sur le fil principal et fournit le WKWebView et la
            // NSWindow de cette fenêtre, vivants pendant l'appel.
            .with_webview(move |webview| unsafe {
                natif::imprimer(webview.inner().cast(), webview.ns_window().cast(), &cible);
            })
            .map_err(|e| Erreur::message(format!("impression impossible : {e}")))?;
    }
    #[cfg(not(target_os = "macos"))]
    if true {
        let _ = fenetre;
        return Err(Erreur::message("l'export PDF n'est pas encore disponible sur ce système"));
    }

    // L'impression se termine en arrière-plan : le fichier est prêt quand sa taille ne bouge plus.
    let depart = Instant::now();
    let mut precedente = 0;
    while depart.elapsed() < ATTENTE_MAX {
        std::thread::sleep(Duration::from_millis(250));
        let taille = std::fs::metadata(chemin).map(|m| m.len()).unwrap_or(0);
        if taille > 0 && taille == precedente {
            return Ok(());
        }
        precedente = taille;
    }
    Err(Erreur::message("le fichier PDF n'a pas été produit"))
}
