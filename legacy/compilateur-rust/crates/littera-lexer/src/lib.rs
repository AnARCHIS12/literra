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
    Real(String),
    Dot,
    Comma,
    Semicolon,
    Colon,
    Newline,
    LeftBrace,
    RightBrace,
    LeftParen,
    RightParen,
    LeftBracket,
    RightBracket,
    Plus,
    Minus,
    Star,
    Slash,
    Equal,
    EqualEqual,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    pub message: String,
    pub span: Span,
}

pub fn lex(source: &str) -> Result<Vec<Token>, LexError> {
    let mut tokens = Vec::new();
    let bytes = source.as_bytes();
    let mut i = 0;
    let mut line = 1;
    let mut column = 1;

    while i < bytes.len() {
        let c = bytes[i] as char;
        if c == ' ' || c == '\t' || c == '\r' {
            i += 1; column += 1; continue;
        }
        if c == '\n' {
            tokens.push(Token { kind: TokenKind::Newline, span: Span { start:i,end:i+1,line,column }});
            i += 1; line += 1; column = 1; continue;
        }

        let start = i;
        let start_col = column;

        let simple = match c {
            '.' => Some(TokenKind::Dot),
            ',' => Some(TokenKind::Comma),
            ';' => Some(TokenKind::Semicolon),
            ':' => Some(TokenKind::Colon),
            '{' => Some(TokenKind::LeftBrace),
            '}' => Some(TokenKind::RightBrace),
            '(' => Some(TokenKind::LeftParen),
            ')' => Some(TokenKind::RightParen),
            '[' => Some(TokenKind::LeftBracket),
            ']' => Some(TokenKind::RightBracket),
            '+' => Some(TokenKind::Plus),
            '-' => Some(TokenKind::Minus),
            '*' => Some(TokenKind::Star),
            '/' => Some(TokenKind::Slash),
            _ => None,
        };
        if c == '=' || c == '!' || c == '<' || c == '>' {
            let kind = if i + 1 < bytes.len() && bytes[i + 1] as char == '=' {
                let k = match c { '=' => TokenKind::EqualEqual, '!' => TokenKind::NotEqual, '<' => TokenKind::LessEqual, '>' => TokenKind::GreaterEqual, _ => unreachable!() };
                i += 2; column += 2; k
            } else {
                let k = match c { '=' => TokenKind::Equal, '<' => TokenKind::Less, '>' => TokenKind::Greater, _ => return Err(LexError { message: "Opérateur « ! » inattendu.".into(), span: Span { start,end:i+1,line,column:start_col } }) };
                i += 1; column += 1; k
            };
            tokens.push(Token { kind, span: Span { start,end:i,line,column:start_col } });
            continue;
        }

        if let Some(kind) = simple {
            tokens.push(Token { kind, span: Span { start,end:i+1,line,column:start_col }});
            i += 1; column += 1; continue;
        }

        if c == '"' {
            i += 1; column += 1;
            let mut value = String::new();
            let mut closed = false;
            while i < bytes.len() {
                let ch = bytes[i] as char;
                if ch == '"' { i += 1; column += 1; closed = true; break; }
                if ch == '\\' && i + 1 < bytes.len() {
                    let next = bytes[i + 1] as char;
                    value.push(match next { 'n' => '\n', 'r' => '\r', 't' => '\t', '"' => '"', '\\' => '\\', other => other });
                    i += 2; column += 2;
                } else {
                    value.push(ch); i += 1; column += 1;
                }
            }
            if !closed {
                return Err(LexError { message: "La chaîne de caractères n'est pas fermée.".into(), span: Span { start,end:i,line,column:start_col }});
            }
            tokens.push(Token { kind: TokenKind::String(value), span: Span { start,end:i,line,column:start_col }});
            continue;
        }

        if c.is_ascii_digit() {
            let mut value = String::new();
            while i < bytes.len() && (bytes[i] as char).is_ascii_digit() {
                value.push(bytes[i] as char); i += 1; column += 1;
            }
            if i + 1 < bytes.len() && bytes[i] as char == '.' && (bytes[i + 1] as char).is_ascii_digit() {
                value.push('.');
                i += 1; column += 1;
                while i < bytes.len() && (bytes[i] as char).is_ascii_digit() {
                    value.push(bytes[i] as char); i += 1; column += 1;
                }
                tokens.push(Token { kind: TokenKind::Real(value), span: Span { start,end:i,line,column:start_col }});
            } else {
                let number = value.parse().unwrap();
                tokens.push(Token { kind: TokenKind::Integer(number), span: Span { start,end:i,line,column:start_col }});
            }
            continue;
        }

        if c.is_alphabetic() || c == '_' || (c as u32) >= 0x80 {
            let mut value = String::new();
            while i < bytes.len() {
                let ch = source[i..].chars().next().unwrap();
                if !(ch.is_alphanumeric() || ch == '_' || ch == '-' || ch == '\'' || ch == '’' || (ch as u32) >= 0x80) { break; }
                value.push(ch);
                i += ch.len_utf8(); column += 1;
            }
            tokens.push(Token { kind: TokenKind::Word(value), span: Span { start,end:i,line,column:start_col }});
            continue;
        }

        return Err(LexError { message: format!("Caractère inattendu : {c}"), span: Span { start,end:i+1,line,column:start_col }});
    }
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lex_french_program() {
        let tokens = lex("application \"Bonjour\"\nLorsque l’application commence,\nelle affiche \"Salut\".").unwrap();
        assert!(tokens.iter().any(|t| matches!(&t.kind, TokenKind::String(v) if v == "Bonjour")));
    }
}