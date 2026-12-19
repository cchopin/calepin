//! Assistant d'identification de Git sous Linux : `carnet identifiants get|store|erase`.
//! Git le lance pour lire, ranger ou oublier le token d'un serveur https, et Carnet le garde dans
//! le trousseau du bureau. Les identifiants passent par l'entrée et la sortie standard, jamais
//! par les arguments, que les autres programmes peuvent voir.

use std::io::{self, Read, Write};

use crate::erreur::{Erreur, Resultat};

const SERVICE: &str = "app.carnet.git";
/// Git n'envoie que quelques lignes : au-delà, ce n'est pas lui.
const TAILLE_MAX: u64 = 64 * 1024;

/// Coffre où ranger les identifiants : celui du système, ou une table pour les essais.
trait Coffre {
    fn lire(&self, compte: &str) -> Resultat<Option<String>>;
    fn ecrire(&mut self, compte: &str, secret: &str) -> Resultat<()>;
    fn supprimer(&mut self, compte: &str);
}

struct Trousseau;

impl Coffre for Trousseau {
    fn lire(&self, compte: &str) -> Resultat<Option<String>> {
        crate::systeme::coffre::lire(SERVICE, compte)
    }
    fn ecrire(&mut self, compte: &str, secret: &str) -> Resultat<()> {
        crate::systeme::coffre::ecrire(SERVICE, compte, secret)
    }
    fn supprimer(&mut self, compte: &str) {
        crate::systeme::coffre::supprimer(SERVICE, compte);
    }
}

/// Ce que Git décrit : un serveur, et parfois un nom et un mot de passe.
#[derive(Default)]
struct Demande {
    protocole: String,
    hote: String,
    nom: Option<String>,
    secret: Option<String>,
}

fn lire_demande(entree: &str) -> Demande {
    let mut demande = Demande::default();
    for ligne in entree.lines() {
        let Some((cle, valeur)) = ligne.split_once('=') else { continue };
        match cle {
            "protocol" => demande.protocole = valeur.to_string(),
            "host" => demande.hote = valeur.to_string(),
            "username" => demande.nom = Some(valeur.to_string()),
            "password" => demande.secret = Some(valeur.to_string()),
            _ => {}
        }
    }
    demande
}

/// Carnet ne garde que des identifiants https, pour un serveur au nom ordinaire.
fn compte(demande: &Demande) -> Option<&str> {
    let hote = demande.hote.as_str();
    let ordinaire = !hote.is_empty()
        && hote.len() <= 255
        && hote.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'));
    (demande.protocole == "https" && ordinaire).then_some(hote)
}

/// Identifiants rangés : le nom, puis le mot de passe sur la ligne suivante.
fn ranges(coffre: &dyn Coffre, compte: &str) -> Resultat<Option<(String, String)>> {
    Ok(coffre.lire(compte)?.and_then(|contenu| contenu.split_once('\n').map(|(nom, secret)| (nom.to_string(), secret.to_string()))))
}

/// Répond à Git : ce qu'il faut lui écrire, vide s'il n'y a rien à dire.
fn repondre(action: &str, entree: &str, coffre: &mut dyn Coffre) -> Resultat<String> {
    let demande = lire_demande(entree);
    let Some(compte) = compte(&demande) else { return Ok(String::new()) };
    match action {
        "get" => Ok(match ranges(coffre, compte)? {
            // Git demande parfois un nom précis : un autre compte ne lui est pas proposé.
            Some((nom, secret)) if demande.nom.as_ref().is_none_or(|voulu| *voulu == nom) => {
                format!("username={nom}\npassword={secret}\n")
            }
            _ => String::new(),
        }),
        "store" => {
            let (Some(nom), Some(secret)) = (&demande.nom, &demande.secret) else { return Ok(String::new()) };
            if nom.is_empty() || secret.is_empty() || nom.chars().chain(secret.chars()).any(char::is_control) {
                return Err(Erreur::message("identifiants refusés : ils contiennent un caractère inattendu"));
            }
            coffre.ecrire(compte, &format!("{nom}\n{secret}"))?;
            Ok(String::new())
        }
        "erase" => {
            // Git oublie un mot de passe refusé par le serveur, pas celui qui l'a remplacé depuis.
            let range = ranges(coffre, compte)?;
            if demande.secret.is_none() || range.map(|(_, secret)| secret) == demande.secret {
                coffre.supprimer(compte);
            }
            Ok(String::new())
        }
        _ => Ok(String::new()),
    }
}

/// Si le programme est lancé par Git comme assistant (`carnet identifiants ...`), fait ce travail
/// et renvoie le code de sortie. Sinon `None`.
pub fn lancer_si_demande() -> Option<i32> {
    let arguments: Vec<String> = std::env::args().collect();
    if arguments.get(1).map(String::as_str) != Some("identifiants") {
        return None;
    }
    let action = arguments.get(2).map(String::as_str).unwrap_or("");
    let mut entree = String::new();
    let reponse = io::stdin()
        .lock()
        .take(TAILLE_MAX)
        .read_to_string(&mut entree)
        .map_err(Erreur::from)
        .and_then(|_| repondre(action, &entree, &mut Trousseau))
        .and_then(|reponse| Ok(io::stdout().lock().write_all(reponse.as_bytes())?));
    Some(match reponse {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("carnet : {e}");
            1
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct Table(BTreeMap<String, String>);

    impl Coffre for Table {
        fn lire(&self, compte: &str) -> Resultat<Option<String>> {
            Ok(self.0.get(compte).cloned())
        }
        fn ecrire(&mut self, compte: &str, secret: &str) -> Resultat<()> {
            self.0.insert(compte.to_string(), secret.to_string());
            Ok(())
        }
        fn supprimer(&mut self, compte: &str) {
            self.0.remove(compte);
        }
    }

    const SERVEUR: &str = "protocol=https\nhost=github.com\n";

    #[test]
    fn range_puis_rend_les_identifiants_d_un_serveur() {
        let mut coffre = Table::default();
        assert_eq!(repondre("get", SERVEUR, &mut coffre).unwrap(), "");
        repondre("store", &format!("{SERVEUR}username=x-access-token\npassword=jeton\n"), &mut coffre).unwrap();
        assert_eq!(repondre("get", SERVEUR, &mut coffre).unwrap(), "username=x-access-token\npassword=jeton\n");
        // Un autre serveur, ou un autre nom sur le même serveur, n'obtient rien.
        assert_eq!(repondre("get", "protocol=https\nhost=exemple.org\n", &mut coffre).unwrap(), "");
        assert_eq!(repondre("get", &format!("{SERVEUR}username=autre\n"), &mut coffre).unwrap(), "");
        assert_eq!(repondre("get", &format!("{SERVEUR}username=x-access-token\n"), &mut coffre).unwrap().lines().count(), 2);
    }

    #[test]
    fn n_oublie_que_le_mot_de_passe_refuse() {
        let mut coffre = Table::default();
        repondre("store", &format!("{SERVEUR}username=u\npassword=neuf\n"), &mut coffre).unwrap();
        repondre("erase", &format!("{SERVEUR}username=u\npassword=ancien\n"), &mut coffre).unwrap();
        assert_eq!(coffre.0.len(), 1);
        repondre("erase", &format!("{SERVEUR}username=u\npassword=neuf\n"), &mut coffre).unwrap();
        assert!(coffre.0.is_empty());
    }

    #[test]
    fn ne_garde_que_du_https_pour_un_serveur_ordinaire() {
        let mut coffre = Table::default();
        for serveur in ["protocol=http\nhost=github.com\n", "protocol=https\nhost=\n", "protocol=https\nhost=a b\n", "host=github.com\n"] {
            repondre("store", &format!("{serveur}username=u\npassword=p\n"), &mut coffre).unwrap();
        }
        assert!(coffre.0.is_empty());
        // Un retour chariot glissé dans le mot de passe est refusé, une action inconnue ignorée.
        assert!(repondre("store", &format!("{SERVEUR}username=u\npassword=p\rq\n"), &mut coffre).is_err());
        assert_eq!(repondre("autre", SERVEUR, &mut coffre).unwrap(), "");
        assert!(coffre.0.is_empty());
    }
}
