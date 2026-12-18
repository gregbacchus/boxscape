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

fn is_markdown(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|e| e == "md")
}

/// Lines outside fenced code blocks and generated regions, with 1-based line numbers.
fn prose_lines(text: &str) -> Vec<(u32, &str)> {
    let mut inside = false;
    let mut generated = false;
    let mut out = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let number = u32::try_from(index + 1).unwrap_or(u32::MAX);
        if line.starts_with("<!-- boxscape:generated ") {
            generated = true;
        } else if line.starts_with("<!-- /boxscape:generated") {
            generated = false;
        } else if line.starts_with("```") {
            inside = !inside;
        } else if !inside && !generated {
            out.push((number, line));
        }
    }
    out
}

/// Inline code spans of a line.
fn code_spans(line: &str) -> Vec<&str> {
    line.split('`').skip(1).step_by(2).collect()
}

fn known_codes() -> BTreeSet<&'static str> {
    crate::diag::code::ALL
        .iter()
        .map(|(c, _)| *c)
        .chain(super::SkillsError::CODES.iter().copied())
        .collect()
}

fn looks_like_code(span: &str) -> bool {
    span.split_once('.').is_some_and(|(group, name)| {
        !group.is_empty()
            && !name.is_empty()
            && group.bytes().all(|b| b.is_ascii_lowercase())
            && name.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
    })
}

/// Format keys written with a dot that share a prefix with diagnostic groups (`route.via`).
const FORMAT_KEYS: &[&str] = &[
    "route.via",
    "route.exit",
    "route.enter",
    "route.segments",
    "layout.mode",
    "layout.direction",
    "layout.gap",
    "layout.columns",
    "layout.wrap",
    "layout.justify",
    "layout.align",
];

fn is_format_key(span: &str) -> bool {
    FORMAT_KEYS.contains(&span)
        || crate::theme::style::property_forms()
            .iter()
            .any(|(name, _)| *name == span)
}

/// A cited code is checked only when its group is one boxscape uses (so `a.yaml` and
/// `route.stub` are ignored).
fn code_problem(span: &str, known: &BTreeSet<&str>) -> bool {
    looks_like_code(span)
        && !is_format_key(span)
        && span.split_once('.').is_some_and(|(group, _)| {
            known
                .iter()
                .any(|c| c.split_once('.').is_some_and(|(g, _)| g == group))
        })
        && !known.contains(span)
}

/// Every diagnostic code a skill cites (in code spans, `expect=`, `# expect:`) must exist.
#[must_use]
pub fn check_codes(files: &FileSet<'_>) -> Vec<Problem> {
    let known = known_codes();
    let mut out = Vec::new();
    for (path, bytes) in files {
        let skill = path.split('/').next().unwrap_or(path);
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        if is_markdown(path) {
            for (line, content) in prose_lines(text) {
                for span in code_spans(content) {
                    if code_problem(span, &known) {
                        out.push(Problem::new(
                            skill,
                            path,
                            line,
                            format!("cites `{span}`, which is not a diagnostic code"),
                        ));
                    }
                }
            }
            for fence in fences(text).unwrap_or_default() {
                for code in fence.expect() {
                    if !known.contains(code.as_str()) {
                        out.push(Problem::new(
                            skill,
                            path,
                            fence.line,
                            format!("expect={code} is not a diagnostic code"),
                        ));
                    }
                }
            }
        } else if is_example_path(path) {
            if let Ok(header) = examples::parse_header(text) {
                for code in header.expect.iter().filter(|c| !known.contains(c.as_str())) {
                    out.push(Problem::new(
                        skill,
                        path,
                        1,
                        format!("`# expect: {code}` is not a diagnostic code"),
                    ));
                }
            }
        }
    }
    out
}

/// Resolves `target` relative to the directory of `from`; `None` when it escapes the skills root.
fn resolve_link(from: &str, target: &str) -> Option<String> {
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for segment in target.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    Some(parts.join("/"))
}

/// Markdown link targets of a line: `[text](target)`.
fn link_targets(line: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(start) = rest.find("](") {
        let after = rest.get(start + 2..).unwrap_or("");
        let Some(end) = after.find(')') else { break };
        out.push(after.get(..end).unwrap_or(""));
        rest = after.get(end..).unwrap_or("");
    }
    out
}

/// Every relative link must resolve to a shipped file; absolute and escaping links are errors.
#[must_use]
pub fn check_links(files: &FileSet<'_>) -> Vec<Problem> {
    let present: BTreeSet<&str> = files.iter().map(|(p, _)| *p).collect();
    let mut out = Vec::new();
    for (path, bytes) in files.iter().filter(|(p, _)| is_markdown(p)) {
        let skill = path.split('/').next().unwrap_or(path);
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        for (line, content) in prose_lines(text) {
            for raw in link_targets(content) {
                if raw.starts_with('#') || raw.contains("://") || raw.starts_with("mailto:") {
                    continue;
                }
                let target = raw.split('#').next().unwrap_or(raw);
                if target.starts_with('/') || target.contains('\\') {
                    out.push(Problem::new(
                        skill,
                        path,
                        line,
                        format!("link `{raw}` must be a relative path inside the skill set"),
                    ));
                    continue;
                }
                match resolve_link(path, target) {
                    None => out.push(Problem::new(
                        skill,
                        path,
                        line,
                        format!("link `{raw}` leaves the skills directory"),
                    )),
                    Some(resolved) if !present.contains(resolved.as_str()) => {
                        out.push(Problem::new(
                            skill,
                            path,
                            line,
                            format!("link `{raw}` does not resolve to a shipped file"),
                        ));
                    }
                    Some(_) => {}
                }
            }
        }
    }
    out
}

struct Entry<'a> {
    title: &'a str,
    line: u32,
    body: String,
}

fn gotcha_entries(text: &str) -> Option<Vec<Entry<'_>>> {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.iter().position(|l| l.trim_end() == "## Gotchas")?;
    let mut entries: Vec<Entry<'_>> = Vec::new();
    for (offset, line) in lines.iter().enumerate().skip(start + 1) {
        let number = u32::try_from(offset + 1).unwrap_or(u32::MAX);
        if line.starts_with("## ") {
            break;
        }
        if let Some(title) = line.strip_prefix("### ") {
            entries.push(Entry {
                title: title.trim(),
                line: number,
                body: String::new(),
            });
        } else if let Some(entry) = entries.last_mut() {
            entry.body.push_str(line);
            entry.body.push('\n');
        }
    }
    Some(entries)
}

/// The `# expect:` codes of an example file linked from `from` by `target`, if it is one.
fn linked_example_expect(files: &FileSet<'_>, from: &str, target: &str) -> Option<Vec<String>> {
    let resolved = resolve_link(from, target.split('#').next().unwrap_or(target))?;
    let (_, bytes) = files.iter().find(|(p, _)| *p == resolved)?;
    is_example_path(&resolved).then_some(())?;
    examples::parse_header(std::str::from_utf8(bytes).ok()?)
        .ok()
        .map(|h| h.expect)
}

/// Gotchas structure (contracts/skill-format.md rule 11, INV-K8).
#[must_use]
pub fn check_gotchas(files: &FileSet<'_>) -> Vec<Problem> {
    let known = known_codes();
    let mut out = Vec::new();
    for (path, bytes) in files.iter().filter(|(p, _)| p.ends_with("/SKILL.md")) {
        let skill = path.split('/').next().unwrap_or(path);
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        let Some(entries) = gotcha_entries(text) else {
            out.push(Problem::new(
                skill,
                path,
                0,
                "the skill has no `## Gotchas` section",
            ));
            continue;
        };
        for entry in entries {
            let mut problem = |msg: String| {
                out.push(Problem::new(
                    skill,
                    path,
                    entry.line,
                    format!("gotcha `{}` {msg}", entry.title),
                ));
            };
            let cite = entry
                .body
                .lines()
                .find(|l| l.contains("**Cite:**"))
                .map(|l| l.split("**Avoid:**").next().unwrap_or(l));
            let Some(cite) = cite else {
                problem("has no **Cite:** line naming a diagnostic code or `No diagnostic`".into());
                continue;
            };
            if !entry.body.contains("**Avoid:**") {
                problem("has no **Avoid:** paragraph".into());
            }
            let codes: Vec<&str> = code_spans(cite)
                .into_iter()
                .filter(|s| looks_like_code(s))
                .collect();
            let none = cite.to_lowercase().contains("no diagnostic");
            if codes.is_empty() && !none {
                problem("cites no diagnostic code (write `No diagnostic` if none exists)".into());
            }
            let fences = fences(&entry.body).unwrap_or_default();
            let links: Vec<String> = entry
                .body
                .lines()
                .flat_map(link_targets)
                .map(str::to_string)
                .collect();
            let linked: Vec<Vec<String>> = links
                .iter()
                .filter_map(|l| linked_example_expect(files, path, l))
                .collect();
            for code in &codes {
                if !known.contains(code) {
                    problem(format!("cites `{code}`, which is not a diagnostic code"));
                    continue;
                }
                let shown = fences
                    .iter()
                    .any(|f| f.lang == "yaml" && f.expect().iter().any(|c| c == code))
                    || linked.iter().any(|e| e.iter().any(|c| c == code));
                if !shown {
                    problem(format!(
                        "cites `{code}` but nothing in the entry demonstrates it (add a yaml block with `expect={code}` or link an example that expects it)"
                    ));
                }
            }
            let clean = fences
                .iter()
                .any(|f| f.lang == "yaml" && is_diagram(&f.body) && f.expect().is_empty())
                || linked.iter().any(Vec::is_empty);
            if !clean {
                problem("has no clean example showing how to avoid the mistake (a diagram block without `expect=`, or a link to a clean example)".into());
            }
        }
    }
    out
}

/// A `boxscape ...` command line found in a ` ```sh ` block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellCommand {
    /// Skill folder name.
    pub skill: String,
    /// Path of the Markdown file.
    pub path: String,
    /// 1-based line of the command.
    pub line: u32,
    /// The command line, as written.
    pub text: String,
}

/// Every line starting `boxscape ` inside a ` ```sh ` block of the given files (research R8).
#[must_use]
pub fn shell_commands(files: &FileSet<'_>) -> Vec<ShellCommand> {
    let mut out = Vec::new();
    for (path, bytes) in files.iter().filter(|(p, _)| is_markdown(p)) {
        let skill = path.split('/').next().unwrap_or(path);
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        for fence in fences(text).unwrap_or_default() {
            if fence.lang != "sh" {
                continue;
            }
            for (offset, line) in fence.body.lines().enumerate() {
                if line.starts_with("boxscape ") {
                    let n = u32::try_from(offset).unwrap_or(0) + fence.line + 1;
                    out.push(ShellCommand {
                        skill: skill.to_string(),
                        path: (*path).to_string(),
                        line: n,
                        text: line.trim_end().to_string(),
                    });
                }
            }
        }
    }
    out
}

/// Splits a command line into words, honoring single and double quotes (no expansion).
///
/// # Errors
/// A message for an unterminated quote.
pub fn split_command(line: &str) -> Result<Vec<String>, String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut started = false;
    for c in line.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (None, '"' | '\'') => {
                quote = Some(c);
                started = true;
            }
            (None, c) if c.is_whitespace() => {
                if started || !current.is_empty() {
                    words.push(std::mem::take(&mut current));
                    started = false;
                }
            }
            (Some(_) | None, c) => current.push(c),
        }
    }
    if quote.is_some() {
        return Err(format!("unterminated quote in `{line}`"));
    }
    if started || !current.is_empty() {
        words.push(current);
    }
    Ok(words)
}

/// A ` ```json tool=<name> ` block: an example MCP tool call.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolCall {
    /// Skill folder name.
    pub skill: String,
    /// Path of the Markdown file.
    pub path: String,
    /// 1-based line of the opening fence.
    pub line: u32,
    /// The tool name from the info string.
    pub tool: String,
    /// The arguments, or the JSON parse error.
    pub arguments: Result<serde_json::Value, String>,
}

/// Every ` ```json tool=<name> ` block of the given files.
#[must_use]
pub fn tool_calls(files: &FileSet<'_>) -> Vec<ToolCall> {
    let mut out = Vec::new();
    for (path, bytes) in files.iter().filter(|(p, _)| is_markdown(p)) {
        let skill = path.split('/').next().unwrap_or(path);
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        for fence in fences(text).unwrap_or_default() {
            let Some(tool) = fence.attr("tool") else {
                continue;
            };
            if fence.lang != "json" {
                continue;
            }
            out.push(ToolCall {
                skill: skill.to_string(),
                path: (*path).to_string(),
                line: fence.line,
                tool: tool.to_string(),
                arguments: serde_json::from_str(&fence.body).map_err(|e| e.to_string()),
            });
        }
    }
    out
}

/// Checks tool arguments against a flat JSON Schema (`properties`, `required`, scalar and array
/// `type`s): unknown keys, missing required keys and wrong types are reported. Nested schemas are
/// not inspected (the skill examples only use flat arguments).
#[must_use]
pub fn check_tool_arguments(
    schema: &serde_json::Value,
    arguments: &serde_json::Value,
) -> Vec<String> {
    let mut out = Vec::new();
    let Some(args) = arguments.as_object() else {
        return vec!["arguments must be a JSON object".to_string()];
    };
    let empty = serde_json::Map::new();
    let props = schema
        .get("properties")
        .and_then(serde_json::Value::as_object)
        .unwrap_or(&empty);
    for (key, value) in args {
        let Some(prop) = props.get(key) else {
            out.push(format!("unknown argument `{key}`"));
            continue;
        };
        if value.is_null() {
            continue;
        }
        let allowed: Vec<&str> = match prop.get("type") {
            Some(serde_json::Value::String(s)) => vec![s.as_str()],
            Some(serde_json::Value::Array(a)) => {
                a.iter().filter_map(serde_json::Value::as_str).collect()
            }
            _ => continue,
        };
        let ok = allowed.iter().any(|t| match *t {
            "string" => value.is_string(),
            "integer" => value.is_i64() || value.is_u64(),
            "number" => value.is_number(),
            "boolean" => value.is_boolean(),
            "array" => value.is_array(),
            "object" => value.is_object(),
            "null" => value.is_null(),
            _ => true,
        });
        if !ok {
            out.push(format!("argument `{key}` must be {}", allowed.join(" or ")));
        }
    }
    if let Some(required) = schema.get("required").and_then(serde_json::Value::as_array) {
        for key in required.iter().filter_map(serde_json::Value::as_str) {
            if !args.contains_key(key) {
                out.push(format!("missing required argument `{key}`"));
            }
        }
    }
    out
}

/// Generated regions must match what `cargo xtask docs` would write (INV-K5).
#[must_use]
pub fn check_generated(files: &FileSet<'_>) -> Vec<Problem> {
    let mut out = Vec::new();
    for (path, bytes) in files.iter().filter(|(p, _)| is_markdown(p)) {
        let skill = path.split('/').next().unwrap_or(path);
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        match super::generated::regions(text) {
            Err(message) => out.push(Problem::new(skill, path, 0, message)),
            Ok(regions) => {
                for region in regions {
                    match super::generated::generate(&region.name) {
                        None => out.push(Problem::new(
                            skill,
                            path,
                            region.line,
                            format!("unknown generated region `{}`", region.name),
                        )),
                        Some(fresh) if fresh != region.body => out.push(Problem::new(
                            skill,
                            path,
                            region.line,
                            format!(
                                "generated region `{}` is stale; run `cargo xtask docs`",
                                region.name
                            ),
                        )),
                        Some(_) => {}
                    }
                }
            }
        }
    }
    out
}

/// Every content check over a set of skill files.
#[must_use]
pub fn check_all(files: &FileSet<'_>) -> Vec<Problem> {
    let mut out = validate_files(files);
    out.extend(check_diagrams(files));
    out.extend(check_codes(files));
    out.extend(check_links(files));
    out.extend(check_gotchas(files));
    out.extend(check_generated(files));
    out
}

/// Every content check over the embedded skills.
#[must_use]
pub fn check_shipped() -> Vec<Problem> {
    check_all(&super::embedded_files())
}
