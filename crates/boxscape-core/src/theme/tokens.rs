//! Token names, value types, `$name` references, and cycle detection (data-model.md `Diagram.tokens`).

use std::collections::{BTreeMap, BTreeSet};

use crate::diag::{Diagnostic, code};
use crate::model::theme::Scalar;
use crate::theme::style::is_hex_color;

/// The token namespaces.
pub const NAMESPACES: &[&str] = &[
    "color", "font", "space", "stroke", "radius", "marker", "jump", "size", "slot",
];

/// True for names matching `^(color|font|space|stroke|radius|marker|jump|size|slot)\.[a-z0-9.-]+$`.
#[must_use]
pub fn valid_name(name: &str) -> bool {
    name.split_once('.').is_some_and(|(ns, rest)| {
        NAMESPACES.contains(&ns)
            && !rest.is_empty()
            && rest
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-')
    })
}

/// The token a value refers to, when it is a `$name` reference.
#[must_use]
pub fn reference(v: &Scalar) -> Option<&str> {
    match v {
        Scalar::Text(t) => t.strip_prefix('$'),
        _ => None,
    }
}

/// Every `$name` reference inside a value (lists included).
#[must_use]
pub fn references(v: &Scalar) -> Vec<&str> {
    match v {
        Scalar::List(items) => items.iter().flat_map(references).collect(),
        other => reference(other).into_iter().collect(),
    }
}

/// The hint for a `$name` that no theme or diagram defines: the nearest defined name, and the defined
/// names of the same namespace so an agent can pick one (feature 003, US7).
#[must_use]
pub fn unknown_hint<'a>(defined: impl Iterator<Item = &'a str> + Clone, name: &str) -> String {
    let mut parts = Vec::new();
    if let Some(n) = crate::diag::nearest(defined.clone(), name) {
        parts.push(format!("Did you mean '${n}'?"));
    }
    if let Some((ns, _)) = name.split_once('.') {
        let same: Vec<&str> = defined
            .filter(|d| d.split_once('.').is_some_and(|(n, _)| n == ns))
            .take(40)
            .collect();
        if !same.is_empty() {
            parts.push(format!("Defined {ns} tokens: {}.", same.join(", ")));
        }
    }
    if parts.is_empty() {
        parts.push("Define the token under 'tokens:', or use one from the theme.".to_string());
    }
    parts.join(" ")
}

/// Checks a token definition's name and value type against its namespace.
///
/// # Errors
/// `schema.bad_value` for a bad name, `schema.wrong_type` when the value does not suit the namespace.
pub fn check_definition(name: &str, value: &Scalar) -> Result<(), Diagnostic> {
    if !valid_name(name) {
        return Err(Diagnostic::coded(
            code::SCHEMA_BAD_VALUE,
            format!("'{name}' is not a valid token name."),
        )
        .with_hint(format!(
            "Token names look like 'color.fill.gray': a namespace ({}), a dot, then a-z, 0-9, '.' or '-'.",
            NAMESPACES.join(", ")
        )));
    }
    if reference(value).is_some() {
        return Ok(());
    }
    let ns = name.split_once('.').map_or("", |(n, _)| n);
    let ok = match (ns, value) {
        ("color", Scalar::Text(t)) => is_hex_color(t) || t == "none" || t == "transparent",
        ("space" | "stroke" | "radius" | "marker" | "jump", Scalar::Number(n)) => {
            n.thousandths() >= 0
        }
        ("size", Scalar::Number(n)) => n.thousandths() >= 0,
        ("size", Scalar::Text(t)) => t == "fit",
        ("font" | "slot", Scalar::Number(_) | Scalar::Text(_)) => true,
        _ => false,
    };
    if ok {
        return Ok(());
    }
    let expected = match ns {
        "color" => "a color (#rgb, #rrggbb, #rrggbbaa, none, or transparent)",
        "space" | "stroke" | "radius" | "marker" | "jump" => "a length of at least 0",
        "size" => "a length of at least 0, or the word fit",
        _ => "a number or text",
    };
    Err(Diagnostic::coded(
        code::SCHEMA_WRONG_TYPE,
        format!("Token '{name}' expects {expected}."),
    )
    .with_hint(format!(
        "Write {expected}, or a $reference to another token."
    )))
}

/// Follows `$name` references to a final value. Returns `None` for an unknown name or a cycle.
#[must_use]
pub fn resolve<'a>(table: &'a BTreeMap<String, Scalar>, name: &str) -> Option<&'a Scalar> {
    let mut seen = BTreeSet::new();
    let mut cur = table.get(name)?;
    let mut cur_name = name;
    while let Some(next) = reference(cur) {
        if !seen.insert(cur_name) {
            return None;
        }
        cur = table.get(next)?;
        cur_name = next;
    }
    Some(cur)
}

/// The names of tokens that take part in a reference cycle, sorted.
#[must_use]
pub fn cyclic(table: &BTreeMap<String, Scalar>) -> Vec<String> {
    let mut out = Vec::new();
    for start in table.keys() {
        let mut path = vec![start.as_str()];
        let mut cur = start.as_str();
        while let Some(next) = table.get(cur).and_then(reference) {
            if next == start {
                out.push(start.clone());
                break;
            }
            if path.contains(&next) || !table.contains_key(next) {
                break;
            }
            path.push(next);
            cur = next;
        }
    }
    out
}

/// Replaces every resolvable `$name` in a value by the token's final value.
#[must_use]
pub fn substitute(table: &BTreeMap<String, Scalar>, v: &Scalar) -> Scalar {
    match v {
        Scalar::List(items) => Scalar::List(items.iter().map(|i| substitute(table, i)).collect()),
        other => match reference(other).and_then(|n| resolve(table, n)) {
            Some(found) => found.clone(),
            None => other.clone(),
        },
    }
}
