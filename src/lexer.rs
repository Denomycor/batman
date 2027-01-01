use std::iter::Peekable;
use crate::token::{Token, TokenKind, TokenSpan};

const MIN_SIZE: usize = 30;

struct TokenReader {
    row: usize,
    col: usize,
    acc: String,
}


fn make_cursor(src: &str) -> impl Iterator<Item = (char, usize, usize)> {
    let mut col: usize = 0;
    let mut row: usize = 0;
    src.chars().map( move |c| {
        let pos = (row, col);
        if c == '\n' {
            col = 0;
            row += 1;
        }
        (c, pos.0, pos.1)
    })
}


pub fn lex(src: &str) -> Vec<Token> {
    let mut reader = TokenReader{row: 0, col: 0, acc: String::with_capacity(MIN_SIZE)};
    let mut tokens = Vec::<Token>::new();

    let mut cursor = make_cursor(src).peekable();

    loop {
        if reader.acc.len() == 0 {
        // No current token
            let (c, row, col) = match cursor.next() {
                Some(v) => v,
                None => break,
            };
            reader.col = col;
            reader.row = row;
            match c {
                c if c.is_whitespace() => continue,
                c if c.is_ascii_alphabetic() || c == '_' => {
                    reader.acc.push(c);
                    lex_word(&mut reader, &mut tokens, &mut cursor);
                }
                c if c.is_ascii_digit() => {
                    reader.acc.push(c);
                    lex_number(&mut reader, &mut tokens, &mut cursor);
                }
                c if c.is_ascii_punctuation() => {
                    reader.acc.push(c);
                    lex_symbol(&mut reader, &mut tokens, &mut cursor);
                }
                _ => panic!("Invalid Starting token")
            }
        }
    }
    tokens
}


fn yeild_token(kind: TokenKind, reader: &mut TokenReader, tokens: &mut Vec<Token>) {
    let token = Token{kind, span: TokenSpan::new(reader.row, reader.col, reader.acc.len())};
    reader.acc.clear();
    tokens.push(token);
}


fn get_word_token_kind(word: &str) -> TokenKind {
    match word {
        "if" => TokenKind::If,
        "then" => TokenKind::Then,
        "else" => TokenKind::Else,
        "true" => TokenKind::True,
        _ => TokenKind::Id(String::from(word)),
    }
}


fn lex_word<T>(reader: &mut TokenReader, tokens: &mut Vec<Token>, cursor: &mut Peekable<T>) 
    where
        T: Iterator<Item = (char, usize, usize)>,
{
    loop {
        let (c, _, _) = match cursor.peek() {
            None => break,
            Some(v) => v,
        };
        if c.is_ascii_alphanumeric() || *c == '_' {
            let (c,_,_) = cursor.next().expect("Peeked char does not exist");
            reader.acc.push(c);
        }else{ 
            break 
        }
    }

    let kind = get_word_token_kind(&reader.acc);
    yeild_token(kind, reader, tokens);
}


fn get_symbol_token_kind(symbol: &str) -> TokenKind {
    match symbol {
        "+" => TokenKind::Add,
        _ => TokenKind::LexError(String::from(symbol)),
    }
}


fn lex_symbol<T>(reader: &mut TokenReader, tokens: &mut Vec<Token>, cursor: &mut Peekable<T>) 
    where
        T: Iterator<Item = (char, usize, usize)>,
{
    // Lexer Assumption!, there symbol where its init is not also parseable (ie: +=, +) this avoid
    // orphan error recovery (ei. imagine lexing for the valid tokens 123 456 the sequence 12456)
    loop {
        let (c, _, _) = match cursor.peek() {
            None => break,
            Some(v) => v,
        };
        if c.is_whitespace() {
            break;
        }else{
            reader.acc.push(*c);
            if get_symbol_token_kind(&reader.acc).is_valid() {
                cursor.next().expect("Peeked char does not exist");
            }else{
                reader.acc.pop();
                break;
            }
        }
    }

    let kind = get_symbol_token_kind(&reader.acc);
    yeild_token(kind, reader, tokens);
}


fn get_number_token_kind(number: &str) -> TokenKind {
    match number {
        w if w.chars().all(|c|c.is_ascii_digit()) => TokenKind::Int(number.parse().expect("Couldn't parse integer")),
        _ => TokenKind::LexError(String::from(number)),
    }
}


fn lex_number<T>(reader: &mut TokenReader, tokens: &mut Vec<Token>, cursor: &mut Peekable<T>) 
    where
        T: Iterator<Item = (char, usize, usize)>,
{
    loop {
        let (c, _, _) = match cursor.peek() {
            None => break,
            Some(v) => v,
        };
        if c.is_ascii_digit() {
            let (c,_,_) = cursor.next().expect("Peeked char does not exist");
            reader.acc.push(c);
        }else{ 
            break 
        }
    }

    let kind = get_number_token_kind(&reader.acc);
    yeild_token(kind, reader, tokens);
}

