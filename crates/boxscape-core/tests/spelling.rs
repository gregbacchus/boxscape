//! en-US spelling (feature 005, FR-028 to FR-031): the old spellings are gone from the format surface,
//! and a document that still uses one gets a hint naming the new spelling.
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use std::path::{Path, PathBuf};

use boxscape_core::limits::Limits;
use boxscape_core::load;
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::spelling::OLD_SPELLINGS;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Paths (relative to the root, prefix match) that may name the old spellings: the table and its
/// tests, the examples that show the hint, and the feature's own documents about the rename.
const ALLOWED: &[&str] = &[
    "crates/boxscape-core/src/spelling.rs",
    "crates/boxscape-core/tests/spelling.rs",
    "examples/errors/spelling.",
    "AGENTS.md",
    "CLAUDE.md",
    "specs/005-element-anchors/",
];

const SKIP_DIRS: &[&str] = &[
    "target",
    "node_modules",
    ".git",
    "dist",
    ".astro",
    ".specify",
];

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().filter_map(Result::ok) {
        let p = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if p.is_dir() {
            if !SKIP_DIRS.contains(&name.as_str()) {
                walk(&p, out);
            }
        } else {
            out.push(p);
        }
    }
}

fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn hits(text: &str, word: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.match_indices(word).any(|(i, _)| {
        let before = lower[..i].chars().next_back();
        let after = lower[i + word.len()..].chars().next();
        !before.is_some_and(is_word_char) && !after.is_some_and(is_word_char)
    })
}

#[test]
fn old_spellings_do_not_appear_anywhere_in_the_project() {
    let root = root();
    let mut files = Vec::new();
    walk(&root, &mut files);
    let mut found = Vec::new();
    for f in files {
        let rel = f
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if ALLOWED.iter().any(|a| rel.starts_with(a))
            || rel.ends_with("package-lock.json")
            || rel.ends_with("Cargo.lock")
        {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&f) else {
            continue;
        };
        for (old, _) in OLD_SPELLINGS {
            if hits(&text, old) {
                found.push(format!("{rel}: {old}"));
            }
        }
        // File names too.
        for (old, _) in OLD_SPELLINGS {
            if hits(&rel.replace(['/', '.', '-'], " "), old) {
                found.push(format!("{rel} (file name): {old}"));
            }
        }
    }
    assert!(
        found.is_empty(),
        "{} old-spelling hits, first 40:\n{}",
        found.len(),
        found
            .iter()
            .take(40)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

fn diag_hints(doc: &str) -> Vec<(String, String)> {
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    l.diagnostics
        .iter()
        .map(|d| (d.code.clone(), d.hint.clone().unwrap_or_default()))
        .collect()
}

fn expect_hint(doc: &str, new: &str) {
    let d = diag_hints(doc);
    assert!(
        d.iter()
            .any(|(_, h)| h.starts_with(&format!("Spelling is en-US: use '{new}'"))),
        "no en-US hint for '{new}' in {d:?}\n{doc}"
    );
}

const HEAD: &str = "boxscape: \"0.1\"\ntitle: T\n";

#[test]
fn old_enum_value_names_the_new_spelling() {
    expect_hint(
        &format!(
            "{HEAD}elements:\n  c:\n    type: container\n    layout:\n      mode: stack\n      align: centre\n"
        ),
        "center",
    );
}

#[test]
fn old_token_name_names_the_new_spelling() {
    expect_hint(
        &format!(
            "{HEAD}styles:\n  - select: box\n    set:\n      fill: $colour.fill.blue\nelements:\n  a:\n    type: box\n"
        ),
        "color.fill.blue",
    );
}

#[test]
fn old_style_property_names_the_new_spelling() {
    expect_hint(
        &format!(
            "{HEAD}styles:\n  - select: box\n    set:\n      text.colour: \"#000000\"\nelements:\n  a:\n    type: box\n"
        ),
        "text.color",
    );
}

#[test]
fn old_class_names_the_new_spelling() {
    expect_hint(
        &format!(
            "{HEAD}elements:\n  a:\n    type: box\n    class:
      - grey\n"
        ),
        "gray",
    );
}

#[test]
fn old_connector_anchor_names_the_new_spelling() {
    expect_hint(
        &format!(
            "{HEAD}elements:\n  a:\n    type: box\n  b:\n    type: box\nconnectors:\n  k:\n    from: a.centre\n    to: b\n"
        ),
        "center",
    );
}

fn run_doc(body: &str) -> boxscape_core::Loaded {
    let doc = format!("boxscape: \"0.1\"\ntitle: T\n{body}");
    load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new())
}

#[test]
fn old_anchor_value_names_the_new_spelling() {
    let l = run_doc("elements:\n  a:\n    type: box\n    anchor: [centre, start]\n");
    assert!(
        l.diagnostics
            .iter()
            .map(|d| (d.code.clone(), d.hint.clone().unwrap_or_default()))
            .collect::<Vec<_>>()
            .iter()
            .any(|(_, h)| h.starts_with("Spelling is en-US: use 'center'")),
        "{:?}",
        l.diagnostics
            .iter()
            .map(|d| (d.code.clone(), d.hint.clone().unwrap_or_default()))
            .collect::<Vec<_>>()
    );
}
