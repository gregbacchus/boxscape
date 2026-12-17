//! Content checks for shipped skills, used by the test suites and `cargo xtask` (INV-K2, K3).
//!
//! Every check works on a [`FileSet`] so tests can feed deliberately broken fixtures.
use std::collections::{BTreeMap, BTreeSet};

use super::{MARKER_FILE, SkillName, SkillPath, examples, frontmatter};
use crate::{Limits, resolver::InMemoryResolver};

/// `(path, bytes)` entries, paths relative to the `skills/` directory (`<skill>/<file>`).
pub type FileSet<'a> = Vec<(&'a str, &'a [u8])>;

/// A content problem, with enough location to fix it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The skill folder.
    pub skill: String,
    /// The file, relative to `skills/`.
    pub path: String,
    /// 1-based line, or 0 when the problem is about the whole file or skill.
    pub line: u32,
    /// What is wrong and how to fix it.
    pub message: String,
}

impl Problem {
    fn new(skill: &str, path: &str, line: u32, message: impl Into<String>) -> Self {
        Self {
            skill: skill.into(),
            path: path.into(),
            line,
            message: message.into(),
        }
    }
}

/// Most lines a `SKILL.md` may have.
pub const MAX_SKILL_LINES: usize = 500;
/// Most files a skill may have (MCP skills extension limit).
pub const MAX_FILES: usize = 512;
/// Soft size cap per skill, in bytes.
pub const MAX_SKILL_BYTES: usize = 512 * 1024;

/// Validates the embedded skills.
#[must_use]
pub fn validate_shipped() -> Vec<Problem> {
    validate_files(&super::embedded_files())
}

fn by_skill<'a>(files: &'a FileSet<'a>) -> BTreeMap<&'a str, Vec<(&'a str, &'a [u8])>> {
    let mut grouped: BTreeMap<&str, Vec<(&str, &[u8])>> = BTreeMap::new();
    for (path, bytes) in files {
        let folder = path.split('/').next().unwrap_or(path);
        let rest = path.split_once('/').map_or("", |(_, r)| r);
        grouped.entry(folder).or_default().push((rest, bytes));
    }
    grouped
}

/// Structural validity of a set of skills (INV-K2).
#[must_use]
pub fn validate_files(files: &FileSet<'_>) -> Vec<Problem> {
    let mut out = Vec::new();
    for (folder, entries) in by_skill(files) {
        if let Err(e) = SkillName::new(folder) {
            out.push(Problem::new(folder, folder, 0, e));
        }
        let Some((_, main)) = entries.iter().find(|(p, _)| *p == "SKILL.md") else {
            out.push(Problem::new(folder, folder, 0, "the skill has no SKILL.md"));
            continue;
        };
        let main_path = format!("{folder}/SKILL.md");
        match std::str::from_utf8(main) {
            Err(_) => out.push(Problem::new(folder, &main_path, 0, "SKILL.md is not UTF-8")),
            Ok(text) => {
                match frontmatter::parse(text) {
                    Err(e) => out.push(Problem::new(folder, &main_path, 1, e)),
                    Ok((fm, _)) if fm.name != folder => out.push(Problem::new(
                        folder,
                        &main_path,
                        2,
                        format!(
                            "frontmatter name `{}` does not equal folder `{folder}`",
                            fm.name
                        ),
                    )),
                    Ok(_) => {}
                }
                let lines = text.lines().count();
                if lines >= MAX_SKILL_LINES {
                    out.push(Problem::new(
                        folder,
                        &main_path,
                        0,
                        format!("SKILL.md has {lines} lines; keep it under {MAX_SKILL_LINES} lines and move detail to references/"),
                    ));
                }
            }
        }
        if entries.len() > MAX_FILES {
            out.push(Problem::new(
                folder,
                folder,
                0,
                format!("the skill has more than {MAX_FILES} files"),
            ));
        }
        let total: usize = entries.iter().map(|(_, b)| b.len()).sum();
        if total > MAX_SKILL_BYTES {
            out.push(Problem::new(
                folder,
                folder,
                0,
                format!("the skill exceeds {} KiB", MAX_SKILL_BYTES / 1024),
            ));
        }
        let mut lowered: BTreeMap<String, &str> = BTreeMap::new();
        for (rel, _) in &entries {
            let full = format!("{folder}/{rel}");
            if let Err(e) = SkillPath::new(rel) {
                out.push(Problem::new(folder, &full, 0, e));
            }
            if *rel == MARKER_FILE {
                out.push(Problem::new(
                    folder,
                    &full,
                    0,
                    format!("`{MARKER_FILE}` is a reserved file name"),
                ));
            }
            if let Some(prev) = lowered.insert(rel.to_lowercase(), rel) {
                if prev != *rel {
                    out.push(Problem::new(
                        folder,
                        &full,
                        0,
                        format!("`{prev}` and `{rel}` differ only by case"),
                    ));
                }
            }
        }
    }
    out
}

/// A fenced code block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fence {
    /// The language token (first word of the info string).
    pub lang: String,
    /// `key=value` tokens of the info string.
    pub attrs: BTreeMap<String, String>,
    /// The block content, each line newline-terminated.
    pub body: String,
    /// 1-based line of the opening fence.
    pub line: u32,
}

impl Fence {
    /// The value of an info-string attribute.
    #[must_use]
    pub fn attr(&self, key: &str) -> Option<&str> {
        self.attrs.get(key).map(String::as_str)
    }
    /// Diagnostic codes named by `expect=`.
    #[must_use]
    pub fn expect(&self) -> Vec<String> {
        self.attr("expect")
            .map(|v| {
                v.split(',')
                    .map(str::to_string)
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// Finds the backtick-fenced blocks of a Markdown file. Indented fences are ignored.
///
/// # Errors
/// A message for a `~~~` fence or a fence that is never closed.
pub fn fences(text: &str) -> Result<Vec<Fence>, String> {
    let mut out = Vec::new();
    let mut open: Option<(Fence, u32)> = None;
    for (index, line) in text.lines().enumerate() {
        let number = u32::try_from(index + 1).unwrap_or(u32::MAX);
        if let Some((fence, _)) = &mut open {
            if line.trim_end() == "```" {
                if let Some((done, _)) = open.take() {
                    out.push(done);
                }
            } else {
                fence.body.push_str(line);
                fence.body.push('\n');
            }
        } else if line.starts_with("~~~") {
            return Err(format!(
                "line {number}: `~~~` fences are not supported; use backticks"
            ));
        } else if let Some(info) = line.strip_prefix("```") {
            let mut words = info.split_whitespace();
            let lang = words.next().unwrap_or("").to_string();
            let attrs = words
                .filter_map(|w| w.split_once('='))
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();
            open = Some((
                Fence {
                    lang,
                    attrs,
                    body: String::new(),
                    line: number,
                },
                number,
            ));
        }
    }
    match open {
        Some((fence, _)) => Err(format!("line {}: the fence is never closed", fence.line)),
        None => Ok(out),
    }
}

/// True when `body` is a boxscape diagram (its first key is `boxscape:`).
fn is_diagram(body: &str) -> bool {
    body.lines()
        .map(str::trim_end)
        .find(|l| !l.is_empty() && !l.starts_with('#'))
        .is_some_and(|l| l.starts_with("boxscape:"))
}

/// Loads and resolves a diagram and returns every diagnostic as `(code, message)`.
fn diagnostics_of(text: &str) -> (Vec<(String, String)>, Option<String>, bool) {
    let limits = Limits::default();
    let loaded = crate::load(text.as_bytes(), &limits, &InMemoryResolver::new());
    let mut all: Vec<(String, String)> = loaded
        .diagnostics
        .iter()
        .map(|d| (d.code.clone(), d.message.clone()))
        .collect();
    let valid = loaded.is_valid();
    if valid {
        let resolution = crate::geom::resolve(&loaded, &limits);
        for d in resolution.diagnostics {
            let entry = (d.code.clone(), d.message);
            if !all.contains(&entry) {
                all.push(entry);
            }
        }
    }
    let canonical = crate::canon::canonicalize(&loaded);
    (all, canonical, valid)
}

/// Checks one diagram: no diagnostics and canonical, or exactly the `expect` codes (INV-K3).
#[must_use]
pub fn check_diagram_text(text: &str, expect: &[String]) -> Vec<String> {
    let (diagnostics, canonical, valid) = diagnostics_of(text);
    let mut problems = Vec::new();
    let produced: BTreeSet<&str> = diagnostics.iter().map(|(c, _)| c.as_str()).collect();
    let wanted: BTreeSet<&str> = expect.iter().map(String::as_str).collect();
    for (code, message) in &diagnostics {
        if !wanted.contains(code.as_str()) {
            problems.push(format!(
                "produced {code} ({message}) which is not in expect="
            ));
        }
    }
    for code in wanted.difference(&produced) {
        problems.push(format!(
            "expected {code} but the diagram did not produce it"
        ));
    }
    if valid {
        match canonical {
            Some(c) if c == text => {}
            Some(_) => problems.push(
                "is not in canonical form (rewrite it with the canonical property order)".into(),
            ),
            None => problems.push("could not be canonicalized".into()),
        }
    }
    problems
}

fn is_example_path(path: &str) -> bool {
    path.contains("/examples/") && path.ends_with(".boxscape.yaml")
}

/// Checks every diagram fence in Markdown files and every example file.
#[must_use]
pub fn check_diagrams(files: &FileSet<'_>) -> Vec<Problem> {
    let mut out = Vec::new();
    let mut titles: BTreeMap<String, String> = BTreeMap::new();
    for (path, bytes) in files {
        let skill = path.split('/').next().unwrap_or(path);
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        if std::path::Path::new(path)
            .extension()
            .is_some_and(|e| e == "md")
        {
            match fences(text) {
                Err(e) => out.push(Problem::new(skill, path, 0, e)),
                Ok(list) => {
                    for fence in list
                        .iter()
                        .filter(|f| f.lang == "yaml" && is_diagram(&f.body))
                    {
                        for message in check_diagram_text(&fence.body, &fence.expect()) {
                            out.push(Problem::new(skill, path, fence.line, message));
                        }
                    }
                }
            }
        } else if is_example_path(path) {
            match examples::parse_header(text) {
                Err(e) => out.push(Problem::new(skill, path, 1, e)),
                Ok(header) => {
                    if let Some(other) =
                        titles.insert(header.title.to_lowercase(), (*path).to_string())
                    {
                        out.push(Problem::new(
                            skill,
                            path,
                            1,
                            format!("title `{}` is already used by {other}", header.title),
                        ));
                    }
                    for message in check_diagram_text(text, &header.expect) {
                        out.push(Problem::new(skill, path, 1, message));
                    }
                }
            }
        }
    }
    out
}

/// Checks the diagrams of the embedded skills.
#[must_use]
pub fn check_shipped_diagrams() -> Vec<Problem> {
    check_diagrams(&super::embedded_files())
}

/// The canonical text of a diagram, or `None` when it has errors.
#[must_use]
pub fn canonical_of(text: &str) -> Option<String> {
    diagnostics_of(text).1
}

/// Rewrites every diagram fence of a Markdown file into canonical form (fences with errors, and
/// fences that expect diagnostics but do not load, are left alone). Used by the bless workflow.
#[must_use]
pub fn bless_markdown(text: &str) -> Option<String> {
    let found = fences(text).ok()?;
    let mut out = text.to_string();
    for fence in found
        .iter()
        .filter(|f| f.lang == "yaml" && is_diagram(&f.body))
    {
        if let Some(canonical) = canonical_of(&fence.body) {
            if canonical != fence.body {
                out = out.replacen(&fence.body, &canonical, 1);
            }
        }
    }
    Some(out)
}
