//! Description d'une application, telle que le texte la raconte.

use serde::Serialize;

/// Qui a le droit de faire une action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Public {
    TousLesVisiteurs,
    Membres,
    Responsable,
}

/// Nature d'un champ, déduite de son nom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Genre {
    Texte,
    TexteLong,
    Nombre,
    Date,
    Image,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Teinte {
    Rouge,
    Verte,
    Bleue,
    Violette,
    Orange,
    Jaune,
    Rose,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Champ {
    pub nom: String,
    pub genre: Genre,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entite {
    pub singulier: String,
    pub pluriel: String,
    pub champs: Vec<Champ>,
    pub consulter: Public,
    pub chercher: bool,
    pub ajouter: Public,
    pub modifier: Public,
    pub supprimer: Public,
    pub emprunter: Option<Public>,
}

impl Entite {
    /// Sans phrase sur les droits, rien n'est public et seule la personne responsable écrit.
    pub(crate) fn nouvelle(singulier: String, pluriel: String) -> Self {
        Self {
            singulier,
            pluriel,
            champs: Vec::new(),
            consulter: Public::Membres,
            chercher: true,
            ajouter: Public::Responsable,
            modifier: Public::Responsable,
            supprimer: Public::Responsable,
            emprunter: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Ambiance {
    pub teinte: Teinte,
    pub sombre: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Application {
    pub nom: String,
    pub entites: Vec<Entite>,
    pub ambiance: Ambiance,
}
