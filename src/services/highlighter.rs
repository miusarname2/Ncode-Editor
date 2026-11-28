//! Native syntax highlighter with dedicated Xcode Dark Swift tokenization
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

pub fn to_format(highlight: &Highlight, theme: &iced::Theme) -> Format<Font> {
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
    .tap_unused(theme)
}

trait TapUnused {
    fn tap_unused(self, _theme: &iced::Theme) -> Self;
}

impl TapUnused for Format<Font> {
    fn tap_unused(self, _theme: &iced::Theme) -> Self {
        self
    }
}

pub struct NcodeHighlighter {
    is_swift: bool,
    syntect: SyntectHighlighter,
    block_comment_lines: Vec<bool>,
    current_line: usize,
}

impl TextHighlighter for NcodeHighlighter {
    type Settings = Settings;
    type Highlight = Highlight;
    type Iterator<'a> = std::vec::IntoIter<(Range<usize>, Highlight)>;

    fn new(settings: &Self::Settings) -> Self {
        let is_swift = settings.extension.eq_ignore_ascii_case("swift");
        let syntect_settings = highlighter::Settings {
            theme: SyntectTheme::SolarizedDark,
            token: settings.extension.clone(),
        };
        Self {
            is_swift,
            syntect: SyntectHighlighter::new(&syntect_settings),
            block_comment_lines: Vec::new(),
            current_line: 0,
        }
    }

    fn update(&mut self, new_settings: &Self::Settings) {
        self.is_swift = new_settings.extension.eq_ignore_ascii_case("swift");
        self.syntect.update(&highlighter::Settings {
            theme: SyntectTheme::SolarizedDark,
            token: new_settings.extension.clone(),
        });
        self.block_comment_lines.clear();
        self.current_line = 0;
    }

    fn change_line(&mut self, line: usize) {
        self.current_line = line;
        self.block_comment_lines.truncate(line);
        if !self.is_swift {
            self.syntect.change_line(line);
        }
    }

    fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
        if !self.is_swift {
            let spans: Vec<(Range<usize>, Highlight)> = self
                .syntect
                .highlight_line(line)
                .map(|(r, h)| (r, Highlight::Syntect(h)))
                .collect();
            self.current_line += 1;
            return spans.into_iter();
        }

        let in_block = self.block_comment_lines.last().copied().unwrap_or(false);
        let (spans, ends_in_block) = tokenize_swift_line(line, in_block);
        self.block_comment_lines.push(ends_in_block);
        self.current_line += 1;
        spans.into_iter()
    }

    fn current_line(&self) -> usize {
        if self.is_swift {
            self.current_line
        } else {
            self.syntect.current_line()
        }
    }
}

// Xcode Default (Dark) Palette
const XCODE_KEYWORD: Color = Color::from_rgb(252.0 / 255.0, 95.0 / 255.0, 163.0 / 255.0); // #FC5FA3
const XCODE_STRING: Color = Color::from_rgb(252.0 / 255.0, 106.0 / 255.0, 93.0 / 255.0);  // #FC6A5D
const XCODE_COMMENT: Color = Color::from_rgb(108.0 / 255.0, 121.0 / 255.0, 134.0 / 255.0); // #6C7986
const XCODE_NUMBER: Color = Color::from_rgb(208.0 / 255.0, 191.0 / 255.0, 105.0 / 255.0); // #D0BF69
const XCODE_TYPE: Color = Color::from_rgb(93.0 / 255.0, 216.0 / 255.0, 1.0);    // #5DD8FF
const XCODE_MEMBER: Color = Color::from_rgb(178.0 / 255.0, 129.0 / 255.0, 235.0 / 255.0); // #B281EB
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
            | "Text" | "Image" | "Button" | "List" | "NavigationStack" | "NavigationView"
            | "ScrollView" | "Spacer" | "Color" | "Font" | "String" | "Int" | "Double"
            | "Float" | "Bool" | "Date" | "URL" | "Data" | "UUID" | "Array" | "Dictionary"
            | "Set" | "Optional" | "Result" | "Error" | "Never" | "Void" | "Any" | "AnyObject"
    )
}

fn tokenize_swift_line(line: &str, mut in_block_comment: bool) -> (Vec<(Range<usize>, Highlight)>, bool) {
    let mut spans = Vec::new();
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    while i < len {
        if in_block_comment {
            let start = i;
            while i < len {
                if i + 1 < len && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    i += 2;
                    in_block_comment = false;
                    break;
                }
                i += 1;
            }
            spans.push((start..i, Highlight::Swift(XCODE_COMMENT)));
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
            in_block_comment = true;
            while i < len {
                if i + 1 < len && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    i += 2;
                    in_block_comment = false;
                    break;
                }
                i += 1;
            }
            spans.push((start..i, Highlight::Swift(XCODE_COMMENT)));
            continue;
        }

        // String literal
        if bytes[i] == b'"' {
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            spans.push((start..i, Highlight::Swift(XCODE_STRING)));
            continue;
        }

        // @Attribute or #Directive (e.g., @main, @State, #Preview)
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

        // Member access / modifier after '.' (e.g. .imageScale, .large, .padding)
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
                // Parameter label like systemName:
                XCODE_MEMBER
            } else {
                XCODE_PLAIN
            };
            spans.push((start..i, Highlight::Swift(color)));
            continue;
        }

        // Whitespace or punctuation (advance by UTF-8 char boundary)
        let start = i;
        let ch_len = line[i..].chars().next().map_or(1, char::len_utf8);
        i += ch_len;
        spans.push((start..i, Highlight::Swift(XCODE_PLAIN)));
    }

    (spans, in_block_comment)
}
