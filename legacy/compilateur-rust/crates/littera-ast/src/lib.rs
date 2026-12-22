#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    pub name: String,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Start(EventBlock),
    Declaration(Declaration),
    Function(Function),
    Structure(Structure),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventBlock {
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub name: Identifier,
    pub parameters: Vec<Parameter>,
    pub return_type: Option<TypeRef>,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    pub name: Identifier,
    pub ty: TypeRef,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Structure {
    pub name: Identifier,
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: Identifier,
    pub ty: TypeRef,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Declaration {
    Value { name: Identifier, value: Expression },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    Display(Expression),
    Ask { question: Expression, target: Identifier },
    Let { name: Identifier, value: Expression },
    Assign { target: Identifier, value: Expression },
    Return(Option<Expression>),
    If { condition: Expression, then_body: Vec<Statement>, else_body: Vec<Statement> },
    While { condition: Expression, body: Vec<Statement> },
    ForEach { variable: Identifier, collection: Expression, body: Vec<Statement> },
    Expression(Expression),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    Text(String),
    Integer(i64),
    Real(String),
    Boolean(bool),
    Name(Identifier),
    Binary { left: Box<Expression>, operator: BinaryOperator, right: Box<Expression> },
    Call { function: Identifier, arguments: Vec<Expression> },
    Field { object: Box<Expression>, name: Identifier },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Equal,
    NotEqual,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
    And,
    Or,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeRef {
    Named(Identifier),
    List(Box<TypeRef>),
    Optional(Box<TypeRef>),
    Result(Box<TypeRef>, Box<TypeRef>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identifier(pub String);
