//! Example metadata: the leading `# title:`, `# description:`, `# tags:` (and optional `# expect:`)
//! comment block of an example file (contracts/skill-format.md rule 6).

/// The parsed header of an example file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    /// Short unique title.
    pub title: String,
    /// One or two sentences.
    pub description: String,
    /// Sorted, deduplicated, lowercase tags (1 to 8).
    pub tags: Vec<String>,
    /// Diagnostic codes the file must produce, sorted.
    pub expect: Vec<String>,
}

fn list(value: &str) -> Vec<String> {
    let mut items: Vec<String> = value
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    items.sort();
    items.dedup();
    items
}

/// Parses the header of an example file.
///
/// # Errors
/// A message naming the missing or invalid field.
pub fn parse_header(text: &str) -> Result<Header, String> {
    let (mut title, mut description, mut tags, mut expect) = (None, None, None, Vec::new());
    for line in text.lines() {
        let Some(comment) = line.strip_prefix('#') else {
            break;
        };
        let comment = comment.trim();
        if let Some(v) = comment.strip_prefix("title:") {
            title = Some(v.trim().to_string());
        } else if let Some(v) = comment.strip_prefix("description:") {
            description = Some(v.trim().to_string());
        } else if let Some(v) = comment.strip_prefix("tags:") {
            tags = Some(list(v));
        } else if let Some(v) = comment.strip_prefix("expect:") {
            expect = list(v);
        }
    }
    let title = title
        .filter(|t| !t.is_empty())
        .ok_or("missing `# title:` header line")?;
    let description = description
        .filter(|t| !t.is_empty())
        .ok_or("missing `# description:` header line")?;
    let tags = tags
        .filter(|t| !t.is_empty())
        .ok_or("missing `# tags:` header line")?;
    if tags.len() > 8 {
        return Err("`# tags:` lists more than 8 tags".into());
    }
    if let Some(bad) = tags.iter().find(|t| {
        t.is_empty()
            || !t
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    }) {
        return Err(format!(
            "tag `{bad}` must be lowercase letters, digits and hyphens"
        ));
    }
    Ok(Header {
        title,
        description,
        tags,
        expect,
    })
}

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::sync::OnceLock;

use serde_json::{Value, json};

use super::SkillsError;
use super::check::FileSet;

/// One example file with its header metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Example {
    /// Owning skill.
    pub skill: String,
    /// Path inside the skill, for example `examples/decision-diamond.boxscape.yaml`.
    pub path: String,
    /// Unique title.
    pub title: String,
    /// One or two sentences.
    pub description: String,
    /// Sorted lowercase tags.
    pub tags: Vec<String>,
    /// Diagnostic codes the file must produce.
    pub expect: Vec<String>,
}

/// Default number of matches.
pub const DEFAULT_LIMIT: usize = 5;
/// Largest allowed `limit`.
pub const MAX_LIMIT: usize = 20;
/// Longest allowed query, in characters.
pub const MAX_QUERY: usize = 200;

/// Options of a search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindOptions {
    /// Only examples of this skill.
    pub skill: Option<String>,
    /// Only examples with this tag.
    pub tag: Option<String>,
    /// Most matches to return (1 to 20).
    pub limit: usize,
    /// Include each match's file content.
    pub include_content: bool,
}

impl Default for FindOptions {
    fn default() -> Self {
        Self {
            skill: None,
            tag: None,
            limit: DEFAULT_LIMIT,
            include_content: false,
        }
    }
}

/// A ranked match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleMatch {
    /// Owning skill.
    pub skill: String,
    /// Path inside the skill.
    pub path: String,
    /// Title.
    pub title: String,
    /// Description.
    pub description: String,
    /// Tags.
    pub tags: Vec<String>,
    /// Relevance score (higher is better).
    pub score: u32,
    /// File content, when requested.
    pub content: Option<String>,
}

/// The outcome of a search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindResult {
    /// The query as given.
    pub query: String,
    /// Ranked matches.
    pub matches: Vec<ExampleMatch>,
    /// Advice when nothing matched.
    pub hint: Option<String>,
}

const STOPWORDS: &[&str] = &[
    "a", "an", "and", "for", "from", "in", "into", "of", "on", "onto", "or", "that", "the", "this",
    "to", "with",
];

fn tokens(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|t| t.len() >= 2 && !STOPWORDS.contains(&t.as_str()))
        .map(|t| match t.strip_suffix('s') {
            Some(stem) if t.len() > 3 && !t.ends_with("ss") => stem.to_string(),
            _ => t,
        })
        .collect()
}

fn file_stem(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.strip_suffix(".boxscape.yaml").unwrap_or(name)
}

fn score(example: &Example, query: &[String]) -> u32 {
    let tag_tokens: BTreeSet<String> = example.tags.iter().flat_map(|t| tokens(t)).collect();
    let title: BTreeSet<String> = tokens(&example.title).into_iter().collect();
    let stem: BTreeSet<String> = tokens(file_stem(&example.path)).into_iter().collect();
    let skill: BTreeSet<String> = tokens(&example.skill).into_iter().collect();
    let description: BTreeSet<String> = tokens(&example.description).into_iter().collect();
    let mut total = 0;
    for token in query.iter().collect::<BTreeSet<_>>() {
        total += 5 * u32::from(tag_tokens.contains(token))
            + 3 * u32::from(title.contains(token))
            + 2 * u32::from(stem.contains(token))
            + 2 * u32::from(skill.contains(token))
            + u32::from(description.contains(token));
    }
    if total > 0 && tokens(&example.title) == query {
        total += 100;
    }
    total
}

/// Builds the example index from a set of skill files, skipping files whose header is invalid
/// (the content checks report those).
#[must_use]
pub fn build_index(files: &FileSet<'_>) -> Vec<Example> {
    let mut out = Vec::new();
    for (path, bytes) in files {
        let Some((skill, rest)) = path.split_once('/') else {
            continue;
        };
        if !rest.starts_with("examples/") || !rest.ends_with(".boxscape.yaml") {
            continue;
        }
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        if let Ok(h) = parse_header(text) {
            out.push(Example {
                skill: skill.to_string(),
                path: rest.to_string(),
                title: h.title,
                description: h.description,
                tags: h.tags,
                expect: h.expect,
            });
        }
    }
    out.sort_by(|a, b| (&a.skill, &a.path).cmp(&(&b.skill, &b.path)));
    out
}

/// Every shipped example, ordered by skill then path.
#[must_use]
pub fn index() -> &'static [Example] {
    static INDEX: OnceLock<Vec<Example>> = OnceLock::new();
    INDEX.get_or_init(|| build_index(&super::embedded_files()))
}

/// Searches the shipped examples.
///
/// # Errors
/// [`SkillsError::ExampleQuery`] for an empty or over-long query or a `limit` outside 1 to 20.
pub fn find(query: &str, options: &FindOptions) -> Result<FindResult, SkillsError> {
    find_in(index(), query, options)
}

/// Searches `examples`; see [`find`].
///
/// # Errors
/// [`SkillsError::ExampleQuery`] for an empty or over-long query or a `limit` outside 1 to 20.
pub fn find_in(
    examples: &[Example],
    query: &str,
    options: &FindOptions,
) -> Result<FindResult, SkillsError> {
    let bad = |reason: &str| SkillsError::ExampleQuery {
        reason: reason.to_string(),
    };
    if query.trim().is_empty() {
        return Err(bad("the query is empty"));
    }
    if query.chars().count() > MAX_QUERY {
        return Err(bad("the query is longer than 200 characters"));
    }
    if !(1..=MAX_LIMIT).contains(&options.limit) {
        return Err(bad("the limit must be from 1 to 20"));
    }
    let words = tokens(query);
    let mut ranked: Vec<(u32, &Example)> = examples
        .iter()
        .filter(|e| options.skill.as_ref().is_none_or(|s| &e.skill == s))
        .filter(|e| options.tag.as_ref().is_none_or(|t| e.tags.contains(t)))
        .map(|e| (score(e, &words), e))
        .filter(|(s, _)| *s > 0)
        .collect();
    ranked.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.skill.cmp(&b.1.skill))
            .then_with(|| a.1.path.cmp(&b.1.path))
    });
    ranked.truncate(options.limit);
    let matches: Vec<ExampleMatch> = ranked
        .into_iter()
        .map(|(score, e)| ExampleMatch {
            skill: e.skill.clone(),
            path: e.path.clone(),
            title: e.title.clone(),
            description: e.description.clone(),
            tags: e.tags.clone(),
            score,
            content: options
                .include_content
                .then(|| {
                    super::file(&e.skill, &e.path)
                        .map(|f| f.text().to_string())
                        .ok()
                })
                .flatten(),
        })
        .collect();
    let hint = matches.is_empty().then(|| {
        let tags: BTreeSet<&str> = examples
            .iter()
            .flat_map(|e| e.tags.iter().map(String::as_str))
            .collect();
        format!(
            "No example matched. Try broader words. Available tags: {}.",
            tags.into_iter().collect::<Vec<_>>().join(", ")
        )
    });
    Ok(FindResult {
        query: query.to_string(),
        matches,
        hint,
    })
}

/// The JSON view of a result (`contracts/cli.md`).
#[must_use]
pub fn result_value(result: &FindResult) -> Value {
    let matches: Vec<Value> = result
        .matches
        .iter()
        .map(|m| {
            let mut v = json!({
                "skill": m.skill, "path": m.path, "title": m.title,
                "description": m.description, "tags": m.tags, "score": m.score,
            });
            if let (Some(content), Some(map)) = (&m.content, v.as_object_mut()) {
                map.insert("content".into(), json!(content));
            }
            v
        })
        .collect();
    json!({"schema_version": "1", "query": result.query, "matches": matches, "hint": result.hint})
}

/// The text view: `<score> <skill>/<path> <title>` per match, then each requested content.
#[must_use]
pub fn result_text(result: &FindResult) -> String {
    let mut out = String::new();
    for m in &result.matches {
        let _ = writeln!(out, "{} {}/{} {}", m.score, m.skill, m.path, m.title);
    }
    if let Some(hint) = &result.hint {
        let _ = writeln!(out, "{hint}");
    }
    for m in &result.matches {
        if let Some(content) = &m.content {
            let _ = write!(out, "--- {}/{}\n{content}", m.skill, m.path);
            if !content.ends_with('\n') {
                out.push('\n');
            }
        }
    }
    out
}
