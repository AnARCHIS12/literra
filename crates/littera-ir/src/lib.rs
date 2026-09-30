use littera_ast::{BinaryOperator, Expression, Identifier, Program, Statement};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    pub name: String,
    pub functions: Vec<Function>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    pub parameters: Vec<String>,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Print(Value),
    ReadLine { target: String, prompt: Value },
    Let { target: String, value: Value },
    Assign { target: String, value: Value },
    Return(Option<Value>),
    If { condition: Value, then_blocks: Vec<Block>, else_blocks: Vec<Block> },
    While { condition: Value, blocks: Vec<Block> },
    ForEach { variable: String, collection: Value, blocks: Vec<Block> },
    Evaluate(Value),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Text(String),
    Integer(i64),
    Boolean(bool),
    Name(String),
    Binary { left: Box<Value>, operator: BinaryOperator, right: Box<Value> },
    Call { function: String, arguments: Vec<Value> },
    Field { object: Box<Value>, name: String },
}

pub fn lower(program: &Program) -> Module {
    let mut functions = Vec::new();

    for item in &program.items {
        match item {
            littera_ast::Item::Start(event) => {
                functions.push(Function {
                    name: "demarrage".into(),
                    parameters: Vec::new(),
                    blocks: lower_statements(&event.body),
                });
            }
            littera_ast::Item::Function(function) => {
                functions.push(Function {
                    name: function.name.0.clone(),
                    parameters: function.parameters.iter().map(|p| p.name.0.clone()).collect(),
                    blocks: lower_statements(&function.body),
                });
            }
            _ => {}
        }
    }

    Module { name: program.name.clone(), functions }
}

fn lower_statements(statements: &[Statement]) -> Vec<Block> {
    statements.iter().map(lower_statement).collect()
}

fn lower_statement(statement: &Statement) -> Block {
    match statement {
        Statement::Display(value) => Block::Print(lower_expression(value)),
        Statement::Ask { question, target } =>
            Block::ReadLine { target: target.0.clone(), prompt: lower_expression(question) },
        Statement::Let { name, value } =>
            Block::Let { target: name.0.clone(), value: lower_expression(value) },
        Statement::Assign { target, value } =>
            Block::Assign { target: target.0.clone(), value: lower_expression(value) },
        Statement::Return(value) => Block::Return(value.as_ref().map(lower_expression)),
        Statement::If { condition, then_body, else_body } =>
            Block::If {
                condition: lower_expression(condition),
                then_blocks: lower_statements(then_body),
                else_blocks: lower_statements(else_body),
            },
        Statement::While { condition, body } =>
            Block::While { condition: lower_expression(condition), blocks: lower_statements(body) },
        Statement::ForEach { variable, collection, body } =>
            Block::ForEach {
                variable: variable.0.clone(),
                collection: lower_expression(collection),
                blocks: lower_statements(body),
            },
        Statement::Expression(expression) => Block::Evaluate(lower_expression(expression)),
    }
}

fn lower_expression(expression: &Expression) -> Value {
    match expression {
        Expression::Text(v) => Value::Text(v.clone()),
        Expression::Integer(v) => Value::Integer(*v),
        Expression::Real(v) => Value::Text(v.clone()),
        Expression::Boolean(v) => Value::Boolean(*v),
        Expression::Name(Identifier(v)) => Value::Name(v.clone()),
        Expression::Binary { left, operator, right } =>
            Value::Binary {
                left: Box::new(lower_expression(left)),
                operator: operator.clone(),
                right: Box::new(lower_expression(right)),
            },
        Expression::Call { function, arguments } =>
            Value::Call {
                function: function.0.clone(),
                arguments: arguments.iter().map(lower_expression).collect(),
            },
        Expression::Field { object, name } =>
            Value::Field { object: Box::new(lower_expression(object)), name: name.0.clone() },
    }
}
