//! Native syntax highlighter with dedicated Xcode Dark Swift tokenization
//! (supporting multiline `"""` strings, `\(interpolation)`, `$0` closures, `@attributes`, `#macros`)
//! and `iced_highlighter` fallback for other languages.

use iced::advanced::text::highlighter::Format;
use iced::advanced::text::Highlighter as TextHighlighter;
use iced::highlighter::{self, Highlighter as SyntectHighlighter, Theme as SyntectTheme};
use iced::{Color, Font};
use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub extension: String,
}

#[derive(Debug)]
pub enum Highlight {
    Swift(Color),
    Syntect(highlighter::Highlight),
}

pub fn to_format(highlight: &Highlight, _theme: &iced::Theme) -> Format<Font> {
    match highlight {
        Highlight::Swift(color) => Format {
            color: Some(*color),
            font: None,
        },
        Highlight::Syntect(h) => Format {
            color: h.color(),
            font: h.font(),
        },
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct SwiftLineState {
    in_block_comment: bool,
    in_multiline_string: bool,
}

pub struct NcodeHighlighter {
    is_swift: bool,
    syntect: Option<SyntectHighlighter>,
    line_states: Vec<SwiftLineState>,
    current_line: usize,
}

impl TextHighlighter for NcodeHighlighter {
    type Settings = Settings;
    type Highlight = Highlight;
    type Iterator<'a> = std::vec::IntoIter<(Range<usize>, Highlight)>;

    fn new(settings: &Self::Settings) -> Self {
        let is_swift = settings.extension.eq_ignore_ascii_case("swift");
        let syntect = if is_swift {
            None
        } else {
            Some(SyntectHighlighter::new(&highlighter::Settings {
                theme: SyntectTheme::SolarizedDark,
                token: settings.extension.clone(),
            }))
        };
        Self {
            is_swift,
            syntect,
            line_states: Vec::new(),
            current_line: 0,
        }
    }

    fn update(&mut self, new_settings: &Self::Settings) {
        self.is_swift = new_settings.extension.eq_ignore_ascii_case("swift");
        if self.is_swift {
            self.syntect = None;
        } else {
            let s = highlighter::Settings {
                theme: SyntectTheme::SolarizedDark,
                token: new_settings.extension.clone(),
            };
            if let Some(ref mut syn) = self.syntect {
                syn.update(&s);
            } else {
                self.syntect = Some(SyntectHighlighter::new(&s));
            }
        }
        self.line_states.clear();
        self.current_line = 0;
    }

    fn change_line(&mut self, line: usize) {
        self.current_line = line;
        self.line_states.truncate(line);
        if !self.is_swift
            && let Some(ref mut syn) = self.syntect
        {
            syn.change_line(line);
        }
    }

    fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
        if !self.is_swift
            && let Some(ref mut syn) = self.syntect
        {
            let spans: Vec<(Range<usize>, Highlight)> = syn
                .highlight_line(line)
                .map(|(r, h)| (r, Highlight::Syntect(h)))
                .collect();
            self.current_line += 1;
            return spans.into_iter();
        }

        let prev_state = self.line_states.last().copied().unwrap_or_default();
        let (spans, next_state) = tokenize_swift_line(line, prev_state);
        self.line_states.push(next_state);
        self.current_line += 1;
        spans.into_iter()
    }

    fn current_line(&self) -> usize {
        if self.is_swift {
            self.current_line
        } else if let Some(ref syn) = self.syntect {
            syn.current_line()
        } else {
            self.current_line
        }
    }
}

// Xcode Default (Dark) Palette
const XCODE_KEYWORD: Color = Color::from_rgb(252.0 / 255.0, 95.0 / 255.0, 163.0 / 255.0); // #FC5FA3
const XCODE_STRING: Color = Color::from_rgb(252.0 / 255.0, 106.0 / 255.0, 93.0 / 255.0);  // #FC6A5D
const XCODE_COMMENT: Color = Color::from_rgb(108.0 / 255.0, 121.0 / 255.0, 134.0 / 255.0); // #6C7986
const XCODE_NUMBER: Color = Color::from_rgb(208.0 / 255.0, 191.0 / 255.0, 105.0 / 255.0); // #D0BF69
const XCODE_TYPE: Color = Color::from_rgb(93.0 / 255.0, 216.0 / 255.0, 1.0);              // #5DD8FF
const XCODE_MEMBER: Color = Color::from_rgb(178.0 / 255.0, 129.0 / 255.0, 235.0 / 255.0); // #B281EB
const XCODE_DOLLAR: Color = Color::from_rgb(103.0 / 255.0, 183.0 / 255.0, 164.0 / 255.0); // #67B7A4
const XCODE_PLAIN: Color = Color::from_rgb(235.0 / 255.0, 235.0 / 255.0, 240.0 / 255.0);  // #EBEBF0

fn is_swift_keyword(word: &str) -> bool {
    matches!(
        word,
        "import" | "struct" | "class" | "enum" | "protocol" | "extension" | "typealias"
            | "associatedtype" | "func" | "var" | "let" | "init" | "deinit" | "subscript"
            | "public" | "private" | "internal" | "fileprivate" | "open" | "static" | "final"
            | "override" | "mutating" | "nonmutating" | "lazy" | "weak" | "unowned" | "inout"
            | "some" | "any" | "self" | "Self" | "super" | "true" | "false" | "nil"
            | "if" | "else" | "switch" | "case" | "default" | "break" | "continue" | "fallthrough"
            | "for" | "in" | "while" | "repeat" | "guard" | "defer" | "return" | "where"
            | "do" | "try" | "catch" | "throw" | "throws" | "rethrows" | "async" | "await"
            | "as" | "is" | "actor" | "nonisolated" | "isolated" | "consuming" | "borrowing"
            | "package" | "macro"
    )
}

fn is_swift_builtin_type(word: &str) -> bool {
    matches!(
        word,
        "SwiftUI" | "Foundation" | "SwiftData" | "Combine" | "UIKit" | "AppKit"
            | "View" | "App" | "Scene" | "WindowGroup" | "VStack" | "HStack" | "ZStack"
            | "Text" | "Image" | "Button" | "List" | "ForEach" | "NavigationStack"
            | "NavigationView" | "ScrollView" | "Spacer" | "Color" | "Font" | "String"
            | "Int" | "Double" | "Float" | "Bool" | "Date" | "URL" | "Data" | "UUID"
            | "Array" | "Dictionary" | "Set" | "Optional" | "Result" | "Error" | "Never"
            | "Void" | "Any" | "AnyObject" | "Binding" | "State" | "Environment"
    )
}

fn tokenize_swift_line(
    line: &str,
    mut state: SwiftLineState,
) -> (Vec<(Range<usize>, Highlight)>, SwiftLineState) {
    let mut spans = Vec::new();
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    while i < len {
        if state.in_block_comment {
            let start = i;
            while i < len {
                if i + 1 < len && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    i += 2;
                    state.in_block_comment = false;
                    break;
                }
                i += 1;
            }
            spans.push((start..i, Highlight::Swift(XCODE_COMMENT)));
            continue;
        }

        if state.in_multiline_string {
            let start = i;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len && bytes[i + 1] == b'(' {
                    if i > start {
                        spans.push((start..i, Highlight::Swift(XCODE_STRING)));
                    }
                    let interp_end = scan_interpolation(bytes, i, &mut spans);
                    i = interp_end;
                    break;
                }
                if i + 2 < len && bytes[i] == b'"' && bytes[i + 1] == b'"' && bytes[i + 2] == b'"' {
                    i += 3;
                    state.in_multiline_string = false;
                    spans.push((start..i, Highlight::Swift(XCODE_STRING)));
                    break;
                }
                i += 1;
            }
            if state.in_multiline_string && i == len && i > start {
                spans.push((start..i, Highlight::Swift(XCODE_STRING)));
            }
            continue;
        }

        // Line comment
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            spans.push((i..len, Highlight::Swift(XCODE_COMMENT)));
            break;
        }

        // Block comment start
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            let start = i;
            i += 2;
            state.in_block_comment = true;
            while i < len {
                if i + 1 < len && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    i += 2;
                    state.in_block_comment = false;
                    break;
                }
                i += 1;
            }
            spans.push((start..i, Highlight::Swift(XCODE_COMMENT)));
            continue;
        }

        // Multiline string start """
        if i + 2 < len && bytes[i] == b'"' && bytes[i + 1] == b'"' && bytes[i + 2] == b'"' {
            spans.push((i..i + 3, Highlight::Swift(XCODE_STRING)));
            i += 3;
            state.in_multiline_string = true;
            continue;
        }

        // Single-line string literal with \(interpolation)
        if bytes[i] == b'"' {
            let mut seg_start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    if bytes[i + 1] == b'(' {
                        if i > seg_start {
                            spans.push((seg_start..i, Highlight::Swift(XCODE_STRING)));
                        }
                        i = scan_interpolation(bytes, i, &mut spans);
                        seg_start = i;
                        continue;
                    }
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            if i > seg_start {
                spans.push((seg_start..i, Highlight::Swift(XCODE_STRING)));
            }
            continue;
        }

        // Closure shorthand $0, $1, ...
        if bytes[i] == b'$' && i + 1 < len && bytes[i + 1].is_ascii_digit() {
            let start = i;
            i += 1;
            while i < len && bytes[i].is_ascii_digit() {
                i += 1;
            }
            spans.push((start..i, Highlight::Swift(XCODE_DOLLAR)));
            continue;
        }

        // @Attribute or #Directive / #Macro
        if bytes[i] == b'@' || bytes[i] == b'#' {
            let start = i;
            i += 1;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            if i > start + 1 {
                spans.push((start..i, Highlight::Swift(XCODE_KEYWORD)));
            } else {
                spans.push((start..i, Highlight::Swift(XCODE_PLAIN)));
            }
            continue;
        }

        // Member access / modifier after '.'
        if bytes[i] == b'.' && i + 1 < len && (bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == b'_') {
            spans.push((i..i + 1, Highlight::Swift(XCODE_PLAIN)));
            i += 1;
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &line[start..i];
            let color = if word.chars().next().is_some_and(|c| c.is_uppercase()) {
                XCODE_TYPE
            } else {
                XCODE_MEMBER
            };
            spans.push((start..i, Highlight::Swift(color)));
            continue;
        }

        // Number literal
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'_') {
                i += 1;
            }
            spans.push((start..i, Highlight::Swift(XCODE_NUMBER)));
            continue;
        }

        // Identifier / Keyword / Type
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &line[start..i];
            let color = if is_swift_keyword(word) {
                XCODE_KEYWORD
            } else if is_swift_builtin_type(word) || word.chars().next().is_some_and(|c| c.is_uppercase()) {
                XCODE_TYPE
            } else if i < len && bytes[i] == b':' {
                XCODE_MEMBER
            } else {
                XCODE_PLAIN
            };
            spans.push((start..i, Highlight::Swift(color)));
            continue;
        }

        let start = i;
        let ch_len = line[i..].chars().next().map_or(1, char::len_utf8);
        i += ch_len;
        spans.push((start..i, Highlight::Swift(XCODE_PLAIN)));
    }

    (spans, state)
}

fn scan_interpolation(bytes: &[u8], backslash_idx: usize, spans: &mut Vec<(Range<usize>, Highlight)>) -> usize {
    let mut i = backslash_idx + 2; // skip "\("
    spans.push((backslash_idx..i, Highlight::Swift(XCODE_PLAIN)));
    let expr_start = i;
    let mut depth = 1usize;
    while i < bytes.len() && depth > 0 {
        if bytes[i] == b'(' {
            depth += 1;
        } else if bytes[i] == b')' {
            depth -= 1;
            if depth == 0 {
                if i > expr_start {
                    spans.push((expr_start..i, Highlight::Swift(XCODE_TYPE)));
                }
                spans.push((i..i + 1, Highlight::Swift(XCODE_PLAIN)));
                return i + 1;
            }
        }
        i += 1;
    }
    if i > expr_start {
        spans.push((expr_start..i, Highlight::Swift(XCODE_TYPE)));
    }
    i
}
