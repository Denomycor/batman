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
    Add,
    Else,
    Id(String),
    LexError(String),
}


impl TokenKind {
    pub fn is_valid(&self) -> bool {
        match self {
            TokenKind::LexError(_) => false,
            _ => true,
        }
    }
}


impl Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenKind::If => f.write_str("If"),
            TokenKind::True => f.write_str("True"),
            TokenKind::Then => f.write_str("Then"),
            TokenKind::Int(v) => write!(f, "Int({})", v),
            TokenKind::Else => f.write_str("Else"),
            TokenKind::LexError(v) => write!(f, "Error({})", v),
            TokenKind::Add => f.write_str("Add"),
            TokenKind::Id(v) => write!(f, "Id({})", v),
        }
    }
}


pub struct Token {
    pub kind: TokenKind,
    pub span: TokenSpan,
}

