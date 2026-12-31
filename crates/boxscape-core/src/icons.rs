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

/// The library that is installed rather than built in.
pub const BRAND: &str = "brand";
/// The asset name a [`Resolver`](crate::resolver::Resolver) supplies the installed pack under.
pub const BRAND_ASSET: &str = "icons/brand";

/// The icons of one library, by name.
pub type Library = BTreeMap<String, Icon>;

/// Decodes a pack into a library; `None` if it is damaged or too large.
#[must_use]
pub fn open(bytes: &[u8]) -> Option<Library> {
    Some(
        decode(bytes)?
            .into_iter()
            .map(|i| (i.name.clone(), i))
            .collect(),
    )
}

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

/// The value of `export const NAME = "..."`, or `[...]`, as its quoted strings.
fn strings(module: &str, name: &str) -> Vec<String> {
    let Some((_, rest)) = module.split_once(&format!("export const {name} = ")) else {
        return Vec::new();
    };
    let value = rest.split(";\n").next().unwrap_or_default();
    value
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

/// The variant `name`: a template literal with its escapes undone.
fn variant(module: &str, name: &str) -> Option<String> {
    let (_, rest) = module.split_once(&format!("\"{name}\": `"))?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '`' => return Some(out),
            '\\' => out.push(chars.next()?),
            _ => out.push(c),
        }
    }
    None
}

/// An icon from one module of the `@thesvg/icons` package, under `name`; `None` if it has no
/// default variant.
#[must_use]
pub fn from_module(name: &str, module: &str) -> Option<Icon> {
    let svg = variant(module, "default")?;
    let mut keywords = strings(module, "title");
    keywords.extend(strings(module, "categories"));
    keywords.extend(strings(module, "aliases"));
    Some(Icon {
        name: name.to_string(),
        keywords: keywords.join(" "),
        svg,
    })
}

/// As [`from_module`], choosing the drawing that shows on a light background: the `light` variant
/// if there is one, and otherwise, for a default drawn only in white, `color` or `mono`.
#[must_use]
pub fn from_module_on_light(name: &str, module: &str) -> Option<Icon> {
    let mut icon = from_module(name, module)?;
    let better = variant(module, "light").or_else(|| {
        white_only(&icon.svg)
            .then(|| variant(module, "color").or_else(|| variant(module, "mono")))
            .flatten()
    });
    if let Some(svg) = better {
        icon.svg = svg;
    }
    Some(icon)
}

/// Whether every color an SVG sets is white.
fn white_only(svg: &str) -> bool {
    let mut colors = ["fill=\"", "stroke=\"", "fill:", "stroke:"]
        .iter()
        .flat_map(|key| svg.split(key).skip(1))
        .filter_map(|rest| rest.split(['"', ';', '}']).next())
        .map(|c| c.trim().to_ascii_lowercase())
        .filter(|c| c != "none")
        .peekable();
    colors.peek().is_some()
        && colors.all(|c| matches!(c.as_str(), "white" | "#fff" | "#ffff" | "#ffffff"))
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
    Some(
        LOADED
            .get(index)?
            .get_or_init(|| open(bytes).unwrap_or_default()),
    )
}

/// The built-in icon called `library:name`.
///
/// # Errors
/// [`Unknown`], with close names, when there is no such icon.
pub fn find(reference: &str) -> Result<&'static Icon, Unknown> {
    let (lib, name) = reference.split_once(':').unwrap_or(("", reference));
    if let Some(icon) = library(lib).and_then(|l| l.get(name)) {
        return Ok(icon);
    }
    let libs: Vec<(&str, &Library)> = libraries()
        .filter(|l| library(lib).is_none() || *l == lib)
        .filter_map(|l| Some((l, library(l)?)))
        .collect();
    Err(suggest(&libs, name))
}

/// Whether `reference` names an icon, without the search for close names that [`find_in`] makes.
#[must_use]
pub fn exists(reference: &str, brand: Option<&Library>) -> bool {
    match (reference.split_once(':'), brand) {
        (Some((BRAND, name)), Some(pack)) => pack.contains_key(name),
        (Some((lib, name)), _) => library(lib).is_some_and(|l| l.contains_key(name)),
        (None, _) => false,
    }
}

/// As [`find`], with `brand:` names looked up in the installed pack.
///
/// # Errors
/// [`Unknown`], with close names, when there is no such icon.
pub fn find_in<'a>(reference: &str, brand: Option<&'a Library>) -> Result<&'a Icon, Unknown> {
    match (reference.split_once(':'), brand) {
        (Some((BRAND, name)), Some(pack)) => pack
            .get(name)
            .ok_or_else(|| suggest(&[(BRAND, pack)], name)),
        _ => find(reference),
    }
}

fn suggest(libs: &[(&str, &Library)], name: &str) -> Unknown {
    let mut suggestions = Vec::new();
    for (lib, icons) in libs {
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
    Unknown { suggestions }
}

/// The most matches a search returns.
pub const MAX_MATCHES: usize = 50;

/// The names of the icons matching every word of `query`, best first, then by name.
///
/// A word scores by where it is found: a whole name, a part of the name between hyphens, a whole
/// keyword (title, category, tag or file extension), or inside either.
#[must_use]
pub fn search(
    query: &str,
    only: Option<&str>,
    limit: usize,
    brand: Option<&Library>,
) -> Vec<String> {
    let words: Vec<String> = query
        .split_whitespace()
        .take(8)
        .map(str::to_lowercase)
        .collect();
    if words.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<(u32, usize, String)> = Vec::new();
    let built_in = libraries().filter_map(|l| Some((l, library(l)?)));
    for (lib, icons) in built_in
        .chain(brand.map(|b| (BRAND, b)))
        .filter(|(l, _)| only.is_none_or(|o| o == *l))
    {
        for icon in icons.values() {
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
