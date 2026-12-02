//! Minimal Swift tokenizer.
//!
//! Goals: fast, panic-free, tolerates incomplete code.
//! Does NOT implement the full Swift grammar — only enough to let
//! the parser recognise view trees and modifiers.

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Literals
    Ident(String),       // identifiers and keywords
    StringLit(String),   // "hello" or "Hello \(name)"
    IntLit(i64),
    FloatLit(f64),
    BoolLit(bool),

    // Symbols
    LBrace,   // {
    RBrace,   // }
    LParen,   // (
    RParen,   // )
    LBracket, // [
    RBracket, // ]
    Colon,    // :
    Comma,    // ,
    Dot,      // .
    At,       // @
    Hash,     // #
    Lt,       // <
    Gt,       // >
    Eq,       // =
    Amp,      // &
    Bang,     // !
    Question, // ?
    Arrow,    // ->
    DotDotDot,// ...
    DotDotLt, // ..<
    Newline,
    // Catch-all for single characters we don't need to understand
    Other(char),
}

/// Tokenise a Swift source string.
/// Returns at most `max_tokens` tokens (protects against huge files).
pub fn tokenize(src: &str, max_tokens: usize) -> Vec<Token> {
    let mut tokens = Vec::with_capacity(src.len() / 4);
    let chars: Vec<char> = src.chars().collect();
    let len = chars.len();
    let mut i = 0;

    while i < len && tokens.len() < max_tokens {
        let c = chars[i];

        // ── Line comment ──────────────────────────────────────────────────
        if c == '/' && i + 1 < len && chars[i + 1] == '/' {
            while i < len && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }

        // ── Block comment ─────────────────────────────────────────────────
        if c == '/' && i + 1 < len && chars[i + 1] == '*' {
            i += 2;
            while i + 1 < len && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i += 2; // skip */
            continue;
        }

        // ── Whitespace / newlines ─────────────────────────────────────────
        if c == '\n' {
            tokens.push(Token::Newline);
            i += 1;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            continue;
        }

        // ── String literal ────────────────────────────────────────────────
        if c == '"' {
            i += 1;
            let mut s = String::new();
            let mut depth = 0i32; // tracks \( ... ) nesting
            while i < len {
                let ch = chars[i];
                if ch == '\\' && i + 1 < len {
                    let next = chars[i + 1];
                    if next == '"' {
                        s.push('"');
                        i += 2;
                    } else if next == '(' {
                        // string interpolation: collect until matching )
                        depth += 1;
                        s.push_str("\\(");
                        i += 2;
                        while i < len && depth > 0 {
                            if chars[i] == '(' { depth += 1; }
                            if chars[i] == ')' { depth -= 1; }
                            if depth > 0 { s.push(chars[i]); }
                            i += 1;
                        }
                        s.push(')');
                    } else {
                        s.push('\\');
                        s.push(next);
                        i += 2;
                    }
                } else if ch == '"' {
                    i += 1;
                    break;
                } else {
                    s.push(ch);
                    i += 1;
                }
            }
            tokens.push(Token::StringLit(s));
            continue;
        }

        // ── Numeric literal ───────────────────────────────────────────────
        if c.is_ascii_digit() || (c == '-' && i + 1 < len && chars[i + 1].is_ascii_digit()) {
            let neg = c == '-';
            if neg { i += 1; }
            let start = i;
            let mut is_float = false;
            while i < len {
                if chars[i].is_ascii_digit() || chars[i] == '_' {
                    i += 1;
                } else if chars[i] == '.'
                    && !is_float
                    && i + 1 < len
                    && chars[i + 1].is_ascii_digit()
                {
                    is_float = true;
                    i += 1;
                } else {
                    break;
                }
            }
            let raw: String = chars[start..i].iter().filter(|&&c| c != '_').collect();
            if is_float {
                let v: f64 = raw.parse().unwrap_or(0.0);
                tokens.push(Token::FloatLit(if neg { -v } else { v }));
            } else {
                let v: i64 = raw.parse().unwrap_or(0);
                tokens.push(Token::IntLit(if neg { -v } else { v }));
            }
            continue;
        }

        // ── Identifier / keyword ──────────────────────────────────────────
        if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < len && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let tok = match word.as_str() {
                "true" => Token::BoolLit(true),
                "false" => Token::BoolLit(false),
                _ => Token::Ident(word),
            };
            tokens.push(tok);
            continue;
        }

        // ── Two-character symbols ─────────────────────────────────────────
        if c == '-' && i + 1 < len && chars[i + 1] == '>' {
            tokens.push(Token::Arrow);
            i += 2;
            continue;
        }
        if c == '.' && i + 1 < len && chars[i + 1] == '.' {
            if i + 2 < len && chars[i + 2] == '<' {
                tokens.push(Token::DotDotLt);
                i += 3;
            } else {
                tokens.push(Token::DotDotDot);
                i += 2;
            }
            continue;
        }

        // ── Single-character symbols ──────────────────────────────────────
        let tok = match c {
            '{' => Token::LBrace,
            '}' => Token::RBrace,
            '(' => Token::LParen,
            ')' => Token::RParen,
            '[' => Token::LBracket,
            ']' => Token::RBracket,
            ':' => Token::Colon,
            ',' => Token::Comma,
            '.' => Token::Dot,
            '@' => Token::At,
            '#' => Token::Hash,
            '<' => Token::Lt,
            '>' => Token::Gt,
            '=' => Token::Eq,
            '&' => Token::Amp,
            '!' => Token::Bang,
            '?' => Token::Question,
            other => Token::Other(other),
        };
        tokens.push(tok);
        i += 1;
    }
    tokens
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_basic_view() {
        let src = r#"struct ContentView: View { var body: some View { Text("hi") } }"#;
        let toks = tokenize(src, 10_000);
        // Must contain the struct keyword
        assert!(toks.iter().any(|t| matches!(t, Token::Ident(s) if s == "struct")));
        // Must contain the string literal
        assert!(toks.iter().any(|t| matches!(t, Token::StringLit(s) if s == "hi")));
    }

    #[test]
    fn tokenizes_empty() {
        assert!(tokenize("", 10_000).is_empty());
    }

    #[test]
    fn tokenizes_bool_literals() {
        let toks = tokenize("true false", 100);
        assert_eq!(toks[0], Token::BoolLit(true));
        assert_eq!(toks[1], Token::BoolLit(false));
    }

    #[test]
    fn skips_line_comments() {
        let toks = tokenize("// comment\nfoo", 100);
        assert!(toks.iter().any(|t| matches!(t, Token::Ident(s) if s == "foo")));
        assert!(!toks.iter().any(|t| matches!(t, Token::Ident(s) if s == "comment")));
    }

    #[test]
    fn handles_string_interpolation() {
        let toks = tokenize(r#""Hello \(name)""#, 100);
        assert!(toks.iter().any(|t| matches!(t, Token::StringLit(s) if s.contains("\\("))));
    }

    #[test]
    fn tokenizes_v2_simple_foreach() {
        let src = std::fs::read_to_string("tests/fixtures/v2_simple.swift").unwrap();
        let toks = tokenize(&src, 10_000);
        // Find ForEach and print surrounding tokens
        for (i, t) in toks.iter().enumerate() {
            if matches!(t, Token::Ident(s) if s == "ForEach") {
                println!("ForEach at index {}: {:?}", i, &toks[i..i+20.min(toks.len()-i)]);
                break;
            }
        }
        // Also find "in" token
        for (i, t) in toks.iter().enumerate() {
            if matches!(t, Token::Ident(s) if s == "in") {
                println!("'in' at index {}: {:?}", i, &toks[i.saturating_sub(5)..i+10.min(toks.len()-i)]);
                break;
            }
        }
        // Print all tokens
        for (i, t) in toks.iter().enumerate() {
            println!("{}: {:?}", i, t);
        }
    }
}
