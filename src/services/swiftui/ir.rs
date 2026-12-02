//! Intermediate representation for a subset of SwiftUI views.

/// A colour expressed as RGBA in [0, 1].
#[derive(Debug, Clone, PartialEq)]
pub struct IrColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl IrColor {
    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }
    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self::rgba(r, g, b, 1.0)
    }
    
    /// Create an IrColor from a semantic color name, returning None if not semantic.
    /// Semantic colors are resolved at render time based on dark/light mode.
    pub fn from_semantic(name: &str) -> Option<SemanticColor> {
        match name {
            "primary" | "secondary" | "tertiary" | "quaternary" 
            | "tint" | "accentColor" | "accent"
            | "background" | "secondaryBackground" | "tertiaryBackground"
            | "groupedBackground" | "secondaryGroupedBackground" | "tertiaryGroupedBackground"
            | "separator" | "opaqueSeparator"
            | "label" | "secondaryLabel" | "tertiaryLabel" | "quaternaryLabel"
            | "placeholderText"
            | "systemBlue" | "systemGreen" | "systemIndigo" | "systemOrange"
            | "systemPink" | "systemPurple" | "systemRed" | "systemTeal" | "systemYellow"
            | "systemGray" | "systemGray2" | "systemGray3" | "systemGray4" | "systemGray5" | "systemGray6"
            => Some(SemanticColor(name.to_string())),
            _ => None,
        }
    }

    /// Named colours matching SwiftUI semantics in dark mode
    /// (Ncode runs in dark theme, so we keep them legible on a dark background.)
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "red"       => Some(Self::rgb(1.0, 0.27, 0.23)),
            "orange"    => Some(Self::rgb(1.0, 0.62, 0.04)),
            "yellow"    => Some(Self::rgb(1.0, 0.84, 0.04)),
            "green"     => Some(Self::rgb(0.19, 0.82, 0.35)),
            "mint"      => Some(Self::rgb(0.39, 0.90, 0.84)),
            "teal"      => Some(Self::rgb(0.19, 0.67, 0.78)),
            "cyan"      => Some(Self::rgb(0.39, 0.82, 1.0)),
            "blue"      => Some(Self::rgb(0.04, 0.52, 1.0)),
            "indigo"    => Some(Self::rgb(0.37, 0.36, 0.90)),
            "purple"    => Some(Self::rgb(0.75, 0.35, 0.95)),
            "pink"      => Some(Self::rgb(1.0, 0.18, 0.33)),
            "brown"     => Some(Self::rgb(0.63, 0.52, 0.37)),
            "gray" | "grey" => Some(Self::rgb(0.56, 0.56, 0.58)),
            "white"     => Some(Self::rgb(1.0, 1.0, 1.0)),
            "black"     => Some(Self::rgb(0.0, 0.0, 0.0)),
            "clear"     => Some(Self::rgba(0.0, 0.0, 0.0, 0.0)),
            "primary"   => Some(Self::rgb(0.92, 0.92, 0.93)),
            "secondary" => Some(Self::rgb(0.56, 0.56, 0.58)),
            "tint"      => Some(Self::rgb(0.04, 0.52, 1.0)),  // iOS tint blue #0A84FF
            "accentColor" | "accent" => Some(Self::rgb(0.04, 0.52, 1.0)),
            _ => None,
        }
    }
}

/// Axis for stack layout direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    Horizontal,
    Vertical,
}

impl Axis {
    pub fn is_horizontal(&self) -> bool { matches!(self, Axis::Horizontal) }
    pub fn is_vertical(&self) -> bool { matches!(self, Axis::Vertical) }
}

/// A semantic color that gets resolved at render time based on dark/light mode.
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticColor(pub String);

impl SemanticColor {
    /// Resolve the semantic color to a concrete IrColor based on dark/light mode.
    pub fn resolve(&self, dark: bool) -> IrColor {
        // iOS semantic color values (approximate)
        match self.0.as_str() {
            // Text colors
            "primary" | "label" => {
                if dark { IrColor::rgb(1.0, 1.0, 1.0) } else { IrColor::rgb(0.0, 0.0, 0.0) }
            }
            "secondary" | "secondaryLabel" => {
                if dark { IrColor::rgb(0.68, 0.68, 0.70) } else { IrColor::rgb(0.45, 0.45, 0.48) }
            }
            "tertiary" | "tertiaryLabel" => {
                if dark { IrColor::rgb(0.48, 0.48, 0.50) } else { IrColor::rgb(0.58, 0.58, 0.60) }
            }
            "quaternary" | "quaternaryLabel" => {
                if dark { IrColor::rgb(0.36, 0.36, 0.38) } else { IrColor::rgb(0.70, 0.70, 0.72) }
            }
            "placeholderText" => {
                if dark { IrColor::rgb(0.48, 0.48, 0.50) } else { IrColor::rgb(0.58, 0.58, 0.60) }
            }
            // Tint/accent
            "tint" | "accentColor" | "accent" => {
                IrColor::rgb(0.04, 0.52, 1.0)  // iOS blue #0A84FF - same in both modes
            }
            // Background colors
            "background" | "groupedBackground" => {
                if dark { IrColor::rgb(0.0, 0.0, 0.0) } else { IrColor::rgb(0.95, 0.95, 0.97) }
            }
            "secondaryBackground" | "secondaryGroupedBackground" => {
                if dark { IrColor::rgb(0.11, 0.11, 0.12) } else { IrColor::rgb(1.0, 1.0, 1.0) }
            }
            "tertiaryBackground" | "tertiaryGroupedBackground" => {
                if dark { IrColor::rgb(0.17, 0.17, 0.18) } else { IrColor::rgb(0.90, 0.90, 0.92) }
            }
            // Separator
            "separator" => {
                if dark { IrColor::rgba(0.33, 0.33, 0.35, 0.6) } else { IrColor::rgba(0.60, 0.60, 0.62, 0.6) }
            }
            "opaqueSeparator" => {
                if dark { IrColor::rgb(0.33, 0.33, 0.35) } else { IrColor::rgb(0.78, 0.78, 0.80) }
            }
            // System colors (same in both modes for brand colors)
            "systemBlue" => IrColor::rgb(0.04, 0.52, 1.0),
            "systemGreen" => IrColor::rgb(0.20, 0.78, 0.35),
            "systemIndigo" => IrColor::rgb(0.35, 0.34, 0.84),
            "systemOrange" => IrColor::rgb(1.0, 0.58, 0.0),
            "systemPink" => IrColor::rgb(1.0, 0.18, 0.33),
            "systemPurple" => IrColor::rgb(0.69, 0.32, 0.87),
            "systemRed" => IrColor::rgb(1.0, 0.23, 0.19),
            "systemTeal" => IrColor::rgb(0.19, 0.67, 0.78),
            "systemYellow" => IrColor::rgb(1.0, 0.80, 0.0),
            "systemGray" => IrColor::rgb(0.56, 0.56, 0.58),
            "systemGray2" => IrColor::rgb(0.68, 0.68, 0.70),
            "systemGray3" => IrColor::rgb(0.60, 0.60, 0.62),
            "systemGray4" => IrColor::rgb(0.58, 0.58, 0.60),
            "systemGray5" => IrColor::rgb(0.48, 0.48, 0.50),
            "systemGray6" => IrColor::rgb(0.44, 0.44, 0.46),
            _ => IrColor::rgb(0.5, 0.5, 0.5), // fallback
        }
    }

    /// Create a SemanticColor from a name, if it's a known semantic color.
    pub fn from_name(name: &str) -> Option<Self> {
        if is_semantic_color(name) {
            Some(SemanticColor(name.to_string()))
        } else {
            None
        }
    }
}

/// Check if a name corresponds to a semantic color.
pub fn is_semantic_color(name: &str) -> bool {
    matches!(name,
        "primary" | "secondary" | "tertiary" | "quaternary"
        | "label" | "secondaryLabel" | "tertiaryLabel" | "quaternaryLabel"
        | "placeholderText"
        | "tint" | "accentColor" | "accent"
        | "background" | "groupedBackground"
        | "secondaryBackground" | "secondaryGroupedBackground"
        | "tertiaryBackground" | "tertiaryGroupedBackground"
        | "separator" | "opaqueSeparator"
        | "systemBlue" | "systemGreen" | "systemIndigo" | "systemOrange"
        | "systemPink" | "systemPurple" | "systemRed" | "systemTeal" | "systemYellow"
        | "systemGray" | "systemGray2" | "systemGray3" | "systemGray4" | "systemGray5" | "systemGray6"
    )
}

/// Font styles supported by the renderer.
#[derive(Debug, Clone, PartialEq)]
pub enum IrFont {
    LargeTitle,
    Title,
    Title2,
    Title3,
    Headline,
    Subheadline,
    Body,
    Callout,
    Caption,
    Caption2,
    Footnote,
    System { size: f32, weight: IrWeight },
}

impl IrFont {
    pub fn size(&self) -> f32 {
        match self {
            Self::LargeTitle       => 34.0,
            Self::Title            => 28.0,
            Self::Title2           => 22.0,
            Self::Title3           => 20.0,
            Self::Headline         => 17.0,
            Self::Subheadline      => 15.0,
            Self::Body             => 17.0,
            Self::Callout          => 16.0,
            Self::Caption          => 12.0,
            Self::Caption2         => 11.0,
            Self::Footnote         => 13.0,
            Self::System { size, .. } => *size,
        }
    }
    pub fn weight(&self) -> IrWeight {
        match self {
            Self::Headline => IrWeight::Semibold,
            Self::System { weight, .. } => weight.clone(),
            _ => IrWeight::Regular,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum IrWeight {
    Ultralight,
    Thin,
    Light,
    Regular,
    Medium,
    Semibold,
    Bold,
    Heavy,
    Black,
}

/// Alignment for stacks and text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum IrAlign {
    Leading,
    Center,
    Trailing,
    Top,
    Bottom,
}

impl Default for IrAlign {
    fn default() -> Self { Self::Center }
}

/// Padding specification — four sides, each optional.
#[derive(Debug, Clone, Default)]
pub struct IrPadding {
    pub top: Option<f32>,
    pub bottom: Option<f32>,
    pub leading: Option<f32>,
    pub trailing: Option<f32>,
}

impl IrPadding {
    pub fn uniform(v: f32) -> Self {
        Self { top: Some(v), bottom: Some(v), leading: Some(v), trailing: Some(v) }
    }
    pub fn zero() -> Self { Self::uniform(0.0) }
    /// Resolve to a single f32 (average of set sides, or default 16).
    pub fn all_or(&self, default: f32) -> f32 {
        let sides: Vec<f32> = [self.top, self.bottom, self.leading, self.trailing]
            .iter().flatten().copied().collect();
        if sides.is_empty() { default } else { sides.iter().sum::<f32>() / sides.len() as f32 }
    }
}

/// A view modifier applied to a node.
#[derive(Debug, Clone)]
pub enum Modifier {
    Padding(IrPadding),
    ForegroundColor(ForegroundColorValue),
    Background(IrColor),
    Font(IrFont),
    FontWeight(IrWeight),
    Bold,
    Italic,
    Frame { width: Option<f32>, height: Option<f32>, max_width_infinity: bool, max_height_infinity: bool },
    CornerRadius(f32),
    Opacity(f32),
    MultilineTextAlignment(IrAlign),
    NavigationTitle(String),
    ClipShape,              // simplification: just clip
    ImageScale(String),
    AspectRatio(Option<f32>),
    // New modifiers for Phase 1
    Fill(IrColor),
    Overlay(Box<ViewNode>),
    Shadow { color: IrColor, radius: f32, x: f32, y: f32 },
    Stroke { color: IrColor, line_width: f32 },
    Unknown(String),        // preserves name, renders nothing
}

/// A foreground color value that can be either a concrete color or a semantic color
/// that gets resolved at render time based on dark/light mode.
#[derive(Debug, Clone, PartialEq)]
pub enum ForegroundColorValue {
    Concrete(IrColor),
    Semantic(SemanticColor),
}

impl ForegroundColorValue {
    /// Resolve to a concrete IrColor based on dark/light mode.
    pub fn resolve(&self, dark: bool) -> IrColor {
        match self {
            ForegroundColorValue::Concrete(c) => c.clone(),
            ForegroundColorValue::Semantic(s) => s.resolve(dark),
        }
    }
}

/// A simple value: literal or reference to a variable.
#[derive(Debug, Clone, PartialEq)]
pub enum IrValue {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Color(IrColor),
    Enum(String, String),   // .caseName   ->  ("TypeName"?, "caseName")
    Nil,
}

impl IrValue {
    pub fn as_str(&self) -> Option<&str> {
        if let Self::Str(s) = self { Some(s) } else { None }
    }
    pub fn as_f32(&self) -> Option<f32> {
        match self {
            Self::Int(n)   => Some(*n as f32),
            Self::Float(f) => Some(*f as f32),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        if let Self::Bool(b) = self { Some(*b) } else { None }
    }
}

/// The kind of a view node, carrying its primary arguments.
#[derive(Debug, Clone)]
pub enum ViewKind {
    // Containers
    VStack    { alignment: IrAlign, spacing: Option<f32> },
    HStack    { alignment: IrAlign, spacing: Option<f32> },
    ZStack    { alignment: IrAlign },
    ScrollView,
    List,
    Form,
    Section   { header: Option<String>, footer: Option<String> },
    Group,
    NavigationStack { title: Option<String> },
    NavigationView  { title: Option<String> },
    TabView,
    LazyVGrid { columns: Vec<GridItem> },  // Phase 1: LazyVGrid support
    Spacer    { min_length: Option<f32> },
    Divider,
    ForEach   { count: usize },      // simplified: just repeat children count times
    // Content
    Text      { content: String },
    Image     { system_name: String },
    Button    { label: String },
    TextField { label: String, placeholder: String, key: String },
    Toggle    { label: String, value: bool, key: String },
    Label     { title: String, system_image: String },
    ProgressView { value: Option<f32>, label: Option<String> },
    // Color view (Phase 1: Color.x / Color.x.opacity(n))
    Color     { color: IrColor },
    // Shapes
    Circle,
    Rectangle,
    RoundedRectangle { corner_radius: f32 },
    Capsule,
    // Conditional
    IfElse    { condition: bool },
    // Fallback for unrecognised views
    Unsupported { name: String },
}

/// Grid item for LazyVGrid
#[derive(Debug, Clone)]
pub struct GridItem {
    pub flexible: bool,
    pub min_size: Option<f32>,
    pub max_size: Option<f32>,
}

/// A single node in the view tree.
#[derive(Debug, Clone)]
pub struct ViewNode {
    pub kind: ViewKind,
    pub modifiers: Vec<Modifier>,
    pub children: Vec<ViewNode>,
}

impl ViewNode {
    pub fn new(kind: ViewKind) -> Self {
        Self { kind, modifiers: Vec::new(), children: Vec::new() }
    }
    pub fn unsupported(name: impl Into<String>) -> Self {
        Self::new(ViewKind::Unsupported { name: name.into() })
    }
}

/// Result returned by the parser.
#[derive(Debug, Clone)]
pub struct ParseResult {
    /// The root view node (may be `Unsupported` if parsing failed completely).
    pub root: ViewNode,
    /// Non-fatal diagnostic messages collected during parsing.
    pub diagnostics: Vec<String>,
    /// Whether any error was recovered from.
    pub had_error: bool,
}

impl ParseResult {
    pub fn empty() -> Self {
        Self {
            root: ViewNode::unsupported("(empty)"),
            diagnostics: Vec::new(),
            had_error: false,
        }
    }
    pub fn error(msg: impl Into<String>) -> Self {
        Self {
            root: ViewNode::unsupported("(parse error)"),
            diagnostics: vec![msg.into()],
            had_error: true,
        }
    }
}
