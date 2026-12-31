//! The token catalog and listing (feature 003, US7): what every built-in token is for, and an
//! enumerable view of a theme stack's tokens for agents.

use schemars::JsonSchema;
use serde::Serialize;

use crate::Loaded;
use crate::model::theme::Scalar;
use crate::theme::tokens;

/// The palette hues, in presentation order.
pub const HUES: &[&str] = &["gray", "blue", "indigo", "violet", "green", "amber", "rose"];

const FIXED: &[(&str, &str)] = &[
    ("color.canvas", "Background of the whole diagram."),
    (
        "color.text",
        "Default text color on the canvas and on containers.",
    ),
    (
        "color.text-muted",
        "Quiet text such as connector labels and captions.",
    ),
    ("color.line", "Connector line color."),
    (
        "color.leader",
        "Callout lead-line color; quieter than connectors.",
    ),
    (
        "color.container.fill",
        "Fill of containers (groups, cards, panels, lanes).",
    ),
    ("color.container.line", "Subtle outline of containers."),
    ("space.1", "Smallest spacing step."),
    ("space.2", "Small spacing step."),
    (
        "space.3",
        "Medium spacing step: padding inside boxes and slot bands.",
    ),
    (
        "space.4",
        "Large spacing step: padding and gap inside containers.",
    ),
    ("space.5", "Largest spacing step."),
    ("radius.box", "Corner radius of boxes."),
    ("radius.container", "Corner radius of containers."),
    (
        "radius.pill",
        "Corner radius of a badge: larger than half its height, so the ends are fully round.",
    ),
    (
        "radius.connector",
        "Radius of rounded connector bends (`route.radius`).",
    ),
    ("stroke.hairline", "Thinnest line: container outlines."),
    ("stroke.line", "Connector line width."),
    ("font.base", "Default font family."),
    ("font.sm", "Small text size."),
    ("font.md", "Body text size."),
    ("font.lg", "Large text size."),
    ("marker.md", "Connector end-marker size."),
    (
        "marker.leader",
        "Size of the marker at the target of a callout's lead-line.",
    ),
    ("jump.md", "Line-jump (hop) size."),
    (
        "size.box.width",
        "Width of a box that has no `size`: a length, or `fit` for the text width.",
    ),
    (
        "size.box.height",
        "Height of a box that has no `size`: a length, or `fit` for the text height.",
    ),
    (
        "size.callout.max-width",
        "Width above which callout text wraps: the default `max-width` style of callouts.",
    ),
    (
        "size.table.max-width",
        "Width above which the columns of a table or entity wrap: the default `max-width` style.",
    ),
];

/// Every built-in token with its purpose, sorted by name.
#[must_use]
pub fn token_catalog() -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = FIXED
        .iter()
        .map(|(n, p)| ((*n).to_string(), (*p).to_string()))
        .collect();
    for hue in HUES {
        out.push((
            format!("color.fill.{hue}"),
            format!("Fill of the {hue} hue; the neutral hue is the default box fill."),
        ));
        out.push((
            format!("color.ink.{hue}"),
            format!("Text color for use on the {hue} fill."),
        ));
    }
    out.sort();
    out
}

/// What kind of value a token holds, from its namespace and value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum TokenKind {
    /// A color.
    Color,
    /// A length in diagram units.
    Length,
    /// A size: a length in diagram units, or `fit` (default box size).
    Size,
    /// A plain number (font sizes).
    Number,
    /// Text (font families, slot content).
    Text,
}

/// One token of a theme stack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct TokenInfo {
    /// The token name without `$`, such as `color.fill.blue`.
    pub name: String,
    /// What kind of value it holds.
    pub kind: TokenKind,
    /// The final value, with references followed.
    pub value: Scalar,
    /// The token it was written as, when it is a reference to another token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// What the token is for; absent for tokens the authors of a diagram or custom theme define.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    /// The theme that defined it (`boxscape/default@1`, `./acme.theme.yaml`) or `diagram`.
    pub origin: String,
}

fn kind_of(name: &str, value: &Scalar) -> TokenKind {
    match name.split_once('.').map_or("", |(ns, _)| ns) {
        "color" => TokenKind::Color,
        "space" | "stroke" | "radius" | "marker" | "jump" => TokenKind::Length,
        "size" => TokenKind::Size,
        _ => match value {
            Scalar::Number(_) => TokenKind::Number,
            _ => TokenKind::Text,
        },
    }
}

/// The theme reference inside an origin path such as `theme[boxscape/vivid@1].tokens.color.line`.
fn origin_of(path: &str) -> String {
    path.strip_prefix("theme[")
        .and_then(|rest| rest.split_once(']'))
        .map_or_else(|| "diagram".to_string(), |(r, _)| r.to_string())
}

/// Every token of the loaded diagram's theme stack (the implicit default theme, the listed themes,
/// then the diagram's own `tokens:`), sorted by name, with kind, final value, purpose and origin.
#[must_use]
pub fn token_listing(loaded: &Loaded) -> Vec<TokenInfo> {
    let purposes = token_catalog();
    loaded
        .themes
        .tokens
        .iter()
        .filter_map(|(name, written)| {
            let value = tokens::resolve(&loaded.themes.tokens, name)?.clone();
            let origin = loaded
                .themes
                .token_origin
                .get(name)
                .map_or_else(|| "diagram".to_string(), |p| origin_of(p));
            let purpose = purposes
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, p)| p.clone());
            Some(TokenInfo {
                kind: kind_of(name, &value),
                value,
                source: tokens::reference(written).map(String::from),
                purpose,
                origin,
                name: name.clone(),
            })
        })
        .collect()
}

/// The version of the token listing format.
pub const LISTING_VERSION: &str = "1";

fn listing_version() -> &'static str {
    LISTING_VERSION
}

/// The serialisable token listing: what a frontend returns to an agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct TokenListing {
    /// Listing format version, `"1"`.
    #[serde(default = "listing_version")]
    pub schema_version: &'static str,
    /// Every token, sorted by name.
    pub tokens: Vec<TokenInfo>,
}

impl TokenListing {
    /// The listing for a loaded diagram's theme stack.
    #[must_use]
    pub fn of(loaded: &Loaded) -> Self {
        Self {
            schema_version: LISTING_VERSION,
            tokens: token_listing(loaded),
        }
    }
}
