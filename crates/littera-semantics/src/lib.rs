use std::collections::HashMap;
use littera_ast::{Expression, Item, Program, Statement};
use littera_types::Type;

#[derive(Debug)]
pub struct SemanticError { pub message: String }

pub fn analyze(program: &Program) -> Result<HashMap<String, Type>, SemanticError> {
    let mut symbols = HashMap::new();
    for item in &program.items {
        if let Item::Start(event) = item {
            for statement in &event.body {
                match statement {
                    Statement::Ask { target, .. } => { symbols.insert(target.0.clone(), Type::Texte); }
                    Statement::Display(Expression::Name(name)) => {
                        if !symbols.contains_key(&name.0) {
                            return Err(SemanticError { message: format!("Le nom « {} » n’existe pas.", name.0) });
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(symbols)
}