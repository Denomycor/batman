use crate::token::{Token, TokenKind, TokenSpan};


fn words_with_pos(src: &str) -> impl Iterator<Item = (&str, usize, usize)> {
    src.lines().enumerate().flat_map(|(line_idx, line)| {
        let base = line.as_ptr() as usize;
        line.split_whitespace().map(move |word| {
            let col = word.as_ptr() as usize - base;
            (word, line_idx, col)
        })
    })
}


fn is_int(word: &str) -> bool {
    !word.is_empty() && word.chars().all(|c| c.is_ascii_digit()) 
}


pub fn lex(src: &str) -> Vec<Token> {
    words_with_pos(src).map(|(word, line, col)| {
        match word {
            "if" => Token{kind: TokenKind::If, span: TokenSpan::new(line, col, word.len())},
            "then" => Token{kind: TokenKind::Then, span: TokenSpan::new(line, col, word.len())},
            "else" => Token{kind: TokenKind::Else, span: TokenSpan::new(line, col, word.len())},
            "true" => Token{kind: TokenKind::True, span: TokenSpan::new(line, col, word.len())},
            w if is_int(w) => Token{kind: TokenKind::Int(w.parse().unwrap()), span: TokenSpan::new(line, col, word.len())},
            _ => Token{kind: TokenKind::LexError, span: TokenSpan::new(line, col, word.len())},
        } 
    }).collect()
}
