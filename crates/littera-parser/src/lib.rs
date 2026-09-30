//! Parser Littéra.
//!
//! Le parser complet sera construit sur le lexer et produira l'AST normatif.

use littera_ast::Program;

#[derive(Debug)]
pub struct ParseError {
    pub message: String,
}

pub fn parse(_source: &str) -> Result<Program, ParseError> {
    Err(ParseError {
        message: "Le parser normatif complet est en cours d'implémentation.".into(),
    })
}
