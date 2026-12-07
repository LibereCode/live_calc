//! Replaces old `parse.rs`
//!
//! This module turns `&str` into `Token`(s)
//! `Token` is a parsed, math-related part of an equation.

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
/// Named after **sign** instead of **operator**, because of: _See_ `enum parse::Op`
pub enum Token {
    Num(f64),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    // new
    Bang,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Num(n) => write!(f, "{n}"),
            Token::Plus => write!(f, " + "),
            Token::Minus => write!(f, " - "),
            Token::Star => write!(f, " * "),
            Token::Slash => write!(f, " / "),
            Token::Caret => write!(f, "^"),
            Token::LParen => write!(f, " ("),
            Token::RParen => write!(f, ") "),
            Token::Bang => write!(f, "!"),
        }
    }
}

pub trait TokensToString {
    fn to_string(&self) -> String;
}

impl TokensToString for Vec<Token> {
    fn to_string(&self) -> String {
        let mut msg = String::new();
        for tok in self {
            msg.push_str(&tok.to_string());
        }
        msg
    }
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    // (character, position)
    UnexpectedChar(char, usize),
    InvalidNumber(String),
    // (token, position)
    UnexpectedToken(String, usize),
    UnexpectedEnd,
    DivisionByZero,
    NonFinite,
    // new
    BadFactorial(String),
    // (number, result)
    TooBigFactorial(usize, String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::UnexpectedChar(c, i) => {
                write!(f, "unexpected character '{c}' at position {i}")
            }
            ParseError::InvalidNumber(s) => write!(f, "invalid number '{s}'"),
            ParseError::UnexpectedToken(t, i) => {
                write!(f, "unexpected token {t} at position {i}")
            }
            ParseError::UnexpectedEnd => write!(f, "unexpected end of input"),
            ParseError::DivisionByZero => write!(f, "division by zero"),
            ParseError::NonFinite => {
                write!(f, "result is not a finite number (overflow or undefined)")
            }
            // new
            ParseError::BadFactorial(s) => {
                write!(f, "bad factorial with number '{s}'")
            }
            ParseError::TooBigFactorial(i, s) => {
                write!(f, "attempted too big factorial '{i}', ({i} - 1)! = {s}")
            }
        }
    }
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, ParseError> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        match c {
            '+' => tokens.push(Token::Plus),
            '-' => tokens.push(Token::Minus),
            '*' => tokens.push(Token::Star),
            '/' => tokens.push(Token::Slash),
            '^' => tokens.push(Token::Caret),
            '(' => tokens.push(Token::LParen),
            ')' => tokens.push(Token::RParen),
            '!' => tokens.push(Token::Bang),
            // Ignore whitespace
            ' ' | '\t' | '\n' => {}
            // Will do the whole number in one go.
            '0'..='9' | '.' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                let s: String = chars[start..i].iter().collect();
                let n = s
                    .parse::<f64>()
                    .map_err(|_| ParseError::InvalidNumber(s.clone()))?;
                tokens.push(Token::Num(n));
                i -= 1; // <- dumb fix
            }
            // Will stop parsing/loop
            c => return Err(ParseError::UnexpectedChar(c, i)),
        }
        i += 1;
    }

    Ok(tokens)
}
