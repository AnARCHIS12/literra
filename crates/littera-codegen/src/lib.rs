//! Génération de code Littéra.
//!
//! Les backends consommeront l'IR Littéra, jamais le texte source directement.

pub trait Backend {
    type Error;

    fn name(&self) -> &'static str;
}
