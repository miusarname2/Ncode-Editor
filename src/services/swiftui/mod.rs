//! Approximate SwiftUI parser and renderer.
//!
//! Architecture:
//!   lexer  → tokens
//!   parser → ViewNode IR
//!   render → iced Element<Message>
//!
//! Everything runs in a background Task; the UI thread only sees
//! the finished `ParseResult`.

pub mod ir;
pub mod lexer;
pub mod parser;
pub mod render;
