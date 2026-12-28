use std::fmt::Display;


pub struct TokenSpan {
    pub line: usize,
    pub start: usize,
    pub end: usize
}


impl TokenSpan {
    pub fn new(line: usize, start: usize, len: usize) -> Self {
        TokenSpan{line, start, end: start + len}
    }
}


#[derive(Debug)]
pub enum TokenKind {
    If,
    True,
    Then,
    Int(i32),
    Else,
    LexError,
}


impl Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenKind::If => f.write_str("If"),
            TokenKind::True => f.write_str("True"),
            TokenKind::Then => f.write_str("Then"),
            TokenKind::Int(v) => write!(f, "Int({})", v),
            TokenKind::Else => f.write_str("Else"),
            TokenKind::LexError => f.write_str("Error"),
        }
    }
}


pub struct Token {
    pub kind: TokenKind,
    pub span: TokenSpan,
    
}
