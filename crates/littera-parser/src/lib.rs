use littera_ast::{Declaration, EventBlock, Expression, Identifier, Item, Program, Statement};
use littera_lexer::{lex, Token, TokenKind};

#[derive(Debug)]
pub struct ParseError {
    pub message: String,
    pub line: usize,
}

pub fn parse(source: &str) -> Result<Program, ParseError> {
    let tokens = lex(source).map_err(|e| ParseError { message: e.message, line: e.span.line })?;
    let mut p = Parser { tokens, pos: 0 };
    p.program()
}

struct Parser { tokens: Vec<Token>, pos: usize }

impl Parser {
    fn program(&mut self) -> Result<Program, ParseError> {
        self.skip_newlines();
        self.expect_word("application")?;
        let name = self.expect_string()?;
        self.skip_newlines();
        let mut items = Vec::new();

        while !self.eof() {
            if self.peek_word("Lorsque") {
                items.push(Item::Start(self.start_block()?));
            } else if self.peek_word("données") || self.peek_word("donnees") {
                self.pos += 1;
                self.skip_punctuation();
            } else {
                return self.error("Je ne comprends pas cette partie du programme.");
            }
            self.skip_newlines();
        }

        Ok(Program { name, items })
    }

    fn start_block(&mut self) -> Result<EventBlock, ParseError> {
        self.expect_word("Lorsque")?;
        self.expect_word("l'application").or_else(|_| self.expect_word("l’application"))?;
        self.expect_word("commence")?;
        self.skip_punctuation();
        self.skip_newlines();
        let mut body = Vec::new();

        while !self.eof() && !self.peek_word("Lorsque") {
            if self.peek_phrase(&["elle", "affiche"]) {
                self.expect_word("elle")?; self.expect_word("affiche")?;
                body.push(Statement::Display(self.expression()?));
            } else if self.peek_phrase(&["elle", "demande"]) {
                self.expect_word("elle")?; self.expect_word("demande")?;
                let question = self.expression()?;
                self.expect_word("et")?; self.expect_word("mémorise")?;
                self.expect_word("la")?; self.expect_word("réponse")?;
                self.expect_word("dans")?;
                let target = Identifier(self.expect_string()?);
                body.push(Statement::Ask { question, target });
            } else {
                return self.error("Je ne comprends pas cette phrase. Une action attendue est par exemple « elle affiche "Bonjour" ».");
            }
            self.skip_punctuation();
            self.skip_newlines();
        }
        Ok(EventBlock { body })
    }

    fn expression(&mut self) -> Result<Expression, ParseError> {
        match self.next_kind() {
            Some(TokenKind::String(v)) => Ok(Expression::Text(v)),
            Some(TokenKind::Integer(v)) => Ok(Expression::Integer(v)),
            Some(TokenKind::Word(v)) if v == "vrai" => Ok(Expression::Boolean(true)),
            Some(TokenKind::Word(v)) if v == "faux" => Ok(Expression::Boolean(false)),
            Some(TokenKind::Word(v)) => Ok(Expression::Name(Identifier(v))),
            _ => self.error("Une expression était attendue."),
        }
    }

    fn expect_word(&mut self, expected: &str) -> Result<(), ParseError> {
        match self.next_kind() {
            Some(TokenKind::Word(v)) if v == expected => Ok(()),
            _ => self.error(&format!("J’attendais « {expected} » ici.")),
        }
    }

    fn expect_string(&mut self) -> Result<String, ParseError> {
        match self.next_kind() {
            Some(TokenKind::String(v)) => Ok(v),
            _ => self.error("J’attendais un texte entre guillemets."),
        }
    }

    fn next_kind(&mut self) -> Option<TokenKind> {
        let value = self.tokens.get(self.pos).map(|t| t.kind.clone());
        self.pos += usize::from(value.is_some());
        value
    }

    fn peek_word(&self, word: &str) -> bool {
        matches!(self.tokens.get(self.pos).map(|t| &t.kind), Some(TokenKind::Word(v)) if v == word)
    }

    fn peek_phrase(&self, words: &[&str]) -> bool {
        words.iter().enumerate().all(|(i,w)| matches!(self.tokens.get(self.pos+i).map(|t| &t.kind), Some(TokenKind::Word(v)) if v == *w))
    }

    fn skip_newlines(&mut self) { while matches!(self.tokens.get(self.pos).map(|t| &t.kind), Some(TokenKind::Newline)) { self.pos += 1; } }
    fn skip_punctuation(&mut self) { while matches!(self.tokens.get(self.pos).map(|t| &t.kind), Some(TokenKind::Dot|TokenKind::Comma|TokenKind::Semicolon)) { self.pos += 1; } }
    fn eof(&self) -> bool { self.pos >= self.tokens.len() }
    fn error(&self, message: &str) -> Result<T, ParseError> { Err(ParseError { message: message.into(), line: self.tokens.get(self.pos).map(|t| t.span.line).unwrap_or(0) }) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_real_littera() {
        let p = parse("application "Bonjour"\n\nLorsque l’application commence,\nelle affiche "Bonjour, monde !".").unwrap();
        assert_eq!(p.name, "Bonjour");
        assert_eq!(p.items.len(), 1);
    }
}