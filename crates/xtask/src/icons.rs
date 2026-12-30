//! `cargo xtask icons DIR`: builds the bundled icon packs from unpacked upstream packages.
//!
//! `DIR` holds `thesvg/package` (from the `@thesvg/icons` tarball), `lucide/package` (from
//! `lucide-static`) and `material/package` (from `material-icon-theme`). SVG bytes are stored as published.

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

/// Extensions the theme leaves to the editor's language detection.
const EXTENSIONS: [(&str, &str); 4] = [
    ("javascript", "js"),
    ("typescript", "ts"),
    ("yaml", "yml"),
    ("html", "htm"),
];

/// File-type icons, found by name or by file extension. Folder icons and color variants are left out.
fn file_types(package: &Path) -> Result<Vec<Icon>> {
    let theme: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(
        package.join("dist/material-icons.json"),
    )?)
    .map_err(bad)?;
    let mut extensions: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (extension, name) in theme
        .get("fileExtensions")
        .and_then(|e| e.as_object())
        .into_iter()
        .flatten()
    {
        if let Some(name) = name.as_str() {
            extensions.entry(name).or_default().push(extension);
        }
    }
    for (name, extension) in EXTENSIONS {
        extensions.entry(name).or_default().push(extension);
    }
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
        if name.starts_with("folder")
            || ["_light", "_highcontrast", ".clone"]
                .iter()
                .any(|v| name.ends_with(v))
        {
            continue;
        }
        let mut words = extensions.get(name).cloned().unwrap_or_default();
        words.sort_unstable();
        out.push(Icon {
            name: name.to_string(),
            keywords: words.join(" "),
            svg: std::fs::read_to_string(&path)?,
        });
    }
    Ok(out)
}

/// boxscape's own components for AI and agent diagrams, from `icons/ai`.
fn components(dir: &Path) -> Result<Vec<Icon>> {
    let keywords = std::fs::read_to_string(dir.join("keywords.txt"))?;
    keywords
        .lines()
        .map(|line| {
            let (name, words) = line.split_once(": ").ok_or_else(|| bad(line))?;
            Ok(Icon {
                name: name.to_string(),
                keywords: words.to_string(),
                svg: std::fs::read_to_string(dir.join(format!("{name}.svg")))?,
            })
        })
        .collect()
}

/// Writes one pack per library, and the licenses beside them.
pub fn write(root: &Path, source: &Path) -> Result<()> {
    let out = root.join("crates/boxscape-core/icons");
    std::fs::create_dir_all(&out)?;
    let mut packs = vendor_icons(&source.join("thesvg/package/dist"))?;
    let package = source.join("lucide/package");
    packs.insert("lucide", lucide(&package)?);
    packs.insert("ai", components(&out.join("ai"))?);
    let material = source.join("material/package");
    packs.insert("file", file_types(&material)?);
    std::fs::copy(
        material.join("LICENSE"),
        out.join("LICENSE-material-icon-theme"),
    )?;
    for (library, mut icons) in packs {
        icons.sort_by(|a, b| a.name.cmp(&b.name));
        let bytes = encode(&icons).ok_or_else(|| bad(format!("{library}: reserved byte")))?;
        std::fs::write(out.join(format!("{library}.icons")), bytes)?;
    }
    std::fs::copy(package.join("LICENSE"), out.join("LICENSE-lucide"))?;
    Ok(())
}
