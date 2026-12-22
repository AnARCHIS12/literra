//! Lecture d'un texte Littéra : des phrases vers la description d'une application.

mod modele;
mod phrases;
mod tournures;

pub use modele::{Ambiance, Application, Champ, Entite, Genre, Public, Teinte};
pub use tournures::{lire, Erreur};
