use littera_ast::{
    BinaryOperator, Declaration, EventBlock, Expression, Field, Function, Identifier, Item,
    Parameter, Program, Statement, Structure, TypeRef,
};
use littera_lexer::{lex, Token, TokenKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
    pub line: usize,
}

pub fn parse(source: &str) -> Result<Program, ParseError> {
    let tokens = lex(source).map_err(|e| ParseError { message: e.message, line: e.span.line })?;
    Parser { tokens, pos: 0 }.program()
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn program(&mut self) -> Result<Program, ParseError> {
        self.skip_layout();
        self.expect_word("application")?;
        let name = self.expect_string()?;
        self.skip_layout();

        let mut items = Vec::new();
        while !self.eof() {
            if self.peek_word("Lorsque") {
                items.push(Item::Start(self.start_block()?));
            } else if self.peek_word("fonction") {
                items.push(Item::Function(self.function()?));
            } else if self.peek_word("données") || self.peek_word("donnees") {
                items.extend(self.structures()?);
            } else if self.peek_word("constante") {
                items.push(Item::Declaration(self.declaration()?));
            } else {
                return self.error("Élément de programme inattendu.");
            }
            self.skip_layout();
        }

        Ok(Program { name, items })
    }

    fn start_block(&mut self) -> Result<EventBlock, ParseError> {
        self.expect_word("Lorsque")?;
        self.expect_word("l'application")?;
        self.expect_word("commence")?;
        self.skip_punctuation();
        let body = self.statements_until_top_level()?;
        Ok(EventBlock { body })
    }

    fn function(&mut self) -> Result<Function, ParseError> {
        self.expect_word("fonction")?;
        let name = Identifier(self.expect_word_value()?);
        self.expect(TokenKind::LeftParen)?;
        let mut parameters = Vec::new();
        if !self.peek_kind(|k| matches!(k, TokenKind::RightParen)) {
            loop {
                let parameter_name = Identifier(self.expect_word_value()?);
                self.expect(TokenKind::Colon)?;
                let ty = self.type_ref()?;
                parameters.push(Parameter { name: parameter_name, ty });
                if self.take_kind(|k| matches!(k, TokenKind::Comma)) {
                    continue;
                }
                break;
            }
        }
        self.expect(TokenKind::RightParen)?;

        let return_type = if self.peek_word("retourne") {
            self.pos += 1;
            Some(self.type_ref()?)
        } else if self.take_kind(|k| matches!(k, TokenKind::Colon)) {
            Some(self.type_ref()?)
        } else {
            None
        };

        self.skip_layout();
        let body = self.braced_statements()?;
        Ok(Function { name, parameters, return_type, body })
    }

    fn structures(&mut self) -> Result<Vec<Item>, ParseError> {
        self.pos += 1;
        self.skip_layout();
        let mut items = Vec::new();

        if self.take_kind(|k| matches!(k, TokenKind::LeftBrace)) {
            self.skip_layout();
            while !self.take_kind(|k| matches!(k, TokenKind::RightBrace)) {
                let name = Identifier(self.expect_word_value()?);
                self.skip_layout();
                self.expect(TokenKind::LeftBrace)?;
                let mut fields = Vec::new();
                self.skip_layout();
                while !self.take_kind(|k| matches!(k, TokenKind::RightBrace)) {
                    let field_name = Identifier(self.expect_word_value()?);
                    self.expect(TokenKind::Colon)?;
                    let ty = self.type_ref()?;
                    fields.push(Field { name: field_name, ty });
                    self.skip_statement_end();
                }
                items.push(Item::Structure(Structure { name, fields }));
                self.skip_layout();
            }
        } else {
            return self.error("Le bloc « données » doit être délimité par des accolades.");
        }

        Ok(items)
    }

    fn declaration(&mut self) -> Result<Declaration, ParseError> {
        self.expect_word("constante")?;
        let name = Identifier(self.expect_word_value()?);
        self.expect(TokenKind::Equal)?;
        let value = self.expression()?;
        self.skip_statement_end();
        Ok(Declaration::Value { name, value })
    }

    fn statements_until_top_level(&mut self) -> Result<Vec<Statement>, ParseError> {
        let mut body = Vec::new();
        while !self.eof() && !self.peek_word("Lorsque") && !self.peek_word("fonction")
            && !self.peek_word("données") && !self.peek_word("donnees") && !self.peek_word("constante") {
            self.skip_layout();
            if self.eof() || self.peek_word("Lorsque") || self.peek_word("fonction")
                || self.peek_word("données") || self.peek_word("donnees") || self.peek_word("constante") {
                break;
            }
            body.push(self.statement()?);
            self.skip_statement_end();
        }
        Ok(body)
    }

    fn braced_statements(&mut self) -> Result<Vec<Statement>, ParseError> {
        self.expect(TokenKind::LeftBrace)?;
        let mut body = Vec::new();
        self.skip_layout();
        while !self.take_kind(|k| matches!(k, TokenKind::RightBrace)) {
            if self.eof() {
                return self.error("Accolade fermante attendue.");
            }
            body.push(self.statement()?);
            self.skip_statement_end();
            self.skip_layout();
        }
        Ok(body)
    }

    fn statement(&mut self) -> Result<Statement, ParseError> {
        if self.peek_phrase(&["elle", "affiche"]) {
            self.pos += 2;
            return Ok(Statement::Display(self.expression()?));
        }

        if self.peek_phrase(&["elle", "demande"]) {
            self.pos += 2;
            let question = self.primary()?;
            self.expect_word("et")?;
            self.expect_word("mémorise")?;
            self.expect_word("la")?;
            self.expect_word("réponse")?;
            self.expect_word("dans")?;
            let target = Identifier(self.expect_word_value()?);
            return Ok(Statement::Ask { question, target });
        }

        if self.peek_word("mémorise") || self.peek_word("memorise") {
            self.pos += 1;
            let value = self.expression()?;
            self.expect_word("dans")?;
            let name = Identifier(self.expect_word_value()?);
            return Ok(Statement::Let { name, value });
        }

        if self.peek_word("retourne") {
            self.pos += 1;
            if self.peek_statement_end() || self.peek_kind(|k| matches!(k, TokenKind::RightBrace)) {
                return Ok(Statement::Return(None));
            }
            return Ok(Statement::Return(Some(self.expression()?)));
        }

        if self.peek_word("si") {
            self.pos += 1;
            let condition = self.expression()?;
            let then_body = self.braced_statements()?;
            let else_body = if self.peek_word("sinon") {
                self.pos += 1;
                self.braced_statements()?
            } else {
                Vec::new()
            };
            return Ok(Statement::If { condition, then_body, else_body });
        }

        if self.peek_word("tant") {
            self.pos += 1;
            self.expect_word("que")?;
            let condition = self.expression()?;
            let body = self.braced_statements()?;
            return Ok(Statement::While { condition, body });
        }

        if self.peek_word("pour") {
            self.pos += 1;
            self.expect_word("chaque")?;
            let variable = Identifier(self.expect_word_value()?);
            self.expect_word("dans")?;
            let collection = self.expression()?;
            let body = self.braced_statements()?;
            return Ok(Statement::ForEach { variable, collection, body });
        }

        if self.peek_kind(|k| matches!(k, TokenKind::Word(_))) && self.looks_like_assignment() {
            let target = Identifier(self.expect_word_value()?);
            self.expect(TokenKind::Equal)?;
            let value = self.expression()?;
            return Ok(Statement::Assign { target, value });
        }

        Ok(Statement::Expression(self.expression()?))
    }

    fn looks_like_assignment(&self) -> bool {
        matches!(self.tokens.get(self.pos + 1).map(|t| &t.kind), Some(TokenKind::Equal))
    }

    fn expression(&mut self) -> Result<Expression, ParseError> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expression, ParseError> {
        let mut left = self.parse_and()?;
        while self.peek_word("ou") {
            self.pos += 1;
            let right = self.parse_and()?;
            left = Expression::Binary { left: Box::new(left), operator: BinaryOperator::Or, right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expression, ParseError> {
        let mut left = self.parse_equality()?;
        while self.peek_word("et") {
            self.pos += 1;
            let right = self.parse_equality()?;
            left = Expression::Binary { left: Box::new(left), operator: BinaryOperator::And, right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_equality(&mut self) -> Result<Expression, ParseError> {
        let mut left = self.parse_comparison()?;
        loop {
            let op = if self.take_kind(|k| matches!(k, TokenKind::EqualEqual)) {
                Some(BinaryOperator::Equal)
            } else if self.take_kind(|k| matches!(k, TokenKind::NotEqual)) {
                Some(BinaryOperator::NotEqual)
            } else {
                None
            };
            let Some(operator) = op else { break };
            let right = self.parse_comparison()?;
            left = Expression::Binary { left: Box::new(left), operator, right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expression, ParseError> {
        let mut left = self.parse_term()?;
        loop {
            let operator = match self.tokens.get(self.pos).map(|t| &t.kind) {
                Some(TokenKind::Less) => BinaryOperator::Less,
                Some(TokenKind::LessEqual) => BinaryOperator::LessOrEqual,
                Some(TokenKind::Greater) => BinaryOperator::Greater,
                Some(TokenKind::GreaterEqual) => BinaryOperator::GreaterOrEqual,
                _ => break,
            };
            self.pos += 1;
            let right = self.parse_term()?;
            left = Expression::Binary { left: Box::new(left), operator, right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expression, ParseError> {
        let mut left = self.parse_factor()?;
        loop {
            let operator = match self.tokens.get(self.pos).map(|t| &t.kind) {
                Some(TokenKind::Plus) => BinaryOperator::Add,
                Some(TokenKind::Minus) => BinaryOperator::Subtract,
                _ => break,
            };
            self.pos += 1;
            let right = self.parse_factor()?;
            left = Expression::Binary { left: Box::new(left), operator, right: Box::new(right) };
        }
        Ok(left)
    }

    fn parse_factor(&mut self) -> Result<Expression, ParseError> {
        let mut left = self.primary()?;
        loop {
            let operator = match self.tokens.get(self.pos).map(|t| &t.kind) {
                Some(TokenKind::Star) => BinaryOperator::Multiply,
                Some(TokenKind::Slash) => BinaryOperator::Divide,
                _ => break,
            };
            self.pos += 1;
            let right = self.primary()?;
            left = Expression::Binary { left: Box::new(left), operator, right: Box::new(right) };
        }
        Ok(left)
    }

    fn primary(&mut self) -> Result<Expression, ParseError> {
        let mut value = match self.next_kind() {
            Some(TokenKind::String(v)) => Expression::Text(v),
            Some(TokenKind::Integer(v)) => Expression::Integer(v),
            Some(TokenKind::Real(v)) => Expression::Real(v),
            Some(TokenKind::Word(v)) if v == "vrai" => Expression::Boolean(true),
            Some(TokenKind::Word(v)) if v == "faux" => Expression::Boolean(false),
            Some(TokenKind::Word(v)) => Expression::Name(Identifier(v)),
            Some(TokenKind::LeftParen) => {
                let e = self.expression()?;
                self.expect(TokenKind::RightParen)?;
                e
            }
            _ => return self.error("Une expression était attendue."),
        };

        loop {
            if self.take_kind(|k| matches!(k, TokenKind::LeftParen)) {
                let function = match value {
                    Expression::Name(id) => id,
                    _ => return self.error("Seul un nom de fonction peut être appelé ici."),
                };
                let mut arguments = Vec::new();
                if !self.peek_kind(|k| matches!(k, TokenKind::RightParen)) {
                    loop {
                        arguments.push(self.expression()?);
                        if !self.take_kind(|k| matches!(k, TokenKind::Comma)) {
                            break;
                        }
                    }
                }
                self.expect(TokenKind::RightParen)?;
                value = Expression::Call { function, arguments };
            } else if self.take_kind(|k| matches!(k, TokenKind::Dot)) {
                let name = Identifier(self.expect_word_value()?);
                value = Expression::Field { object: Box::new(value), name };
            } else {
                break;
            }
        }

        Ok(value)
    }

    fn type_ref(&mut self) -> Result<TypeRef, ParseError> {
        let name = self.expect_word_value()?;
        match name.as_str() {
            "liste" => {
                let inner = if self.peek_word("de") { self.pos += 1; self.type_ref()? } else { TypeRef::Named(Identifier("inconnu".into())) };
                Ok(TypeRef::List(Box::new(inner)))
            }
            "optionnel" => Ok(TypeRef::Optional(Box::new(self.type_ref()?))),
            "résultat" | "resultat" => {
                let ok = self.type_ref()?;
                let error = if self.peek_word("ou") { self.pos += 1; self.type_ref()? } else { TypeRef::Named(Identifier("erreur".into())) };
                Ok(TypeRef::Result(Box::new(ok), Box::new(error)))
            }
            _ => Ok(TypeRef::Named(Identifier(name))),
        }
    }

    fn expect_word_value(&mut self) -> Result<String, ParseError> {
        match self.next_kind() {
            Some(TokenKind::Word(v)) => Ok(v),
            _ => self.error("J’attendais un identifiant."),
        }
    }

    fn expect_string(&mut self) -> Result<String, ParseError> {
        match self.next_kind() {
            Some(TokenKind::String(v)) => Ok(v),
            _ => self.error("J’attendais un texte entre guillemets."),
        }
    }

    fn expect_word(&mut self, expected: &str) -> Result<(), ParseError> {
        match self.next_kind() {
            Some(TokenKind::Word(v)) if v == expected => Ok(()),
            _ => self.error(&format!("J’attendais « {expected} » ici.")),
        }
    }

    fn expect(&mut self, expected: TokenKind) -> Result<(), ParseError> {
        let actual = self.next_kind();
        if actual.as_ref() == Some(&expected) { Ok(()) } else { self.error("Un symbole syntaxique attendu est absent.") }
    }

    fn next_kind(&mut self) -> Option<TokenKind> {
        let value = self.tokens.get(self.pos).map(|t| t.kind.clone());
        if value.is_some() { self.pos += 1; }
        value
    }

    fn take_kind(&mut self, predicate: impl FnOnce(&TokenKind) -> bool) -> bool {
        if self.tokens.get(self.pos).map(|t| predicate(&t.kind)).unwrap_or(false) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn peek_kind(&self, predicate: impl FnOnce(&TokenKind) -> bool) -> bool {
        self.tokens.get(self.pos).map(|t| predicate(&t.kind)).unwrap_or(false)
    }

    fn peek_word(&self, word: &str) -> bool {
        matches!(self.tokens.get(self.pos).map(|t| &t.kind), Some(TokenKind::Word(v)) if v == word)
    }

    fn peek_phrase(&self, words: &[&str]) -> bool {
        words.iter().enumerate().all(|(i, w)| matches!(self.tokens.get(self.pos+i).map(|t| &t.kind), Some(TokenKind::Word(v)) if v == *w))
    }

    fn peek_statement_end(&self) -> bool {
        matches!(self.tokens.get(self.pos).map(|t| &t.kind), Some(TokenKind::Dot | TokenKind::Comma | TokenKind::Semicolon | TokenKind::Newline))
    }

    fn skip_statement_end(&mut self) {
        while self.take_kind(|k| matches!(k, TokenKind::Dot | TokenKind::Comma | TokenKind::Semicolon | TokenKind::Newline)) {}
    }

    fn skip_punctuation(&mut self) {
        while self.take_kind(|k| matches!(k, TokenKind::Dot | TokenKind::Comma | TokenKind::Semicolon)) {}
    }

    fn skip_layout(&mut self) {
        self.skip_statement_end();
    }

    fn eof(&self) -> bool { self.pos >= self.tokens.len() }

    fn error<T>(&self, message: &str) -> Result<T, ParseError> {
        Err(ParseError {
            message: message.into(),
            line: self.tokens.get(self.pos).map(|t| t.span.line).unwrap_or(0),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_real_littera() {
        let source = "application \"Bonjour\"\n\nLorsque l’application commence,\nell​e affiche \"Bonjour, monde !\".";
        let p = parse(&source.replace("ell​e", "elle")).unwrap();
        assert_eq!(p.name, "Bonjour");
        assert_eq!(p.items.len(), 1);
    }

    #[test]
    fn parse_function_and_control_flow() {
        let source = r#"application "Calcul"
fonction additionner(a: entier, b: entier) retourne entier {
    si a > b {
        retourne a
    } sinon {
        retourne b
    }
}
Lorsque l'application commence,
mémorise 10 dans total.
total = total + 2.
elle affiche total.
"#;
        let p = parse(source).unwrap();
        assert_eq!(p.items.len(), 2);
        match &p.items[0] {
            Item::Function(f) => assert_eq!(f.parameters.len(), 2),
            _ => panic!("fonction attendue"),
        }
    }

    #[test]
    fn parse_structures() {
        let source = r#"application "Données"
données {
    livre {
        titre : texte
        auteur : texte
        année : entier
    }
}
"#;
        let p = parse(source).unwrap();
        assert_eq!(p.items.len(), 1);
    }
}
