use std::fmt::Display;


struct TokenSpan {
    pub line: usize,
    pub start: usize,
    pub end: usize
}


impl TokenSpan {
    fn new(line: usize, start: usize, len: usize) -> Self {
        TokenSpan{line, start, end: start + len}
    }
}


#[derive(Debug)]
enum TokenKind {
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


struct Token {
    pub kind: TokenKind,
    pub span: TokenSpan,
    
}


fn words_with_pos(src: &str) -> impl Iterator<Item = (&str, usize, usize)> {
    src.lines().enumerate().flat_map(|(line_idx, line)| {
        let base = line.as_ptr() as usize;
        line.split_whitespace().map(move |word| {
            let col = word.as_ptr() as usize - base;
            (word, line_idx, col)
        })
    })
}


fn is_lex_int(word: &str) -> bool {
    !word.is_empty() && word.chars().all(|c| c.is_ascii_digit()) }


fn lex(src: &str) -> Vec<Token> {
    words_with_pos(src).map(|(word, line, col)| {
        match word {
            "if" => Token{kind: TokenKind::If, span: TokenSpan::new(line, col, word.len())},
            "then" => Token{kind: TokenKind::Then, span: TokenSpan::new(line, col, word.len())},
            "else" => Token{kind: TokenKind::Else, span: TokenSpan::new(line, col, word.len())},
            "true" => Token{kind: TokenKind::True, span: TokenSpan::new(line, col, word.len())},
            w if is_lex_int(w) => Token{kind: TokenKind::Int(w.parse().unwrap()), span: TokenSpan::new(line, col, word.len())},
            _ => Token{kind: TokenKind::LexError, span: TokenSpan::new(line, col, word.len())},
        } 
    }).collect()
}


fn main() {
    lex("if true then 1 else 2").iter().for_each(|t|{
        print!("{}, ", t.kind);
    });
}
