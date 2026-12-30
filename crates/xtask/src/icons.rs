//! `cargo xtask icons DIR`: builds the bundled icon packs from unpacked upstream packages.
//!
//! `DIR` holds `thesvg/package` (from the `@thesvg/icons` tarball) and `lucide/package` (from
//! `lucide-static`). SVG bytes are stored as published.

use std::collections::BTreeMap;
use std::io::{Error, ErrorKind, Result};
use std::path::Path;

use boxscape_core::icons::{Icon, encode};

const VENDORS: [&str; 4] = ["aws", "azure", "gcp", "k8s"];

fn bad(what: impl std::fmt::Display) -> Error {
    Error::new(ErrorKind::InvalidData, what.to_string())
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

/// The default variant: a template literal with its escapes undone.
fn default_svg(module: &str) -> Option<String> {
    let (_, rest) = module.split_once("\"default\": `")?;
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

fn vendor_icons(dir: &Path) -> Result<BTreeMap<&'static str, Vec<Icon>>> {
    let mut packs: BTreeMap<&'static str, Vec<Icon>> = BTreeMap::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let Some(slug) = path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_suffix(".js"))
        else {
            continue;
        };
        let Some((library, name)) = VENDORS
            .iter()
            .find_map(|v| Some((*v, slug.strip_prefix(v)?.strip_prefix('-')?)))
        else {
            continue;
        };
        let module = std::fs::read_to_string(&path)?;
        let svg = default_svg(&module).ok_or_else(|| bad(format!("{slug}: no default variant")))?;
        let mut keywords = strings(&module, "title");
        keywords.extend(strings(&module, "categories"));
        keywords.extend(strings(&module, "aliases"));
        packs.entry(library).or_default().push(Icon {
            name: name.to_string(),
            keywords: keywords.join(" "),
            svg,
        });
    }
    Ok(packs)
}

fn lucide(package: &Path) -> Result<Vec<Icon>> {
    let tags: BTreeMap<String, Vec<String>> =
        serde_json::from_str(&std::fs::read_to_string(package.join("tags.json"))?).map_err(bad)?;
    let mut out = Vec::new();
    for entry in std::fs::read_dir(package.join("icons"))? {
        let path = entry?.path();
        let Some(name) = path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_suffix(".svg"))
        else {
            continue;
        };
        out.push(Icon {
            name: name.to_string(),
            keywords: tags.get(name).map(|t| t.join(" ")).unwrap_or_default(),
            svg: std::fs::read_to_string(&path)?,
        });
    }
    Ok(out)
}

/// Writes one pack per library, and Lucide's license beside them.
pub fn write(root: &Path, source: &Path) -> Result<()> {
    let out = root.join("crates/boxscape-core/icons");
    std::fs::create_dir_all(&out)?;
    let mut packs = vendor_icons(&source.join("thesvg/package/dist"))?;
    let package = source.join("lucide/package");
    packs.insert("lucide", lucide(&package)?);
    for (library, mut icons) in packs {
        icons.sort_by(|a, b| a.name.cmp(&b.name));
        let bytes = encode(&icons).ok_or_else(|| bad(format!("{library}: reserved byte")))?;
        std::fs::write(out.join(format!("{library}.icons")), bytes)?;
    }
    std::fs::copy(package.join("LICENSE"), out.join("LICENSE-lucide"))?;
    Ok(())
}
