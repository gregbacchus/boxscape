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
packs!("aws", "azure", "file", "gcp", "k8s", "lucide");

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
