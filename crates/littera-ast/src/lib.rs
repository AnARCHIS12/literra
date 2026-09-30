#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub name: String,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Start(EventBlock),
    Declaration(Declaration),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventBlock {
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    Display(Expression),
    Ask { question: Expression, target: Identifier },
    Let { name: Identifier, value: Expression },
    Return(Expression),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Declaration {
    Value { name: Identifier, value: Expression },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    Text(String),
    Integer(i64),
    Boolean(bool),
    Name(Identifier),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identifier(pub String);