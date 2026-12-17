//! The JSON and text views the CLI prints and the MCP `get_skill` tool returns, so both frontends
//! serve identical content (INV-K1, INV-C5).
use std::fmt::Write as _;

use serde_json::{Value, json};

use super::{ENTRY_SKILL, SkillPath, SkillsError, file, get, list};

/// Number of example files in a skill.
#[must_use]
pub fn example_count(skill: &super::Skill) -> usize {
    skill
        .files()
        .iter()
        .filter(|f| {
            f.path().as_str().starts_with("examples/")
                && f.path().as_str().ends_with(".boxscape.yaml")
        })
        .count()
}

/// `skills list` as JSON.
#[must_use]
pub fn list_value() -> Value {
    let skills: Vec<Value> = list()
        .iter()
        .map(|s| {
            json!({
                "name": s.name().as_str(),
                "description": s.description(),
                "files": s.files().len(),
                "examples": example_count(s),
            })
        })
        .collect();
    json!({"schema_version": "1", "skills": skills})
}

/// `skills list` as text: one `name: description` line per skill.
#[must_use]
pub fn list_text() -> String {
    let mut out = String::new();
    for s in list() {
        out.push_str(s.name().as_str());
        out.push_str(": ");
        out.push_str(s.description());
        out.push('\n');
    }
    out
}

/// Splits `name[/file]` into the skill name and the file path (`SKILL.md` when omitted).
///
/// # Errors
/// [`SkillsError::PathEscape`] when the file part is not a safe relative path.
pub fn parse_target(target: &str) -> Result<(String, String), SkillsError> {
    let (name, rest) = target.split_once('/').unwrap_or((target, ""));
    let path = if rest.is_empty() { "SKILL.md" } else { rest };
    SkillPath::new(path).map_err(|_| SkillsError::PathEscape {
        path: path.to_string(),
    })?;
    Ok((name.to_string(), path.to_string()))
}

/// `skills show <name> --files` as JSON.
///
/// # Errors
/// [`SkillsError::NotFound`] for an unknown skill.
pub fn files_value(name: &str) -> Result<Value, SkillsError> {
    let skill = get(name)?;
    let files: Vec<Value> = skill
        .files()
        .iter()
        .map(|f| {
            json!({
                "path": f.path().as_str(),
                "size": f.size(),
                "digest": f.digest().as_str(),
                "media_type": f.media_type(),
            })
        })
        .collect();
    Ok(json!({"schema_version": "1", "name": skill.name().as_str(), "files": files}))
}

/// `skills show <name> --files` as text: `path<TAB>size<TAB>digest` per line.
///
/// # Errors
/// [`SkillsError::NotFound`] for an unknown skill.
pub fn files_text(name: &str) -> Result<String, SkillsError> {
    let skill = get(name)?;
    let mut out = String::new();
    for f in skill.files() {
        let _ = writeln!(out, "{}\t{}\t{}", f.path().as_str(), f.size(), f.digest());
    }
    Ok(out)
}

/// `skills show <name>[/<file>] --format json` (and the MCP `get_skill` content).
///
/// # Errors
/// The errors of [`file()`].
pub fn show_value(name: &str, path: &str) -> Result<Value, SkillsError> {
    let f = file(name, path)?;
    Ok(json!({
        "schema_version": "1",
        "name": name,
        "path": f.path().as_str(),
        "media_type": f.media_type(),
        "digest": f.digest().as_str(),
        "content": f.text(),
    }))
}

/// The skill every agent should read first.
#[must_use]
pub const fn entry_skill() -> &'static str {
    ENTRY_SKILL
}
