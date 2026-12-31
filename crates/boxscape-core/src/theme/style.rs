//! The style property vocabulary and value checks (contracts/theme-rules.md).

use crate::diag::{Diagnostic, code, nearest};
use crate::model::theme::Scalar;
use crate::theme::tokens;

/// What kind of value a property takes.
#[derive(Debug, Clone, Copy)]
enum Kind {
    Color,
    /// A length (number of diagram units) that must be at least zero.
    Length,
    /// A length that must be greater than zero.
    PositiveLength,
    Unit,
    Positive,
    Weight,
    Family,
    /// A name: any non-empty text.
    Name,
    /// The characters a line may break after.
    Chars,
    /// A width limit: a positive length or a `$size.*` token.
    Limit,
    /// `fit`, `fill` or a positive length.
    ColumnWidth,
    /// A whole number from 0, or `none`.
    Priority,
    Edges,
    Enum(&'static [&'static str]),
}

const PROPERTIES: &[(&str, Kind)] = &[
    ("align", Kind::Enum(&["start", "center", "end", "stretch"])),
    ("callout.bar", Kind::Length),
    ("callout.bar.color", Kind::Color),
    ("callout.gap", Kind::PositiveLength),
    (
        "callout.side",
        Kind::Enum(&["right", "left", "top", "bottom"]),
    ),
    ("cardinality.notation", Kind::Enum(&["crowfoot", "uml"])),
    ("column.width", Kind::ColumnWidth),
    ("fill", Kind::Color),
    ("font.family", Kind::Family),
    ("font.size", Kind::PositiveLength),
    ("font.weight", Kind::Weight),
    ("gap", Kind::Length),
    (
        "justify",
        Kind::Enum(&["start", "center", "end", "space-between", "space-around"]),
    ),
    ("jump.shape", Kind::Enum(&["arc", "gap", "square"])),
    ("jump.size", Kind::PositiveLength),
    ("label.padding", Kind::Length),
    ("leader.color", Kind::Color),
    (
        "leader.end",
        Kind::Enum(&[
            "none",
            "dot",
            "circle",
            "arrow",
            "arrow-open",
            "vee",
            "square",
            "diamond",
            "bar",
        ]),
    ),
    ("leader.style", Kind::Enum(&["solid", "dashed", "dotted"])),
    ("line.height", Kind::Positive),
    ("margin", Kind::Edges),
    ("marker.size", Kind::PositiveLength),
    ("max-width", Kind::Limit),
    ("min-width", Kind::PositiveLength),
    ("opacity", Kind::Unit),
    ("padding", Kind::Edges),
    ("radius", Kind::Length),
    ("route.radius", Kind::Length),
    ("route.stub", Kind::PositiveLength),
    ("stroke", Kind::Color),
    ("stroke.style", Kind::Enum(&["solid", "dashed", "dotted"])),
    ("stroke.width", Kind::Length),
    ("text.align", Kind::Enum(&["start", "center", "end"])),
    ("text.color", Kind::Color),
    ("text.gap", Kind::Length),
    ("text.valign", Kind::Enum(&["top", "middle", "bottom"])),
    ("width.share", Kind::Name),
    ("wrap.chars", Kind::Chars),
    ("wrap.priority", Kind::Priority),
];

/// Properties that inherit from the nearest ancestor (contracts/theme-rules.md).
pub const INHERITED: &[&str] = &[
    "font.family",
    "font.size",
    "font.weight",
    "line.height",
    "text.align",
    "text.color",
];

/// Every known property name, sorted.
#[must_use]
pub fn property_names() -> Vec<&'static str> {
    PROPERTIES.iter().map(|(n, _)| *n).collect()
}

fn wrong(name: &str, found: &Scalar, expected: &str) -> Diagnostic {
    Diagnostic::coded(
        code::SCHEMA_WRONG_TYPE,
        format!("'{name}' expects {expected}, found {}.", show(found)),
    )
    .with_hint(format!("Write {expected}."))
}

fn show(v: &Scalar) -> String {
    match v {
        Scalar::Text(t) => format!("'{t}'"),
        Scalar::Number(n) => n.to_string(),
        Scalar::Bool(b) => b.to_string(),
        Scalar::List(_) => "a list".to_string(),
    }
}

/// True for `#rgb`, `#rrggbb`, and `#rrggbbaa` (either case).
#[must_use]
pub fn is_hex_color(s: &str) -> bool {
    s.strip_prefix('#')
        .is_some_and(|h| matches!(h.len(), 3 | 6 | 8) && h.chars().all(|c| c.is_ascii_hexdigit()))
}

fn token_in(s: &str, namespaces: &[&str]) -> bool {
    s.strip_prefix('$').is_some_and(|name| {
        tokens::valid_name(name)
            && name
                .split_once('.')
                .is_some_and(|(ns, _)| namespaces.contains(&ns))
    })
}

const LENGTH_TOKENS: &[&str] = &[
    "space", "stroke", "radius", "font", "marker", "jump", "slot",
];

fn length(v: &Scalar, min_exclusive: bool) -> bool {
    match v {
        Scalar::Number(n) => {
            if min_exclusive {
                n.thousandths() > 0
            } else {
                n.thousandths() >= 0
            }
        }
        Scalar::Text(t) => token_in(t, LENGTH_TOKENS),
        _ => false,
    }
}

/// Checks that `value` is acceptable for the style property `name`.
///
/// # Errors
/// `schema.unknown_property` for an unknown name (with a nearest-name hint); `schema.wrong_type` for a bad value.
pub fn check_property(name: &str, value: &Scalar) -> Result<(), Diagnostic> {
    let Some((_, kind)) = PROPERTIES.iter().find(|(n, _)| *n == name) else {
        let hint = nearest(PROPERTIES.iter().map(|(n, _)| *n), name).map_or_else(
            || format!("Valid properties: {}.", property_names().join(", ")),
            |n| format!("Did you mean '{n}'?"),
        );
        return Err(Diagnostic::coded(
            code::SCHEMA_UNKNOWN_PROPERTY,
            format!("Unknown style property '{name}'."),
        )
        .with_hint(hint));
    };
    let ok = match kind {
        Kind::Color => match value {
            Scalar::Text(t) => {
                is_hex_color(t) || t == "none" || t == "transparent" || token_in(t, &["color"])
            }
            _ => false,
        },
        Kind::Length => length(value, false),
        Kind::PositiveLength => length(value, true),
        Kind::Unit => {
            matches!(value, Scalar::Number(n) if (0..=1000).contains(&n.thousandths()))
        }
        Kind::Positive => matches!(value, Scalar::Number(n) if n.thousandths() > 0),
        Kind::Weight => match value {
            Scalar::Number(n) => {
                n.thousandths() % 1000 == 0 && (100_000..=900_000).contains(&n.thousandths())
            }
            Scalar::Text(t) => t == "normal" || t == "bold" || token_in(t, &["font"]),
            _ => false,
        },
        Kind::Family | Kind::Name | Kind::Chars => {
            matches!(value, Scalar::Text(t) if !t.is_empty())
        }
        Kind::Limit => {
            length(value, true) || matches!(value, Scalar::Text(t) if token_in(t, &["size"]))
        }
        Kind::ColumnWidth => {
            matches!(value, Scalar::Text(t) if t == "fit" || t == "fill") || length(value, true)
        }
        Kind::Priority => match value {
            Scalar::Number(n) => n.thousandths() >= 0 && n.thousandths() % 1000 == 0,
            Scalar::Text(t) => t == "none",
            _ => false,
        },
        Kind::Edges => match value {
            Scalar::List(items) => items.len() == 4 && items.iter().all(|i| length(i, false)),
            other => length(other, false),
        },
        Kind::Enum(options) => matches!(value, Scalar::Text(t) if options.contains(&t.as_str())),
    };
    if ok {
        return Ok(());
    }
    let expected = expected_form(*kind);
    Err(wrong(name, value, &expected))
}

fn expected_form(kind: Kind) -> String {
    match kind {
        Kind::Color => {
            "a color: #rgb, #rrggbb, #rrggbbaa, none, transparent, or a $color.* token".to_string()
        }
        Kind::Length => {
            "a length of at least 0 (a number or a $space.*, $stroke.*, $radius.* token)"
                .to_string()
        }
        Kind::PositiveLength => "a length greater than 0 (a number or a token)".to_string(),
        Kind::Unit => "a number from 0 to 1".to_string(),
        Kind::Positive => "a number greater than 0".to_string(),
        Kind::Weight => "a whole number from 100 to 900, normal, or bold".to_string(),
        Kind::Family => "a font family name".to_string(),
        Kind::Name => "a name: all, none, or any group name".to_string(),
        Kind::Chars => "the characters a line may break after, for example _.".to_string(),
        Kind::Limit => "a length greater than 0, or a $size.* token".to_string(),
        Kind::ColumnWidth => "fit, fill, or a length greater than 0".to_string(),
        Kind::Priority => "a whole number of at least 0, or none".to_string(),
        Kind::Edges => "a length, or a list of four lengths [top, right, bottom, left]".to_string(),
        Kind::Enum(options) => format!("one of {}", options.join(", ")),
    }
}

/// Every style property with the form its value takes, sorted by name (for reference docs).
#[must_use]
pub fn property_forms() -> Vec<(&'static str, String)> {
    PROPERTIES
        .iter()
        .map(|(n, k)| (*n, expected_form(*k)))
        .collect()
}

const UNSAFE: &[&str] = &[
    "url(",
    "expression(",
    "javascript:",
    "data:",
    "@import",
    "http:",
    "https:",
    "file:",
    "ftp:",
    "//",
];

/// Returns `theme.unsafe_value` when a value could pull in an external resource or run script.
#[must_use]
pub fn check_unsafe(value: &Scalar) -> Option<Diagnostic> {
    match value {
        Scalar::Text(t) => {
            let lower = t.to_ascii_lowercase();
            let compact: String = lower.chars().filter(|c| !c.is_whitespace()).collect();
            UNSAFE.iter().find(|u| compact.contains(**u)).map(|u| {
                Diagnostic::coded(
                    code::THEME_UNSAFE_VALUE,
                    format!("Value '{t}' contains '{u}', which is not allowed in styles."),
                )
                .with_hint("Styles may not reference URLs, scripts, or external resources; use plain values and tokens.")
            })
        }
        Scalar::List(items) => items.iter().find_map(check_unsafe),
        _ => None,
    }
}

/// Slot placements a theme may choose.
pub const PLACEMENTS: &[&str] = &[
    "top-left",
    "top",
    "top-right",
    "left",
    "right",
    "bottom-left",
    "bottom",
    "bottom-right",
    "border",
];

/// Properties of a slot layout: `placement`, `size`, `align`, `padding`, `gap`, `direction`.
///
/// # Errors
/// `schema.unknown_property` or `schema.wrong_type`.
pub fn check_slot_property(name: &str, value: &Scalar) -> Result<(), Diagnostic> {
    let kind = match name {
        "placement" => Kind::Enum(PLACEMENTS),
        "size" | "gap" => Kind::Length,
        "align" => Kind::Enum(&["start", "center", "end", "stretch"]),
        "padding" => Kind::Edges,
        "direction" => Kind::Enum(&["row", "column"]),
        _ => {
            let names = ["placement", "size", "align", "padding", "gap", "direction"];
            let hint = nearest(names, name).map_or_else(
                || format!("Slot layout properties: {}.", names.join(", ")),
                |n| format!("Did you mean '{n}'?"),
            );
            return Err(Diagnostic::coded(
                code::SCHEMA_UNKNOWN_PROPERTY,
                format!("Unknown slot layout property '{name}'."),
            )
            .with_hint(hint));
        }
    };
    let ok = match kind {
        Kind::Enum(options) => matches!(value, Scalar::Text(t) if options.contains(&t.as_str())),
        Kind::Edges => match value {
            Scalar::List(items) => items.len() == 4 && items.iter().all(|i| length(i, false)),
            other => length(other, false),
        },
        _ => length(value, false),
    };
    if ok {
        return Ok(());
    }
    let expected = match kind {
        Kind::Enum(options) => format!("one of {}", options.join(", ")),
        Kind::Edges => "a length, or a list of four lengths".to_string(),
        _ => "a length of at least 0".to_string(),
    };
    Err(wrong(name, value, &expected))
}
