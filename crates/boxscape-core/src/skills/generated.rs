//! Generated regions inside skill Markdown (`<!-- boxscape:generated NAME -->` ... `<!-- /boxscape:generated -->`).
//!
//! The text between the markers is owned by `cargo xtask docs`; [`rewrite`] regenerates it and
//! [`check`](super::check::check_generated) fails when a file is stale (INV-K5).

use std::fmt::Write as _;

use crate::{
    Limits,
    diag::code,
    model::{container::ContainerKind, element::Shape},
    resolver::InMemoryResolver,
    theme::{self, HUES},
};

/// The names a region may have.
pub const NAMES: [&str; 5] = [
    "theme-tokens",
    "hue-classes",
    "limits",
    "error-codes",
    "element-types",
];

const OPEN: &str = "<!-- boxscape:generated ";
const CLOSE: &str = "<!-- /boxscape:generated -->";

/// The generated Markdown for a region name, ending in a newline, or `None` for an unknown name.
#[must_use]
pub fn generate(name: &str) -> Option<String> {
    match name {
        "theme-tokens" => Some(theme_tokens()),
        "hue-classes" => Some(hue_classes()),
        "limits" => Some(limits()),
        "error-codes" => Some(error_codes()),
        "element-types" => Some(element_types()),
        _ => None,
    }
}

fn hue_classes() -> String {
    let mut s = String::from("| Hue | Use |\n|---|---|\n");
    for hue in HUES {
        let _ = writeln!(s, "| `{hue}` | `class: [{hue}]` |");
    }
    s
}

fn element_types() -> String {
    let mut s = String::from("| Element | Value | Meaning |\n|---|---|---|\n");
    for shape in Shape::ALL {
        let _ = writeln!(s, "| `box` | `shape: {}` | box shape |", shape.as_str());
    }
    for kind in ContainerKind::ALL {
        let _ = writeln!(
            s,
            "| `container` | `kind: {}` | container kind |",
            kind.as_str()
        );
    }
    s.push_str("| `text` | | free text |\n");
    s.push_str("| `table` | | grid with declared columns and rows |\n");
    s.push_str("| `entity` | | database table with typed columns and keys |\n");
    s
}

fn limits() -> String {
    let l = Limits::default();
    let rows: [(&str, &str, String); 11] = [
        ("size_bytes", code::LIMIT_SIZE, l.size_bytes.to_string()),
        ("depth", code::LIMIT_DEPTH, l.depth.to_string()),
        ("elements", code::LIMIT_ELEMENTS, l.elements.to_string()),
        (
            "connectors",
            code::LIMIT_CONNECTORS,
            l.connectors.to_string(),
        ),
        (
            "string_bytes",
            code::LIMIT_STRING,
            l.string_bytes.to_string(),
        ),
        ("waypoints", code::LIMIT_WAYPOINTS, l.waypoints.to_string()),
        (
            "rules_per_layer",
            code::LIMIT_RULES,
            l.rules_per_layer.to_string(),
        ),
        (
            "extends_depth",
            code::LIMIT_EXTENDS_DEPTH,
            l.extends_depth.to_string(),
        ),
        ("svg_bytes", code::LIMIT_SVG, l.svg_bytes.to_string()),
        ("ref_depth", code::LIMIT_REF_DEPTH, l.ref_depth.to_string()),
        ("work", code::LIMIT_WORK, l.work.to_string()),
    ];
    let mut s = String::from("| Limit | Default | Diagnostic |\n|---|---|---|\n");
    for (name, diagnostic, value) in rows {
        let _ = writeln!(s, "| `{name}` | {value} | `{diagnostic}` |");
    }
    s
}

fn error_codes() -> String {
    let mut s = String::from("| Code | Severity | Meaning |\n|---|---|---|\n");
    for (c, severity) in code::ALL {
        let meaning = code::describe(c).unwrap_or("");
        let _ = writeln!(s, "| `{c}` | {severity:?} | {meaning} |");
    }
    s
}

fn theme_tokens() -> String {
    let doc = "boxscape: \"0.1\"\ntitle: x\n";
    let loaded = crate::load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    let mut s = String::from("| Token | Kind | Default | Purpose |\n|---|---|---|---|\n");
    for info in theme::token_listing(&loaded) {
        let Some(purpose) = &info.purpose else {
            continue;
        };
        let _ = writeln!(
            s,
            "| `${}` | {:?} | `{}` | {purpose} |",
            info.name,
            info.kind,
            scalar(&info.value)
        );
    }
    s
}

fn scalar(v: &crate::model::theme::Scalar) -> String {
    serde_json::to_value(v).map_or_else(
        |_| String::new(),
        |j| j.as_str().map_or_else(|| j.to_string(), str::to_string),
    )
}

/// One generated region found in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Region {
    /// The region name.
    pub name: String,
    /// 1-based line of the opening marker.
    pub line: u32,
    /// The text between the markers, each line newline-terminated.
    pub body: String,
}

/// Finds the generated regions of a Markdown file.
///
/// # Errors
/// A message naming the line for an unterminated or nested region.
pub fn regions(text: &str) -> Result<Vec<Region>, String> {
    let mut out = Vec::new();
    let mut open: Option<Region> = None;
    for (index, line) in text.lines().enumerate() {
        let number = u32::try_from(index + 1).unwrap_or(u32::MAX);
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix(OPEN) {
            if open.is_some() {
                return Err(format!("line {number}: generated regions cannot nest"));
            }
            let name = rest.trim_end_matches("-->").trim().to_string();
            open = Some(Region {
                name,
                line: number,
                body: String::new(),
            });
        } else if trimmed == CLOSE {
            match open.take() {
                Some(region) => out.push(region),
                None => {
                    return Err(format!(
                        "line {number}: closing marker without an opening one"
                    ));
                }
            }
        } else if let Some(region) = &mut open {
            region.body.push_str(line);
            region.body.push('\n');
        }
    }
    match open {
        Some(region) => Err(format!(
            "line {}: generated region `{}` is never closed",
            region.line, region.name
        )),
        None => Ok(out),
    }
}

/// Rewrites every generated region of `text` with fresh content.
///
/// # Errors
/// A message for an unterminated region or an unknown region name.
pub fn rewrite(text: &str) -> Result<String, String> {
    regions(text)?;
    let mut out = String::with_capacity(text.len());
    let mut skipping = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if skipping {
            if trimmed == CLOSE {
                skipping = false;
                out.push_str(line);
                out.push('\n');
            }
            continue;
        }
        out.push_str(line);
        out.push('\n');
        if let Some(rest) = trimmed.strip_prefix(OPEN) {
            let name = rest.trim_end_matches("-->").trim();
            let body =
                generate(name).ok_or_else(|| format!("unknown generated region `{name}`"))?;
            out.push_str(&body);
            skipping = true;
        }
    }
    if !text.ends_with('\n') && out.ends_with('\n') {
        out.pop();
    }
    Ok(out)
}
