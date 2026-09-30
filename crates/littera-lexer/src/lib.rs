//! Lexeur Littéra.
//!
//! Le lexer transforme le texte en tokens avec des positions stables.
//! La sémantique est laissée au parser et aux passes suivantes.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    Word(String),
    String(String),
    Integer(i64),
    Dot,
    Comma,
    Semicolon,
    Newline,
}
