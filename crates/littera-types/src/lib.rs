#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Texte,
    Entier,
    Reel,
    Booleen,
    Octets,
    Caractere,
    Liste(Box<Type>),
    Ensemble(Box<Type>),
    Dictionnaire(Box<Type>, Box<Type>),
    Option(Box<Type>),
    Resultat(Box<Type>, Box<Type>),
    Fonction { parameters: Vec<Type>, result: Box<Type> },
    Structure(String),
    Inconnu,
    Vide,
}

impl Type {
    pub fn nom(&self) -> String {
        match self {
            Self::Texte => "texte".into(),
            Self::Entier => "entier".into(),
            Self::Reel => "réel".into(),
            Self::Booleen => "booléen".into(),
            Self::Octets => "octets".into(),
            Self::Caractere => "caractère".into(),
            Self::Liste(t) => format!("liste<{}>", t.nom()),
            Self::Ensemble(t) => format!("ensemble<{}>", t.nom()),
            Self::Dictionnaire(k,v) => format!("dictionnaire<{}, {}>", k.nom(), v.nom()),
            Self::Option(t) => format!("option<{}>", t.nom()),
            Self::Resultat(ok,err) => format!("résultat<{}, {}>", ok.nom(), err.nom()),
            Self::Fonction { .. } => "fonction".into(),
            Self::Structure(n) => n.clone(),
            Self::Inconnu => "type inconnu".into(),
            Self::Vide => "vide".into(),
        }
    }
}
