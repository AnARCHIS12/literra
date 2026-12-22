use std::collections::HashMap;

use littera_ast::{
    BinaryOperator, Expression, Function, Item, Program, Statement, TypeRef,
};
use littera_types::Type;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticError {
    pub message: String,
}

#[derive(Debug, Clone)]
struct FunctionSignature {
    parameters: Vec<Type>,
    result: Type,
}

pub fn analyze(program: &Program) -> Result<HashMap<String, Type>, SemanticError> {
    let mut analyzer = Analyzer::new();

    if !program.items.iter().any(|item| matches!(item, Item::Start(_))) {
        return Err(SemanticError { message: "Le programme doit définir un bloc « Lorsque l’application commence ».".into() });
    }

    for item in &program.items {
        match item {
            Item::Structure(s) => {
                analyzer.structures.insert(s.name.0.clone(), s.clone());
            }
            Item::Function(f) => {
                let parameters = f.parameters
                    .iter()
                    .map(|p| analyzer.resolve_type(&p.ty))
                    .collect::<Result<Vec<_>, _>>()?;
                let result = match &f.return_type {
                    Some(ty) => analyzer.resolve_type(ty)?,
                    None => Type::Vide,
                };
                if analyzer.functions.insert(
                    f.name.0.clone(),
                    FunctionSignature { parameters, result },
                ).is_some() {
                    return Err(SemanticError { message: format!("La fonction « {} » est déclarée plusieurs fois.", f.name.0) });
                }
            }
            Item::Declaration(d) => {
                let littera_ast::Declaration::Value { name, value } = d;
                if analyzer.globals.contains_key(&name.0) {
                    return Err(SemanticError { message: format!("Le nom « {} » est déjà déclaré.", name.0) });
                }
                let ty = analyzer.expression_type(value, &analyzer.globals)?;
                analyzer.globals.insert(name.0.clone(), ty);
            }
            Item::Start(_) => {}
        }
    }

    for item in &program.items {
        match item {
            Item::Start(event) => analyzer.check_statements(&event.body, &mut analyzer.globals.clone(), None)?,
            Item::Function(function) => analyzer.check_function(function)?,
            _ => {}
        }
    }

    Ok(analyzer.globals)
}

struct Analyzer {
    globals: HashMap<String, Type>,
    structures: HashMap<String, littera_ast::Structure>,
    functions: HashMap<String, FunctionSignature>,
}

impl Analyzer {
    fn new() -> Self {
        Self {
            globals: HashMap::new(),
            structures: HashMap::new(),
            functions: HashMap::new(),
        }
    }

    fn check_function(&self, function: &Function) -> Result<(), SemanticError> {
        let mut scope = self.globals.clone();
        for parameter in &function.parameters {
            let ty = self.resolve_type(&parameter.ty)?;
            if scope.insert(parameter.name.0.clone(), ty).is_some() {
                return Err(self.error(format!("Le paramètre « {} » est déclaré plusieurs fois.", parameter.name.0)));
            }
        }

        self.check_statements(&function.body, &mut scope, function.return_type.as_ref())
    }

    fn check_statements(
        &self,
        statements: &[Statement],
        scope: &mut HashMap<String, Type>,
        return_type: Option<&TypeRef>,
    ) -> Result<(), SemanticError> {
        for statement in statements {
            match statement {
                Statement::Display(value) => {
                    self.expression_type(value, scope)?;
                }
                Statement::Ask { question, target } => {
                    let question_type = self.expression_type(question, scope)?;
                    self.require(&question_type, &Type::Texte, "La question doit être de type texte.")?;
                    scope.insert(target.0.clone(), Type::Texte);
                }
                Statement::Let { name, value } => {
                    if scope.contains_key(&name.0) {
                        return Err(self.error(format!("Le nom « {} » est déjà déclaré dans cette portée.", name.0)));
                    }
                    let ty = self.expression_type(value, scope)?;
                    scope.insert(name.0.clone(), ty);
                }
                Statement::Assign { target, value } => {
                    let expected = scope.get(&target.0)
                        .ok_or_else(|| self.error(format!("Le nom « {} » n’existe pas.", target.0)))?
                        .clone();
                    let actual = self.expression_type(value, scope)?;
                    self.require(&actual, &expected, &format!("Impossible d’affecter {} à « {} » (type attendu : {}).", actual.nom(), target.0, expected.nom()))?;
                }
                Statement::Return(value) => {
                    let expected = match return_type {
                        Some(t) => self.resolve_type(t)?,
                        None => Type::Vide,
                    };
                    let actual = match value {
                        Some(v) => self.expression_type(v, scope)?,
                        None => Type::Vide,
                    };
                    self.require(&actual, &expected, "Le type de retour ne correspond pas à la signature de la fonction.")?;
                }
                Statement::If { condition, then_body, else_body } => {
                    let ty = self.expression_type(condition, scope)?;
                    self.require(&ty, &Type::Booleen, "La condition de « si » doit être booléenne.")?;
                    let mut then_scope = scope.clone();
                    let mut else_scope = scope.clone();
                    self.check_statements(then_body, &mut then_scope, return_type)?;
                    self.check_statements(else_body, &mut else_scope, return_type)?;
                }
                Statement::While { condition, body } => {
                    let ty = self.expression_type(condition, scope)?;
                    self.require(&ty, &Type::Booleen, "La condition de « tant que » doit être booléenne.")?;
                    let mut body_scope = scope.clone();
                    self.check_statements(body, &mut body_scope, return_type)?;
                }
                Statement::ForEach { variable, collection, body } => {
                    let collection_type = self.expression_type(collection, scope)?;
                    let element_type = match collection_type {
                        Type::Liste(inner) | Type::Ensemble(inner) => *inner,
                        _ => return Err(self.error("« pour chaque » attend une liste ou un ensemble.")),
                    };
                    let mut body_scope = scope.clone();
                    body_scope.insert(variable.0.clone(), element_type);
                    self.check_statements(body, &mut body_scope, return_type)?;
                }
                Statement::Expression(value) => {
                    self.expression_type(value, scope)?;
                }
            }
        }
        Ok(())
    }

    fn expression_type(
        &self,
        expression: &Expression,
        scope: &HashMap<String, Type>,
    ) -> Result<Type, SemanticError> {
        match expression {
            Expression::Text(_) => Ok(Type::Texte),
            Expression::Integer(_) => Ok(Type::Entier),
            Expression::Real(_) => Ok(Type::Reel),
            Expression::Boolean(_) => Ok(Type::Booleen),
            Expression::Name(name) => scope.get(&name.0)
                .cloned()
                .or_else(|| self.globals.get(&name.0).cloned())
                .ok_or_else(|| self.error(format!("Le nom « {} » n’existe pas.", name.0))),
            Expression::Binary { left, operator, right } => {
                let l = self.expression_type(left, scope)?;
                let r = self.expression_type(right, scope)?;
                match operator {
                    BinaryOperator::Add => {
                        if l == Type::Texte && r == Type::Texte { Ok(Type::Texte) }
                        else if self.is_numeric(&l) && self.is_numeric(&r) { Ok(self.numeric_result(&l, &r)) }
                        else { Err(self.error("L’opérateur « + » attend deux textes ou deux nombres.")) }
                    }
                    BinaryOperator::Subtract | BinaryOperator::Multiply | BinaryOperator::Divide => {
                        if self.is_numeric(&l) && self.is_numeric(&r) { Ok(self.numeric_result(&l, &r)) }
                        else { Err(self.error("Cette opération attend deux nombres.")) }
                    }
                    BinaryOperator::Equal | BinaryOperator::NotEqual => {
                        self.require(&l, &r, "Les deux valeurs comparées doivent avoir le même type.")?;
                        Ok(Type::Booleen)
                    }
                    BinaryOperator::Less | BinaryOperator::LessOrEqual |
                    BinaryOperator::Greater | BinaryOperator::GreaterEqual => {
                        if self.is_numeric(&l) && self.is_numeric(&r) || l == Type::Texte && r == Type::Texte {
                            Ok(Type::Booleen)
                        } else {
                            Err(self.error("Cette comparaison attend deux nombres ou deux textes."))
                        }
                    }
                    BinaryOperator::And | BinaryOperator::Or => {
                        self.require(&l, &Type::Booleen, "Le premier opérande doit être booléen.")?;
                        self.require(&r, &Type::Booleen, "Le second opérande doit être booléen.")?;
                        Ok(Type::Booleen)
                    }
                }
            }
            Expression::Call { function, arguments } => {
                let signature = self.functions.get(&function.0)
                    .ok_or_else(|| self.error(format!("La fonction « {} » n’existe pas.", function.0)))?;
                if arguments.len() != signature.parameters.len() {
                    return Err(self.error(format!("La fonction « {} » attend {} argument(s), mais {} ont été fournis.", function.0, signature.parameters.len(), arguments.len())));
                }
                for (argument, expected) in arguments.iter().zip(&signature.parameters) {
                    let actual = self.expression_type(argument, scope)?;
                    self.require(&actual, expected, "Le type d’un argument ne correspond pas à celui attendu.")?;
                }
                Ok(signature.result.clone())
            }
            Expression::Field { object, name } => {
                let object_type = self.expression_type(object, scope)?;
                let Type::Structure(structure_name) = object_type else {
                    return Err(self.error("L’accès à un champ nécessite une structure."));
                };
                let structure = self.structures.get(&structure_name)
                    .ok_or_else(|| self.error(format!("La structure « {} » n’existe pas.", structure_name)))?;
                let field = structure.fields.iter().find(|f| f.name.0 == name.0)
                    .ok_or_else(|| self.error(format!("Le champ « {} » n’existe pas dans « {} ».", name.0, structure_name)))?;
                self.resolve_type(&field.ty)
            }
        }
    }

    fn resolve_type(&self, reference: &TypeRef) -> Result<Type, SemanticError> {
        match reference {
            TypeRef::Named(name) => match name.0.as_str() {
                "texte" => Ok(Type::Texte),
                "entier" => Ok(Type::Entier),
                "réel" | "reel" => Ok(Type::Reel),
                "booléen" | "booleen" => Ok(Type::Booleen),
                "octets" => Ok(Type::Octets),
                "caractère" | "caractere" => Ok(Type::Caractere),
                "vide" => Ok(Type::Vide),
                name if self.structures.contains_key(name) => Ok(Type::Structure(name.into())),
                name => Err(self.error(format!("Le type « {} » n’existe pas.", name))),
            },
            TypeRef::List(inner) => Ok(Type::Liste(Box::new(self.resolve_type(inner)?))),
            TypeRef::Optional(inner) => Ok(Type::Option(Box::new(self.resolve_type(inner)?))),
            TypeRef::Result(ok, error) => Ok(Type::Resultat(Box::new(self.resolve_type(ok)?), Box::new(self.resolve_type(error)?))),
        }
    }

    fn is_numeric(&self, ty: &Type) -> bool {
        matches!(ty, Type::Entier | Type::Reel)
    }

    fn numeric_result(&self, left: &Type, right: &Type) -> Type {
        if *left == Type::Reel || *right == Type::Reel { Type::Reel } else { Type::Entier }
    }

    fn require(&self, actual: &Type, expected: &Type, message: &str) -> Result<(), SemanticError> {
        if actual == expected { Ok(()) } else { Err(self.error(message.to_owned())) }
    }

    fn error(&self, message: String) -> SemanticError {
        SemanticError { message }
    }
}
