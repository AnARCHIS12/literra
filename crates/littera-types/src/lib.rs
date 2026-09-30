//! Système de types public de Littéra.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Texte,
    Entier,
    Reel,
    Booleen,
    Octets,
    Caractere,
    Liste(Box<Type>),
    Dictionnaire(Box<Type>, Box<Type>),
    Option(Box<Type>),
    Resultat(Box<Type>, Box<Type>),
    Inconnu,
}
