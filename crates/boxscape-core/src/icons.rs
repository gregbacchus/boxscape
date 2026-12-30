//! Bundled icon packs (feature 010): names, lookup and the SVG of each icon.
//!
//! A pack is a deflated list of records; `cargo xtask icons` writes them. Each is inflated once, on
//! first use.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::diag::nearest;

/// Separates the fields of a record, and ends it. Neither occurs in an icon.
const FIELD: char = '\u{1f}';
const RECORD: char = '\u{1e}';
/// No pack inflates past this.
const MAX_PACK: usize = 32 << 20;

macro_rules! packs {
    ($($name:literal),*) => {
        const PACKS: &[(&str, &[u8])] = &[$(($name, include_bytes!(concat!("../icons/", $name, ".icons")))),*];
    };
}
packs!("ai", "aws", "azure", "file", "gcp", "k8s", "lucide");

/// One icon of a pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Icon {
    /// The name after `library:`.
    pub name: String,
    /// Words it is found by.
    pub keywords: String,
    /// The SVG document, as published.
    pub svg: String,
}

/// Why a name did not resolve.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unknown {
    /// Close names, best first.
    pub suggestions: Vec<String>,
}

/// Encodes a pack; `None` if a field holds a separator.
#[must_use]
pub fn encode(icons: &[Icon]) -> Option<Vec<u8>> {
    let mut text = String::new();
    for i in icons {
        let fields = [&i.name, &i.keywords, &i.svg];
        if fields.iter().any(|f| f.contains([FIELD, RECORD])) {
            return None;
        }
        for (n, f) in fields.iter().enumerate() {
            if n > 0 {
                text.push(FIELD);
            }
            text.push_str(f);
        }
        text.push(RECORD);
    }
    Some(miniz_oxide::deflate::compress_to_vec(text.as_bytes(), 9))
}

/// Decodes a pack; `None` if it is damaged or too large.
#[must_use]
pub fn decode(bytes: &[u8]) -> Option<Vec<Icon>> {
    let raw = miniz_oxide::inflate::decompress_to_vec_with_limit(bytes, MAX_PACK).ok()?;
    let text = String::from_utf8(raw).ok()?;
    text.split_terminator(RECORD)
        .map(|record| {
            let mut f = record.split(FIELD);
            Some(Icon {
                name: f.next()?.to_string(),
                keywords: f.next()?.to_string(),
                svg: f.next()?.to_string(),
            })
        })
        .collect()
}

/// The names of the bundled libraries.
pub fn libraries() -> impl Iterator<Item = &'static str> {
    PACKS.iter().map(|(n, _)| *n)
}

/// The icons of a bundled library, by name.
#[must_use]
pub fn library(name: &str) -> Option<&'static BTreeMap<String, Icon>> {
    static LOADED: [OnceLock<BTreeMap<String, Icon>>; PACKS.len()] =
        [const { OnceLock::new() }; PACKS.len()];
    let index = PACKS.iter().position(|(n, _)| *n == name)?;
    let (_, bytes) = PACKS.get(index)?;
    Some(LOADED.get(index)?.get_or_init(|| {
        decode(bytes)
            .unwrap_or_default()
            .into_iter()
            .map(|i| (i.name.clone(), i))
            .collect()
    }))
}

/// The icon called `library:name`.
///
/// # Errors
/// [`Unknown`], with close names, when there is no such icon.
pub fn find(reference: &str) -> Result<&'static Icon, Unknown> {
    let (lib, name) = reference.split_once(':').unwrap_or(("", reference));
    if let Some(icon) = library(lib).and_then(|l| l.get(name)) {
        return Ok(icon);
    }
    let libs: Vec<&str> = match library(lib) {
        Some(_) => vec![lib],
        None => libraries().collect(),
    };
    let mut suggestions = Vec::new();
    for lib in libs {
        let Some(icons) = library(lib) else { continue };
        // The same name elsewhere, a keyword (such as a file extension), a near spelling, then
        // names containing it.
        let close = icons
            .get(name)
            .map(|i| i.name.clone())
            .into_iter()
            .chain(
                icons
                    .values()
                    .filter(|i| i.keywords.split(' ').any(|k| k == name))
                    .map(|i| i.name.clone()),
            )
            .chain(nearest(icons.keys().map(String::as_str), name))
            .chain(
                icons
                    .keys()
                    .filter(|k| !name.is_empty() && k.contains(name))
                    .cloned(),
            );
        for c in close {
            let full = format!("{lib}:{c}");
            if !suggestions.contains(&full) {
                suggestions.push(full);
            }
        }
    }
    suggestions.truncate(5);
    Err(Unknown { suggestions })
}

/// The most matches a search returns.
pub const MAX_MATCHES: usize = 50;

/// The names of the icons matching every word of `query`, best first, then by name.
///
/// A word scores by where it is found: a whole name, a part of the name between hyphens, a whole
/// keyword (title, category, tag or file extension), or inside either.
#[must_use]
pub fn search(query: &str, only: Option<&str>, limit: usize) -> Vec<String> {
    let words: Vec<String> = query
        .split_whitespace()
        .take(8)
        .map(str::to_lowercase)
        .collect();
    if words.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<(u32, usize, String)> = Vec::new();
    for lib in libraries().filter(|l| only.is_none_or(|o| o == *l)) {
        for icon in library(lib).into_iter().flat_map(BTreeMap::values) {
            let keywords = icon.keywords.to_lowercase();
            let score = words.iter().try_fold(0, |total, word| {
                let points = if icon.name == *word {
                    16
                } else if icon.name.split('-').any(|p| p == word) {
                    8
                } else if keywords.split(' ').any(|k| k == word) {
                    4
                } else if icon.name.contains(word.as_str()) {
                    2
                } else if keywords.contains(word.as_str()) {
                    1
                } else {
                    return None;
                };
                Some(total + points)
            });
            if let Some(score) = score {
                // Among equals the shorter name is the more general icon.
                found.push((score, icon.name.len(), format!("{lib}:{}", icon.name)));
            }
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    found
        .into_iter()
        .take(limit.min(MAX_MATCHES))
        .map(|(_, _, name)| name)
        .collect()
}

/// The JSON result of a search, shared by the CLI and the MCP server.
#[must_use]
pub fn search_value(matches: &[String]) -> serde_json::Value {
    let mut value = serde_json::json!({"schema_version": "1", "matches": matches});
    if matches.is_empty() {
        if let Some(fields) = value.as_object_mut() {
            fields.insert(
                "hint".into(),
                "Try one plain word, such as 'database', 'queue' or a product name.".into(),
            );
        }
    }
    value
}
