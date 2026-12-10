//! Commandes exposées à l'interface.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};

use percent_encoding::percent_decode_str;
use tauri::ipc::{InvokeBody, Request};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::actions::Action;
use crate::calendrier;
use crate::chiffrement;
use crate::favoris;
use crate::ordre;
use crate::config::{self, Config};
use crate::journal;
use crate::liens;
use crate::modeles::{self, Modele};
use crate::recherche::{self, Index, NoteListee, Resultat as Trouve, Retrolien, TagCompte};
use crate::reunions::{self, Evenement};
use crate::erreur::{Erreur, Resultat};
use crate::espaces;
use crate::exemple;
use crate::fichiers::{self, Noeud};
use crate::git::{self, Bilan, Choix, Conflit, Depot, EtatSynchro, Version};
use crate::partage::{self, Inscrit, Partage, Publication};
use crate::secrets;
use crate::surveillance::{self, Surveillance};

pub struct Etat {
    pub dossier_config: PathBuf,
    pub config: Mutex<Config>,
    pub surveillance: Mutex<Option<Surveillance>>,
    /// Un verrou par dépôt : deux opérations Git ne s'y croisent jamais, même venues de deux
    /// espaces qui le partagent.
    pub verrous: Mutex<HashMap<String, Arc<Mutex<()>>>>,
    /// Index de recherche plein texte, partagé avec la surveillance des fichiers.
    pub index: Arc<RwLock<Index>>,
}

impl Etat {
    fn racine(&self, espace: &str) -> Resultat<PathBuf> {
        Ok(self.config.lock().unwrap().espace(espace)?.chemin.clone())
    }

    /// Dépôt qui porte l'espace : son dossier, ou le dépôt Carnet dont il est un dossier.
    fn depot(&self, espace: &str) -> Resultat<Depot> {
        Ok(git::depot_de(&self.racine(espace)?))
    }

    fn verrou(&self, depot: &Path) -> Arc<Mutex<()>> {
        self.verrous.lock().unwrap().entry(depot.to_string_lossy().into_owned()).or_default().clone()
    }

    /// Exécute une opération Git sur le dépôt d'un espace, seule dans ce dépôt.
    fn dans_depot<T>(&self, espace: &str, f: impl FnOnce(&Depot) -> Resultat<T>) -> Resultat<T> {
        let depot = self.depot(espace)?;
        let verrou = self.verrou(&depot.racine);
        let _garde = verrou.lock().unwrap_or_else(|e| e.into_inner());
        f(&depot)
    }

    /// Applique une modification à la configuration et l'enregistre.
    /// En cas d'échec, la configuration en mémoire reste inchangée.
    fn modifier(&self, f: impl FnOnce(&mut Config) -> Resultat<()>) -> Resultat<Config> {
        let mut courante = self.config.lock().unwrap();
        let mut copie = courante.clone();
        f(&mut copie)?;
        config::enregistrer(&self.dossier_config, &copie)?;
        *courante = copie.clone();
        Ok(copie)
    }

    /// À appeler au démarrage et après tout changement de la liste des espaces :
    /// autorise l'affichage des images des espaces et relance leur surveillance.
    pub fn appliquer_espaces(&self, app: &AppHandle) {
        let espaces = self.config.lock().unwrap().espaces.clone();
        modeles::definir_espaces(espaces.iter().map(|e| (e.id.clone(), e.chemin.clone())).collect());
        for espace in &espaces {
            if let Err(e) = app.asset_protocol_scope().allow_directory(&espace.chemin, true) {
                eprintln!("images de l'espace {} inaccessibles : {e}", espace.nom);
            }
        }
        // L'index est reconstruit à part : la recherche reste disponible pendant ce temps.
        let index = self.index.clone();
        let a_indexer = espaces.clone();
        let pret = app.clone();
        std::thread::spawn(move || {
            let mut neuf = Index::default();
            for espace in &a_indexer {
                neuf.indexer_espace(&espace.id, &espace.chemin);
            }
            if let Ok(mut courant) = index.write() {
                *courant = neuf;
            }
            let _ = pret.emit("index-pret", ());
        });
        let mut garde = self.surveillance.lock().unwrap();
        *garde = None;
        match surveillance::demarrer(app.clone(), &espaces, self.index.clone()) {
            Ok(s) => *garde = Some(s),
            Err(e) => eprintln!("surveillance des espaces indisponible : {e}"),
        }
    }
}

#[tauri::command]
pub fn lire_config(etat: State<'_, Etat>) -> Config {
    etat.config.lock().unwrap().clone()
}

/// Met les menus dans la langue voulue, si elle a changé.
fn appliquer_langue(app: &AppHandle, langue: crate::langue::Langue) {
    if langue == crate::langue::actuelle() {
        return;
    }
    crate::langue::definir(langue);
    let menus = crate::menu::construire(app).and_then(|menu| app.set_menu(menu)).and_then(|_| crate::barre_menus::traduire(app));
    if let Err(e) = menus {
        eprintln!("menus non traduits : {e}");
    }
}

/// Langue de l'interface (« fr » ou « en ») : celle du réglage, sinon celle du système, que
/// l'interface annonce. Les menus sont mis dans cette langue.
#[tauri::command]
pub fn langue_interface(app: AppHandle, etat: State<'_, Etat>, systeme: String) -> String {
    let reglage = etat.config.lock().unwrap().langue.clone();
    let langue = crate::langue::voulue(reglage.as_deref(), &systeme);
    appliquer_langue(&app, langue);
    langue.code().to_string()
}

fn non_vide(valeur: Option<String>) -> Option<String> {
    valeur.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

/// Assistant d'ajout d'espace. Avec une adresse de dépôt : clonage si le dossier est absent
/// ou vide, sinon le dossier existant est relié au dépôt. Sans adresse : dépôt local seul.
#[tauri::command(async)]
pub fn ajouter_espace(
    app: AppHandle,
    etat: State<'_, Etat>,
    nom: String,
    chemin: String,
    distant: Option<String>,
    token: Option<String>,
) -> Resultat<Config> {
    let domicile = config::domicile()?;
    let dossier = espaces::developper(&chemin, &domicile);
    let distant = non_vide(distant);
    {
        // Les refus simples sont signalés avant tout clonage.
        espaces::verifier(&etat.config.lock().unwrap(), &nom, &dossier)?;
    }
    if let Some(url) = &distant {
        git::valider_url(url)?;
        if let Some(token) = non_vide(token) {
            git::enregistrer_token(&domicile, url, &token)?;
        }
        let vide = std::fs::read_dir(&dossier).map(|mut d| d.next().is_none()).unwrap_or(true);
        if vide {
            git::cloner(url, &dossier)?;
        }
    }
    let config = etat.modifier(|c| {
        let espace = espaces::ajouter(c, &nom, &chemin, &domicile)?;
        c.espace_actif = Some(espace.id.clone());
        if let Some(url) = &distant {
            git::definir_distant(&dossier, Some(url))?;
            c.espaces.last_mut().expect("espace ajouté").distant = Some(url.clone());
        } else if let Err(e) = git::initialiser(&dossier) {
            // L'espace reste utilisable ; la synchronisation dira pourquoi elle ne se fait pas.
            eprintln!("dépôt de l'espace {} non créé : {e}", espace.nom);
        }
        Ok(())
    })?;
    declarer_espaces(&config, espaces::depot_partage(&dossier));
    etat.appliquer_espaces(&app);
    Ok(config)
}

#[tauri::command]
pub fn creer_espaces_par_defaut(app: AppHandle, etat: State<'_, Etat>) -> Resultat<Config> {
    let domicile = config::domicile()?;
    let config = etat.modifier(|c| {
        for nom in espaces::ESPACES_PAR_DEFAUT {
            let chemin = domicile.join("Carnet").join(nom);
            if c.espaces.iter().any(|e| e.chemin == chemin || e.nom == nom) {
                continue;
            }
            espaces::ajouter(c, nom, &chemin.to_string_lossy(), &domicile)?;
        }
        Ok(())
    })?;
    etat.appliquer_espaces(&app);
    Ok(config)
}

/// Ouvre l'espace d'exemple : il est écrit et ajouté à la liste s'il n'y est pas. Un dossier
/// d'exemple déjà présent, même modifié, est repris tel quel.
#[tauri::command(async)]
pub fn creer_espace_exemple(app: AppHandle, etat: State<'_, Etat>) -> Resultat<Config> {
    let domicile = config::domicile()?;
    let langue = crate::langue::actuelle();
    let dossier = exemple::dossier(&domicile, langue);
    let connu = etat.config.lock().unwrap().espaces.iter().find(|e| e.chemin == dossier).map(|e| e.id.clone());
    if let Some(id) = connu {
        return etat.modifier(|c| {
            c.espace_actif = Some(id);
            Ok(())
        });
    }
    exemple::ecrire(&dossier, chrono::Local::now().date_naive(), cfg!(windows), langue)?;
    let config = etat.modifier(|c| {
        let nom = exemple::nom_libre(c, langue);
        let espace = espaces::ajouter(c, &nom, &dossier.to_string_lossy(), &domicile)?;
        c.espace_actif = Some(espace.id);
        if let Err(e) = git::initialiser(&dossier) {
            eprintln!("dépôt de l'espace d'exemple non créé : {e}");
        }
        Ok(())
    })?;
    etat.appliquer_espaces(&app);
    Ok(config)
}

#[tauri::command]
pub fn retirer_espace(app: AppHandle, etat: State<'_, Etat>, id: String) -> Resultat<Config> {
    let partage = etat.config.lock().unwrap().espace(&id).ok().and_then(|e| espaces::depot_partage(&e.chemin));
    let config = etat.modifier(|c| espaces::retirer(c, &id))?;
    declarer_espaces(&config, partage);
    etat.appliquer_espaces(&app);
    Ok(config)
}

/// Après un changement voulu de la liste des espaces : le dépôt partagé concerné la déclare,
/// pour que les autres Mac la retrouvent.
fn declarer_espaces(config: &Config, partage: Option<std::path::PathBuf>) {
    if let Some(racine) = partage {
        if let Err(e) = espaces::declarer(config, &racine) {
            eprintln!("espaces du dépôt {} non déclarés : {e}", racine.display());
        }
    }
}

/// Dossier proposé pour un nouvel espace : le dépôt partagé des espaces existants s'il y en a un
/// (l'espace y est synchronisé avec les autres), sinon `~/Carnet`. `partage` dit lequel des deux.
#[derive(serde::Serialize)]
pub struct DossierEspaces {
    dossier: String,
    partage: bool,
    /// Adresse du dépôt partagé, s'il en a une.
    distant: Option<String>,
}

#[tauri::command(async)]
pub fn dossier_des_espaces(etat: State<'_, Etat>) -> DossierEspaces {
    match espaces::depot_des_espaces(&etat.config.lock().unwrap()) {
        Some(racine) => DossierEspaces {
            dossier: racine.to_string_lossy().into_owned(),
            partage: true,
            distant: git::distant(&racine).ok().flatten(),
        },
        None => DossierEspaces { dossier: "~/Carnet".into(), partage: false, distant: None },
    }
}

/// Met la liste des espaces en accord avec ce que déclarent les dépôts partagés (au lancement
/// et après une synchronisation). Renvoie la configuration si elle a changé.
#[tauri::command(async)]
pub fn rapprocher_espaces(app: AppHandle, etat: State<'_, Etat>) -> Resultat<Option<Config>> {
    espaces::declarer_les_absentes(&etat.config.lock().unwrap());
    let mut essai = etat.config.lock().unwrap().clone();
    if !espaces::rapprocher(&mut essai) {
        return Ok(None);
    }
    let config = etat.modifier(|c| {
        espaces::rapprocher(c);
        Ok(())
    })?;
    etat.appliquer_espaces(&app);
    Ok(Some(config))
}

/// Renomme un espace et corrige, dans tous les espaces, les liens `[[ancien nom:note]]`.
#[tauri::command]
pub fn renommer_espace(etat: State<'_, Etat>, id: String, nom: String) -> Resultat<Config> {
    let paires = |c: &Config| c.espaces.iter().map(|e| (e.id.clone(), e.nom.clone())).collect::<Vec<_>>();
    let avant = paires(&etat.config.lock().unwrap());
    let config = etat.modifier(|c| espaces::renommer(c, &id, &nom).map(|_| ()))?;
    let apres = paires(&config);
    for espace in &config.espaces {
        let notes = etat.index.read().map(|index| index.chemins(&espace.id)).unwrap_or_default();
        // Pas de synchronisation de cet espace pendant la réécriture de ses notes.
        let verrou = etat.verrou(&git::depot_de(&espace.chemin).racine);
        let _garde = verrou.lock();
        liens::corriger_espace(&espace.chemin, &notes, &id, &avant, &apres);
    }
    declarer_espaces(&config, config.espace(&id).ok().and_then(|e| espaces::depot_partage(&e.chemin)));
    Ok(config)
}

/// Donne une icône à un espace, ou la retire (`None`) pour revenir à l'initiale.
#[tauri::command]
pub fn definir_icone_espace(etat: State<'_, Etat>, id: String, icone: Option<String>) -> Resultat<Config> {
    let config = etat.modifier(|c| espaces::definir_icone(c, &id, icone.as_deref()))?;
    declarer_espaces(&config, config.espace(&id).ok().and_then(|e| espaces::depot_partage(&e.chemin)));
    Ok(config)
}

#[tauri::command]
pub fn definir_espace_actif(etat: State<'_, Etat>, id: String) -> Resultat<()> {
    etat.modifier(|c| {
        c.espace(&id)?;
        c.espace_actif = Some(id);
        Ok(())
    })?;
    Ok(())
}

#[tauri::command]
pub fn lister_arborescence(etat: State<'_, Etat>, espace: String) -> Resultat<Vec<Noeud>> {
    let racine = etat.racine(&espace)?;
    let mut arbre = fichiers::lister(&racine)?;
    ordre::appliquer(&racine, &mut arbre);
    Ok(arbre)
}

#[tauri::command]
pub fn lire_note(etat: State<'_, Etat>, espace: String, chemin: String) -> Resultat<String> {
    fichiers::lire(&etat.racine(&espace)?, &chemin)
}

#[tauri::command]
pub fn ecrire_note(etat: State<'_, Etat>, espace: String, chemin: String, contenu: String) -> Resultat<()> {
    fichiers::ecrire(&etat.racine(&espace)?, &chemin, &contenu)?;
    if chemin.to_lowercase().ends_with(".md") && recherche::est_visible(&chemin) {
        let instant = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if let Ok(mut index) = etat.index.write() {
            index.definir(&espace, &chemin, &contenu, instant);
        }
    }
    Ok(())
}

#[tauri::command]
pub fn creer_note(
    etat: State<'_, Etat>,
    espace: String,
    dossier: String,
    titre: String,
    modele: Option<String>,
) -> Resultat<String> {
    let racine = etat.racine(&espace)?;
    // Modèle demandé, sinon celui du dossier. Sans modèle, la note est vide.
    let texte = match modele {
        Some(nom) => {
            Some(modeles::lire(&racine, &nom).ok_or_else(|| Erreur::message(format!("modèle introuvable : {nom}")))?)
        }
        None => modeles::pour_dossier(&racine, &dossier).and_then(|nom| modeles::lire(&racine, &nom)),
    };
    let chemin = fichiers::creer_note(&racine, &dossier, &titre)?;
    if let Some(texte) = texte {
        let contenu = modeles::remplir(&texte, liens::titre_de(&chemin), chrono::Local::now().naive_local());
        fichiers::ecrire(&racine, &chemin, &contenu)?;
    }
    Ok(chemin)
}

/// Renomme ou déplace, puis remet d'aplomb ce qui désignait l'ancien chemin : liens `[[...]]`
/// vers une note, modèle par défaut d'un dossier.
fn deplacer_en_suivant(
    etat: &Etat,
    espace: &str,
    chemin: &str,
    operation: impl FnOnce(&std::path::Path) -> Resultat<String>,
) -> Resultat<String> {
    let racine = etat.racine(espace)?;
    let est_note = chemin.to_lowercase().ends_with(".md");
    let avant = if est_note {
        etat.index.read().ok().map(|index| {
            let sources: Vec<String> = index.retroliens(espace, chemin).into_iter().map(|r| r.chemin).collect();
            (sources, index.chemins(espace))
        })
    } else {
        None
    };
    // Notes de l'espace avant l'opération, pour corriger les liens vers un dossier déplacé.
    let notes_du_dossier = (!est_note)
        .then(|| etat.index.read().ok().map(|index| index.chemins(espace)))
        .flatten()
        .filter(|notes| notes.iter().any(|n| n.starts_with(&format!("{chemin}/"))));
    let nouveau = operation(&racine)?;
    match avant {
        Some((mut sources, notes)) => {
            sources.dedup();
            liens::corriger(&racine, &sources, &notes, chemin, &nouveau);
        }
        None if !est_note => {
            let _ = modeles::suivre(&racine, chemin, &nouveau);
            if let Some(notes) = notes_du_dossier {
                liens::corriger_dossier(&racine, &notes, chemin, &nouveau);
            }
        }
        None => {}
    }
    let _ = favoris::suivre(&racine, chemin, &nouveau);
    let _ = ordre::suivre(&racine, chemin, &nouveau);
    let _ = partage::suivre(&racine, chemin, &nouveau);
    Ok(nouveau)
}

#[tauri::command]
pub fn creer_dossier(etat: State<'_, Etat>, espace: String, dossier: String, nom: String) -> Resultat<String> {
    fichiers::creer_dossier(&etat.racine(&espace)?, &dossier, &nom)
}

#[tauri::command]
pub fn renommer(etat: State<'_, Etat>, espace: String, chemin: String, nom: String) -> Resultat<String> {
    deplacer_en_suivant(&etat, &espace, &chemin, |racine| fichiers::renommer(racine, &chemin, &nom))
}

#[tauri::command]
pub fn deplacer(etat: State<'_, Etat>, espace: String, chemin: String, destination: String) -> Resultat<String> {
    deplacer_en_suivant(&etat, &espace, &chemin, |racine| fichiers::deplacer(racine, &chemin, &destination))
}

/// Place `chemin` juste avant ou juste après `cible`, en le déplaçant d'abord dans le dossier
/// de `cible` s'il n'y est pas. Renvoie son chemin après l'opération.
#[tauri::command]
pub fn ranger(etat: State<'_, Etat>, espace: String, chemin: String, cible: String, apres: bool) -> Resultat<String> {
    let dossier = |c: &str| c.rsplit_once('/').map_or(String::new(), |(d, _)| d.to_string());
    let destination = dossier(&cible);
    let place = if dossier(&chemin) == destination {
        chemin
    } else {
        deplacer_en_suivant(&etat, &espace, &chemin, |racine| fichiers::deplacer(racine, &chemin, &destination))?
    };
    ordre::placer(&etat.racine(&espace)?, &place, &cible, apres)?;
    Ok(place)
}

#[tauri::command]
pub fn ordre_alphabetique(etat: State<'_, Etat>, espace: String, dossier: String) -> Resultat<()> {
    ordre::oublier(&etat.racine(&espace)?, &dossier)
}

#[tauri::command]
pub fn supprimer(etat: State<'_, Etat>, espace: String, chemin: String) -> Resultat<()> {
    fichiers::supprimer(&etat.racine(&espace)?, &chemin)
}

fn entete(requete: &Request<'_>, nom: &str) -> Resultat<String> {
    let brut = requete
        .headers()
        .get(nom)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| Erreur::message(format!("en-tête manquant : {nom}")))?;
    percent_decode_str(brut)
        .decode_utf8()
        .map(|s| s.into_owned())
        .map_err(|_| Erreur::message(format!("en-tête invalide : {nom}")))
}

/// Reçoit les octets de l'image en corps brut ; l'espace, le dossier de la note
/// et le nom du fichier passent par des en-têtes encodés.
#[tauri::command]
pub fn enregistrer_image(etat: State<'_, Etat>, requete: Request<'_>) -> Resultat<String> {
    let InvokeBody::Raw(octets) = requete.body() else {
        return Err(Erreur::message("image attendue en données brutes"));
    };
    let racine = etat.racine(&entete(&requete, "x-espace")?)?;
    fichiers::enregistrer_image(&racine, &entete(&requete, "x-dossier")?, &entete(&requete, "x-nom")?, octets)
}

/// Reçoit une pièce jointe déposée dans une note, comme `enregistrer_image`.
#[tauri::command]
pub fn enregistrer_piece(etat: State<'_, Etat>, requete: Request<'_>) -> Resultat<String> {
    let InvokeBody::Raw(octets) = requete.body() else {
        return Err(Erreur::message("fichier attendu en données brutes"));
    };
    let racine = etat.racine(&entete(&requete, "x-espace")?)?;
    fichiers::enregistrer_piece(&racine, &entete(&requete, "x-dossier")?, &entete(&requete, "x-nom")?, octets)
}

/// Ouvre une pièce jointe de l'espace dans son application habituelle. Un fichier que macOS
/// exécuterait est seulement montré dans le Finder.
#[tauri::command(async)]
pub fn ouvrir_piece(app: AppHandle, etat: State<'_, Etat>, espace: String, chemin: String) -> Resultat<()> {
    use tauri_plugin_opener::OpenerExt;
    let fichier = fichiers::resoudre(&etat.racine(&espace)?, &chemin)?;
    if !fichier.exists() {
        return Err(Erreur::message(format!("fichier introuvable : {chemin}")));
    }
    let resultat = if fichiers::est_executable(&fichier) {
        app.opener().reveal_item_in_dir(&fichier)
    } else {
        app.opener().open_path(fichier.to_string_lossy(), None::<&str>)
    };
    resultat.map_err(|e| Erreur::message(format!("ouverture impossible : {e}")))
}

/// Pour les essais : dossier où vont les fichiers exportés, sans boîte de dialogue.
const VARIABLE_EXPORTS: &str = "CARNET_EXPORTS_ESSAI";

/// Emplacement d'un fichier exporté, choisi par l'utilisateur dans la boîte de dialogue du
/// système. `None` s'il annule.
fn emplacement_export(app: &AppHandle, propose: &str) -> Resultat<Option<PathBuf>> {
    let nom = fichiers::valider_nom(propose)?;
    if let Some(dossier) = std::env::var_os(VARIABLE_EXPORTS).filter(|v| !v.is_empty()) {
        return Ok(Some(PathBuf::from(dossier).join(nom)));
    }
    let mut dialogue = app.dialog().file().set_file_name(nom);
    if let Some((_, extension)) = nom.rsplit_once('.') {
        dialogue = dialogue.add_filter(extension.to_uppercase(), &[extension]);
    }
    let Some(choix) = dialogue.blocking_save_file() else {
        return Ok(None);
    };
    Ok(Some(choix.into_path().map_err(|e| Erreur::message(format!("emplacement inutilisable : {e}")))?))
}

/// Enregistre un fichier exporté (diagramme, note) à l'emplacement choisi dans la boîte de
/// dialogue du système. L'interface ne fournit que le nom proposé et le contenu, jamais le chemin.
/// Renvoie le chemin retenu, ou `None` si l'utilisateur a annulé.
#[tauri::command(async)]
pub fn exporter_fichier(app: AppHandle, requete: Request<'_>) -> Resultat<Option<String>> {
    let InvokeBody::Raw(octets) = requete.body() else {
        return Err(Erreur::message("contenu attendu en données brutes"));
    };
    let Some(chemin) = emplacement_export(&app, &entete(&requete, "x-nom")?)? else {
        return Ok(None);
    };
    std::fs::write(&chemin, octets)?;
    Ok(Some(chemin.display().to_string()))
}

/// Octets d'une image de l'espace, pour l'inclure dans une note exportée.
#[tauri::command(async)]
pub fn lire_image(etat: State<'_, Etat>, espace: String, chemin: String) -> Resultat<tauri::ipc::Response> {
    const TAILLE_MAX: u64 = 30 * 1024 * 1024;
    let fichier = fichiers::resoudre(&etat.racine(&espace)?, &chemin)?;
    if std::fs::metadata(&fichier)?.len() > TAILLE_MAX {
        return Err(Erreur::message("image trop volumineuse pour être incluse"));
    }
    Ok(tauri::ipc::Response::new(std::fs::read(fichier)?))
}

/// Exporte en PDF ce que l'interface a préparé pour l'impression, à l'emplacement choisi dans
/// la boîte de dialogue du système. Renvoie le chemin retenu, ou `None` si l'utilisateur a annulé.
#[tauri::command(async)]
pub fn exporter_pdf(app: AppHandle, fenetre: tauri::WebviewWindow, nom: String) -> Resultat<Option<String>> {
    let Some(chemin) = emplacement_export(&app, &nom)? else {
        return Ok(None);
    };
    crate::pdf::imprimer(&fenetre, &chemin)?;
    Ok(Some(chemin.display().to_string()))
}

// --- Synchronisation Git ---

/// Bilan d'une synchronisation, avec des chemins donnés par rapport à l'espace.
fn bilan_de(depot: &Depot, mut bilan: Bilan) -> Bilan {
    for secret in &mut bilan.secrets {
        secret.chemin = depot.sortant(&secret.chemin);
    }
    bilan
}

fn maintenant(format: &str) -> String {
    chrono::Local::now().format(format).to_string()
}

#[tauri::command(async)]
pub fn etat_synchro(etat: State<'_, Etat>, espace: String) -> Resultat<EtatSynchro> {
    git::etat(&etat.depot(&espace)?.racine)
}

/// Commit des modifications, récupération du dépôt distant puis envoi.
#[tauri::command(async)]
pub fn synchroniser(etat: State<'_, Etat>, espace: String) -> Resultat<Bilan> {
    let message = format!("notes: mise à jour du {}", maintenant("%Y-%m-%d %H:%M"));
    etat.dans_depot(&espace, |depot| git::synchroniser(&depot.racine, &message).map(|b| bilan_de(depot, b)))
}

#[tauri::command(async)]
pub fn lister_conflits(etat: State<'_, Etat>, espace: String) -> Resultat<Vec<Conflit>> {
    etat.dans_depot(&espace, |depot| {
        let mut conflits = git::conflits(&depot.racine)?;
        for conflit in &mut conflits {
            conflit.chemin = depot.sortant(&conflit.chemin);
        }
        Ok(conflits)
    })
}

#[tauri::command(async)]
pub fn resoudre_conflit(etat: State<'_, Etat>, espace: String, chemin: String, choix: Choix) -> Resultat<()> {
    let horodatage = maintenant("%Y-%m-%d %Hh%M");
    etat.dans_depot(&espace, |depot| git::resoudre(&depot.racine, &depot.entrant(&chemin), choix, &horodatage))
}

#[tauri::command(async)]
pub fn continuer_synchro(etat: State<'_, Etat>, espace: String) -> Resultat<Bilan> {
    etat.dans_depot(&espace, |depot| git::continuer(&depot.racine).map(|b| bilan_de(depot, b)))
}

#[tauri::command(async)]
pub fn abandonner_synchro(etat: State<'_, Etat>, espace: String) -> Resultat<EtatSynchro> {
    etat.dans_depot(&espace, |depot| {
        git::abandonner(&depot.racine)?;
        git::etat(&depot.racine)
    })
}

/// Accepte un secret signalé : seule son empreinte est consignée dans l'espace.
#[tauri::command(async)]
pub fn ignorer_secret(etat: State<'_, Etat>, espace: String, empreinte: String) -> Resultat<()> {
    if empreinte.is_empty() || !empreinte.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(Erreur::message("empreinte invalide"));
    }
    etat.dans_depot(&espace, |depot| secrets::ignorer(&depot.racine, &empreinte))
}

/// Secrets présents dans un texte en cours de frappe, pour les signaler avant la synchronisation.
#[tauri::command(async)]
pub fn analyser_secrets(
    etat: State<'_, Etat>,
    espace: String,
    chemin: String,
    texte: String,
) -> Resultat<Vec<secrets::Trouvaille>> {
    let depot = etat.depot(&espace)?;
    Ok(secrets::analyser(&chemin, &texte, &secrets::charger_ignores(&depot.racine)))
}

// --- Favoris ---

#[tauri::command]
pub fn lister_favoris(etat: State<'_, Etat>, espace: String) -> Resultat<Vec<String>> {
    Ok(favoris::lister(&etat.racine(&espace)?))
}

#[tauri::command]
pub fn basculer_favori(etat: State<'_, Etat>, espace: String, chemin: String) -> Resultat<Vec<String>> {
    favoris::basculer(&etat.racine(&espace)?, &chemin)
}

// --- Réglages ---

/// Réglages généraux, tels que le dialogue des réglages les envoie.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reglages {
    inactivite_minutes: u32,
    raccourci_reunion: String,
    espace_reunions: Option<String>,
    lancement_session: bool,
    rappel_actions: bool,
    verifier_versions: bool,
    /// « fr », « en », ou rien pour suivre la langue du système.
    langue: Option<String>,
}

/// Enregistre les réglages généraux. Le raccourci global est rebranché tout de suite ; s'il est
/// refusé par le système, l'ancien est remis et rien n'est enregistré.
#[tauri::command(async)]
pub fn definir_reglages(app: AppHandle, etat: State<'_, Etat>, reglages: Reglages) -> Resultat<Config> {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    let Reglages {
        inactivite_minutes,
        raccourci_reunion,
        espace_reunions,
        lancement_session,
        rappel_actions,
        verifier_versions,
        langue,
    } = reglages;
    let langue = non_vide(langue);
    if langue.as_deref().is_some_and(|l| !crate::langue::reglage_valide(l)) {
        return Err(Erreur::message("langue inconnue"));
    }
    if !(1..=240).contains(&inactivite_minutes) {
        return Err(Erreur::message("le délai d'inactivité va de 1 à 240 minutes"));
    }
    let espace_reunions = non_vide(espace_reunions);
    if let Some(id) = &espace_reunions {
        etat.config.lock().unwrap().espace(id)?;
    }
    let nouveau = raccourci_reunion.trim().to_string();
    let ancien = etat.config.lock().unwrap().raccourci_reunion.clone();
    if nouveau != ancien {
        let raccourcis = app.global_shortcut();
        let _ = raccourcis.unregister_all();
        if !nouveau.is_empty() {
            if let Err(e) = raccourcis.register(nouveau.as_str()) {
                if !ancien.trim().is_empty() {
                    let _ = raccourcis.register(ancien.as_str());
                }
                return Err(Erreur::message(format!("raccourci refusé ({nouveau}) : {e}")));
            }
        }
    }
    crate::lancement::appliquer(lancement_session)?;
    // La langue change au prochain lancement : l'interface ouverte reste cohérente d'ici là.
    etat.modifier(|c| {
        if let Some(id) = &espace_reunions {
            c.espace(id)?;
        }
        c.inactivite_minutes = inactivite_minutes;
        c.raccourci_reunion = nouveau.clone();
        c.espace_reunions = espace_reunions.clone();
        c.lancement_session = lancement_session;
        c.rappel_actions = rappel_actions;
        c.verifier_versions = verifier_versions;
        c.langue = langue.clone();
        Ok(())
    })
}

// --- Nouvelles versions ---

/// Version plus récente publiée sur GitHub, s'il y en a une.
#[tauri::command(async)]
pub fn chercher_mise_a_jour() -> Resultat<Option<crate::maj::Disponible>> {
    crate::maj::chercher()
}

/// Télécharge, vérifie et met en place la version. Elle prend effet au prochain lancement.
#[tauri::command(async)]
pub fn installer_mise_a_jour() -> Resultat<()> {
    // La version à installer est redemandée à GitHub : l'interface ne choisit ni l'adresse ni l'empreinte.
    let disponible = crate::maj::chercher()?.ok_or_else(|| Erreur::message("aucune version plus récente n'est publiée"))?;
    crate::maj::installer(&disponible).map(|_| ())
}

/// À appeler juste avant de quitter : Carnet se rouvre une fois arrêté.
#[tauri::command]
pub fn rouvrir_apres_arret() -> Resultat<()> {
    crate::maj::rouvrir_apres_arret()
}

/// Cache la fenêtre principale sans quitter : Carnet reste dans la barre de menus.
#[tauri::command]
pub fn masquer_fenetre(fenetre: tauri::WebviewWindow) {
    let _ = fenetre.hide();
}

// --- Historique d'une note ---

#[tauri::command(async)]
pub fn historique_note(etat: State<'_, Etat>, espace: String, chemin: String) -> Resultat<Vec<Version>> {
    etat.dans_depot(&espace, |depot| git::historique(&depot.racine, &depot.entrant(&chemin)))
}

/// Enregistre l'état actuel de l'espace dans son historique local, sans rien envoyer.
/// Sert avant de restaurer une ancienne version : le texte remplacé reste récupérable.
#[tauri::command(async)]
pub fn enregistrer_version(etat: State<'_, Etat>, espace: String) -> Resultat<()> {
    let message = format!("notes: mise à jour du {}", maintenant("%Y-%m-%d %H:%M"));
    etat.dans_depot(&espace, |depot| {
        let racine = &depot.racine;
        git::initialiser(racine)?;
        let actuel = git::etat(racine)?;
        // Conflit en cours ou espace verrouillé : l'historique n'est pas touché.
        if actuel.conflit || actuel.chiffrement == chiffrement::Etat::Verrouille {
            return Ok(());
        }
        git::committer(racine, &message).map(|_| ())
    })
}

#[tauri::command(async)]
pub fn version_note(etat: State<'_, Etat>, espace: String, commit: String, chemin: String) -> Resultat<String> {
    etat.dans_depot(&espace, |depot| git::contenu_version(&depot.racine, &commit, &depot.entrant(&chemin)))
}

// --- Chiffrement ---

#[derive(serde::Serialize)]
pub struct InfoChiffrement {
    etat: chiffrement::Etat,
    /// Clé publique de l'espace, s'il est chiffré.
    destinataire: Option<String>,
    /// Des notes de cet espace sont déjà sur le dépôt distant.
    deja_envoye: bool,
}

fn info_chiffrement(racine: &Path) -> InfoChiffrement {
    InfoChiffrement {
        etat: chiffrement::etat(racine),
        destinataire: chiffrement::destinataire(racine),
        deja_envoye: git::deja_envoye(racine),
    }
}

#[tauri::command(async)]
pub fn etat_chiffrement(etat: State<'_, Etat>, espace: String) -> Resultat<InfoChiffrement> {
    Ok(info_chiffrement(&etat.depot(&espace)?.racine))
}

/// Active le chiffrement de l'espace. La clé est créée et rangée dans le Trousseau.
#[tauri::command(async)]
pub fn activer_chiffrement(etat: State<'_, Etat>, espace: String) -> Resultat<InfoChiffrement> {
    etat.dans_depot(&espace, |depot| {
        git::activer_chiffrement(&depot.racine)?;
        Ok(info_chiffrement(&depot.racine))
    })
}

fn cle_de(racine: &Path) -> Resultat<(String, String)> {
    let destinataire =
        chiffrement::destinataire(racine).ok_or_else(|| Erreur::message("cet espace n'est pas chiffré"))?;
    let secret = chiffrement::trousseau::lire(&destinataire)?
        .ok_or_else(|| Erreur::message(format!("la clé de cet espace n'est pas dans le {} de {}", crate::systeme::coffre::NOM, crate::systeme::CET_ORDINATEUR)))?;
    Ok((destinataire, secret))
}

/// Clé secrète de l'espace, pour l'afficher ou la copier à la demande de l'utilisateur.
#[tauri::command(async)]
pub fn cle_chiffrement(etat: State<'_, Etat>, espace: String) -> Resultat<String> {
    Ok(cle_de(&etat.depot(&espace)?.racine)?.1)
}

/// Enregistre la clé de l'espace dans un fichier choisi par l'utilisateur, lisible par lui seul.
#[tauri::command(async)]
pub fn exporter_cle(etat: State<'_, Etat>, espace: String, chemin: String) -> Resultat<()> {
    use std::io::Write;
    let nom = etat.config.lock().unwrap().espace(&espace)?.nom.clone();
    let (destinataire, secret) = cle_de(&etat.depot(&espace)?.racine)?;
    let mut fichier = crate::systeme::reserver(std::fs::OpenOptions::new().write(true).create(true).truncate(true)).open(&chemin)?;
    fichier.write_all(chiffrement::fichier_export(&nom, &destinataire, &secret).as_bytes())?;
    Ok(())
}

/// Donne à ce Mac la clé d'un espace chiffré ailleurs. `cle` : texte collé ; `fichier` : export à lire.
#[tauri::command(async)]
pub fn deverrouiller_espace(
    etat: State<'_, Etat>,
    espace: String,
    cle: Option<String>,
    fichier: Option<String>,
) -> Resultat<InfoChiffrement> {
    let texte = match (non_vide(cle), non_vide(fichier)) {
        (Some(texte), _) => texte,
        (None, Some(chemin)) => {
            let meta = std::fs::metadata(&chemin)?;
            if meta.len() > 64 * 1024 {
                return Err(Erreur::message("ce fichier est trop gros pour être une clé"));
            }
            std::fs::read_to_string(&chemin).map_err(|_| Erreur::message("ce fichier ne contient pas de clé"))?
        }
        (None, None) => return Err(Erreur::message("aucune clé fournie")),
    };
    let secret = chiffrement::extraire_cle(&texte)
        .ok_or_else(|| Erreur::message("aucune clé trouvée : elle commence par AGE-SECRET-KEY-"))?;
    etat.dans_depot(&espace, |depot| {
        git::deverrouiller(&depot.racine, &secret)?;
        Ok(info_chiffrement(&depot.racine))
    })
}

/// Définit, change ou retire (adresse vide) le dépôt distant d'un espace.
/// Le token, s'il est fourni, va dans le Trousseau ; il n'est écrit nulle part ailleurs.
#[tauri::command(async)]
pub fn definir_distant(
    etat: State<'_, Etat>,
    espace: String,
    url: Option<String>,
    token: Option<String>,
) -> Resultat<Config> {
    let url = non_vide(url);
    etat.dans_depot(&espace, |depot| {
        let racine = &depot.racine;
        git::definir_distant(racine, url.as_deref())?;
        if let (Some(url), Some(token)) = (&url, non_vide(token)) {
            git::enregistrer_token(racine, url, &token)?;
        }
        Ok(())
    })?;
    etat.modifier(|c| {
        if let Some(e) = c.espaces.iter_mut().find(|e| e.id == espace) {
            e.distant = url.clone();
        }
        Ok(())
    })
}

// --- Partage d'une note par un lien ---

#[derive(serde::Serialize)]
pub struct EtatPartage {
    /// Un token GitHub est dans le Trousseau.
    token: bool,
    /// Lien de la note demandée, si elle est partagée.
    partage: Option<Partage>,
    /// Toutes les notes partagées de l'espace.
    partages: Vec<Inscrit>,
}

#[tauri::command(async)]
pub fn etat_partage(etat: State<'_, Etat>, espace: String, chemin: Option<String>) -> Resultat<EtatPartage> {
    let racine = etat.racine(&espace)?;
    let partages = partage::lister(&racine)?;
    Ok(EtatPartage {
        token: partage::token::lire()?.is_some(),
        partage: chemin.and_then(|c| partages.iter().find(|i| i.chemin == c).map(|i| i.partage.clone())),
        partages,
    })
}

/// Chemins des notes partagées de l'espace, sans toucher au Trousseau : sert au bouton de la note ouverte.
#[tauri::command(async)]
pub fn notes_partagees(etat: State<'_, Etat>, espace: String) -> Resultat<Vec<String>> {
    let racine = etat.racine(&espace)?;
    Ok(partage::lister(&racine)?.into_iter().map(|i| i.chemin).collect())
}

/// Vérifie le token auprès de GitHub puis le range dans le Trousseau. Renvoie le nom du compte.
#[tauri::command(async)]
pub fn definir_token_partage(token: String) -> Resultat<String> {
    let compte = partage::Client::avec(&token)?.verifier()?;
    partage::token::ecrire(&token)?;
    Ok(compte)
}

#[tauri::command(async)]
pub fn retirer_token_partage() -> Resultat<()> {
    partage::token::supprimer()
}

/// Publie la note dans un gist secret, ou met à jour son lien.
#[tauri::command(async)]
pub fn partager_note(
    etat: State<'_, Etat>,
    espace: String,
    chemin: String,
    titre: String,
    contenu: String,
    images: Vec<String>,
) -> Resultat<Publication> {
    let racine = etat.racine(&espace)?;
    let ignores = secrets::charger_ignores(&etat.depot(&espace)?.racine);
    let images = partage::lire_images(&racine, &images)?;
    let client = partage::Client::reel()?;
    partage::publier(&client, &racine, &chemin, &titre, &contenu, &images, &ignores, &maintenant("%Y-%m-%d %H:%M"))
}

/// Vrai si cette image de l'espace peut accompagner une note partagée.
#[tauri::command(async)]
pub fn image_partageable(etat: State<'_, Etat>, espace: String, chemin: String) -> Resultat<bool> {
    Ok(partage::image_partageable(&etat.racine(&espace)?, &chemin))
}

/// Met à jour le lien d'une note déjà partagée si son texte a changé. Ne crée jamais de lien.
#[tauri::command(async)]
pub fn actualiser_partage(
    etat: State<'_, Etat>,
    espace: String,
    chemin: String,
    titre: String,
    contenu: String,
    images: Vec<String>,
) -> Resultat<partage::Actualisation> {
    let racine = etat.racine(&espace)?;
    let ignores = secrets::charger_ignores(&etat.depot(&espace)?.racine);
    let images = partage::lire_images(&racine, &images)?;
    let client = || partage::token::lire()?.map(|t| partage::Client::avec(&t)).transpose();
    partage::actualiser(client, &racine, &chemin, &titre, &contenu, &images, &ignores, &maintenant("%Y-%m-%d %H:%M"))
}

/// Supprime le lien de partage d'une note : le gist disparaît de GitHub.
#[tauri::command(async)]
pub fn arreter_partage(etat: State<'_, Etat>, espace: String, chemin: String) -> Resultat<()> {
    let racine = etat.racine(&espace)?;
    partage::arreter(&partage::Client::reel()?, &racine, &chemin)
}

#[tauri::command]
pub fn quitter(app: AppHandle) {
    app.exit(0);
}

// --- Notes de réunion et actions ---

/// Appelé par le raccourci global : montre la fenêtre et demande une note de réunion à l'interface.
pub fn note_reunion_demandee(app: &AppHandle) {
    if let Some(fenetre) = app.get_webview_window("main") {
        let _ = fenetre.unminimize();
        let _ = fenetre.show();
        let _ = fenetre.set_focus();
    }
    let _ = app.emit(crate::menu::EVENEMENT, "note-reunion");
}

/// Réunion en cours et réunions de l'heure qui vient, lues dans le Calendrier de macOS.
#[tauri::command(async)]
pub fn evenements_proches() -> Resultat<calendrier::Reponse> {
    calendrier::evenements_proches()
}

/// Crée la note de réunion (vierge si `evenement` est absent) et renvoie son chemin dans l'espace.
#[tauri::command(async)]
pub fn creer_note_reunion(etat: State<'_, Etat>, espace: String, evenement: Option<Evenement>) -> Resultat<String> {
    reunions::creer(&etat.racine(&espace)?, evenement.as_ref(), chrono::Local::now().naive_local())
}

#[derive(serde::Serialize)]
pub struct ActionsEspace {
    pub espace: String,
    pub actions: Vec<Action>,
}

/// Cases non cochées de toutes les notes de tous les espaces.
#[tauri::command(async)]
pub fn lister_actions(etat: State<'_, Etat>) -> Vec<ActionsEspace> {
    let espaces = etat.config.lock().unwrap().espaces.clone();
    espaces
        .into_iter()
        .map(|e| ActionsEspace {
            // Un espace illisible (disque absent) ne masque pas les autres.
            actions: crate::actions::lister(&e.chemin).unwrap_or_default(),
            espace: e.id,
        })
        .collect()
}

// --- Recherche, journal et capture ---

const RESULTATS_MAX: usize = 50;

/// Recherche plein texte dans tous les espaces, ou dans un seul.
#[tauri::command(async)]
pub fn rechercher(etat: State<'_, Etat>, requete: String, espace: Option<String>) -> Vec<Trouve> {
    etat.index.read().map(|i| i.chercher(&requete, espace.as_deref(), RESULTATS_MAX)).unwrap_or_default()
}

/// Toutes les notes de tous les espaces, pour la palette de commandes.
#[tauri::command(async)]
pub fn lister_notes(etat: State<'_, Etat>) -> Vec<NoteListee> {
    etat.index.read().map(|i| i.notes()).unwrap_or_default()
}

/// Chemin de la note du jour dans le journal de l'espace, créée au besoin.
#[tauri::command(async)]
pub fn ouvrir_journal(etat: State<'_, Etat>, espace: String) -> Resultat<String> {
    journal::ouvrir(&etat.racine(&espace)?, chrono::Local::now().naive_local())
}

/// Ajoute une saisie rapide à `Inbox.md` de l'espace.
#[tauri::command(async)]
pub fn capturer(etat: State<'_, Etat>, espace: String, texte: String) -> Resultat<()> {
    journal::capturer(&etat.racine(&espace)?, &texte, chrono::Local::now().naive_local())
}

#[tauri::command]
pub fn ouvrir_capture(app: AppHandle) {
    crate::barre_menus::montrer_capture(&app, None);
}

#[tauri::command]
pub fn fermer_capture(app: AppHandle) {
    crate::barre_menus::masquer_capture(&app);
}

// --- Liens internes, tags et modèles ---

/// Rétrolien avec l'espace de la note qui cite.
#[derive(serde::Serialize)]
pub struct RetrolienSitue {
    pub espace: String,
    #[serde(flatten)]
    pub retrolien: Retrolien,
}

/// Lignes des autres notes qui citent cette note par un lien `[[...]]` : celles de l'espace,
/// puis celles des autres espaces qui écrivent `[[espace:note]]`.
#[tauri::command(async)]
pub fn retroliens(etat: State<'_, Etat>, espace: String, chemin: String) -> Vec<RetrolienSitue> {
    let espaces: Vec<(String, String)> =
        etat.config.lock().unwrap().espaces.iter().map(|e| (e.id.clone(), e.nom.clone())).collect();
    let Ok(index) = etat.index.read() else { return Vec::new() };
    let internes = index
        .retroliens(&espace, &chemin)
        .into_iter()
        .filter(|r| r.chemin != chemin)
        .map(|retrolien| RetrolienSitue { espace: espace.clone(), retrolien });
    let externes = index
        .retroliens_externes(&espace, &espaces, &chemin)
        .into_iter()
        .map(|(espace, retrolien)| RetrolienSitue { espace, retrolien });
    internes.chain(externes).collect()
}

/// Lignes des autres notes de l'espace qui citent le titre de cette note sans lien.
#[tauri::command(async)]
pub fn mentions(etat: State<'_, Etat>, espace: String, chemin: String) -> Vec<recherche::Mention> {
    etat.index.read().map(|index| index.mentions(&espace, &chemin)).unwrap_or_default()
}

/// Transforme une citation en lien : dans la note `source`, le titre cité devient `[[cible]]`.
#[tauri::command]
pub fn lier_mention(
    etat: State<'_, Etat>,
    espace: String,
    source: String,
    ligne: usize,
    debut: usize,
    fin: usize,
    cible: String,
) -> Resultat<()> {
    let racine = etat.racine(&espace)?;
    let texte = fichiers::lire(&racine, &source)?;
    let nouveau = etat
        .index
        .read()
        .ok()
        .and_then(|index| index.lier_mention(&espace, &source, &texte, recherche::Passage::nouveau(ligne, debut, fin), &cible))
        .ok_or_else(|| Erreur::message("cette ligne a changé depuis, le lien n'a pas été créé"))?;
    ecrire_note(etat, espace, source, nouveau)
}

#[tauri::command(async)]
pub fn lister_tags(etat: State<'_, Etat>, espace: Option<String>) -> Vec<TagCompte> {
    etat.index.read().map(|i| i.tags(espace.as_deref())).unwrap_or_default()
}

#[tauri::command(async)]
pub fn notes_du_tag(etat: State<'_, Etat>, tag: String, espace: Option<String>) -> Vec<NoteListee> {
    etat.index.read().map(|i| i.notes_du_tag(&tag, espace.as_deref())).unwrap_or_default()
}

#[derive(serde::Serialize)]
pub struct ModelesEspace {
    modeles: Vec<Modele>,
    /// Modèle par défaut de chaque dossier qui en a un (`""` : tout l'espace).
    par_dossier: std::collections::BTreeMap<String, String>,
}

#[tauri::command(async)]
pub fn lister_modeles(etat: State<'_, Etat>, espace: String) -> Resultat<ModelesEspace> {
    let racine = etat.racine(&espace)?;
    Ok(ModelesEspace { modeles: modeles::lister(&racine), par_dossier: modeles::associations(&racine) })
}

#[tauri::command(async)]
pub fn associer_modele(etat: State<'_, Etat>, espace: String, dossier: String, modele: Option<String>) -> Resultat<()> {
    modeles::associer(&etat.racine(&espace)?, &dossier, modele.as_deref())
}

/// Crée au besoin le fichier du modèle dans l'espace et renvoie son chemin, pour l'ouvrir.
#[tauri::command(async)]
pub fn renommer_modele(etat: State<'_, Etat>, espace: String, nom: String, nouveau: String) -> Resultat<modeles::Emplacement> {
    modeles::renommer(&etat.racine(&espace)?, &nom, &nouveau)
}

#[tauri::command(async)]
pub fn preparer_modele(etat: State<'_, Etat>, espace: String, nom: String) -> Resultat<modeles::Emplacement> {
    modeles::preparer(&etat.racine(&espace)?, &nom)
}
