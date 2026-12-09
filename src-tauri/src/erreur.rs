use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum Erreur {
    #[error("{0}")]
    Message(String),
    #[error("accès au fichier impossible : {0}")]
    Io(#[from] std::io::Error),
    #[error("configuration illisible : {0}")]
    Json(#[from] serde_json::Error),
}

impl Erreur {
    pub fn message(texte: impl Into<String>) -> Self {
        Erreur::Message(texte.into())
    }
}

impl Serialize for Erreur {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

pub type Resultat<T> = Result<T, Erreur>;
