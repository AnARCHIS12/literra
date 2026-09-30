//! Analyse sémantique Littéra.

use littera_ast::Program;

#[derive(Debug)]
pub struct SemanticError {
    pub message: String,
}

pub fn analyze(_program: &Program) -> Result<(), SemanticError> {
    Ok(())
}
