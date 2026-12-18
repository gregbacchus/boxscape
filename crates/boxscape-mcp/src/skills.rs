//! The MCP skills extension (`io.modelcontextprotocol/skills`) over the skills embedded in
//! `boxscape-core`. Pure request handlers: no filesystem, network, or stdout access (FR-026).
use std::collections::BTreeMap;

use boxscape_core::skills::{self, SkillsError};
use rmcp::{
    ErrorData as McpError,
    model::{
        CacheScope, GetSkillResult, ListSkillsResult, ReadResourceDirectoryResult,
        ReadResourceResult, Resource, ResourceContents, Skill, SkillFrontmatter, SkillResource,
        SkillResources,
    },
};
use serde_json::json;

/// Server instructions: where the skills are and how to reach them.
pub const INSTRUCTIONS: &str = "boxscape draws diagrams from YAML. Built-in how-to skills explain the format, layout and common mistakes. Start with the draw-diagram skill: read resource skill://draw-diagram/SKILL.md, or call the get_skill tool with name draw-diagram (clients without skill support). Call find_example to find a worked example.";

/// Cache lifetime for every skills result: content is fixed for the life of the binary.
const TTL_MS: u64 = 86_400_000;
const DIRECTORY_MIME: &str = "inode/directory";

/// `skill://<name>/<path>`.
#[must_use]
pub fn uri(name: &str, path: &str) -> String {
    format!("skill://{name}/{path}")
}

fn to_mcp(skill: &skills::Skill) -> Skill {
    let name = skill.name().as_str();
    let fm = skill.frontmatter();
    let mut frontmatter = SkillFrontmatter::new(name, &fm.description);
    if !fm.metadata.is_empty() {
        let map: serde_json::Map<String, serde_json::Value> = fm
            .metadata
            .iter()
            .map(|(k, v)| (k.clone(), json!(v)))
            .collect();
        frontmatter = frontmatter.with_field("metadata", map);
    }
    let files = skill
        .files()
        .iter()
        .map(|f| SkillResource::new(uri(name, f.path().as_str()), f.digest().as_str(), f.size()))
        .collect();
    Skill::new(
        uri(name, "SKILL.md"),
        frontmatter,
        SkillResources::Files(files),
    )
}

/// `skills/list`: every skill in one page (an entry's resource set must not be split).
#[must_use]
pub fn list_skills() -> ListSkillsResult {
    let mut result = ListSkillsResult::with_all_items(skills::list().iter().map(to_mcp).collect());
    result.ttl_ms = Some(TTL_MS);
    result.cache_scope = Some(CacheScope::Public);
    result
}

/// A URI cut to a length that is safe to echo in an error message.
fn shown(uri: &str) -> String {
    const MAX: usize = 120;
    if uri.chars().count() <= MAX {
        uri.to_string()
    } else {
        let head: String = uri.chars().take(MAX).collect();
        format!("{head}...")
    }
}

fn split_uri(uri: &str) -> Option<(&str, &str)> {
    let rest = uri.strip_prefix("skill://")?;
    Some(rest.split_once('/').unwrap_or((rest, "")))
}

/// `skills/get`.
///
/// # Errors
/// `-32602` when `uri` is not the `SKILL.md` of a shipped skill.
pub fn get_skill(uri_text: &str) -> Result<GetSkillResult, McpError> {
    let found = split_uri(uri_text)
        .filter(|(_, path)| *path == "SKILL.md")
        .and_then(|(name, _)| skills::get(name).ok());
    let skill = found.ok_or_else(|| {
        McpError::invalid_params(format!("No skill is served at {}", shown(uri_text)), None)
    })?;
    let mut result = GetSkillResult::new(to_mcp(skill));
    result.ttl_ms = Some(TTL_MS);
    result.cache_scope = Some(CacheScope::Public);
    Ok(result)
}

fn file_resource(skill: &skills::Skill, file: &skills::SkillFile) -> Resource {
    let name = skill.name().as_str();
    let path = file.path().as_str();
    let resource = if path == "SKILL.md" {
        Resource::new(uri(name, path), name).with_description(skill.description())
    } else {
        Resource::new(uri(name, path), path.rsplit('/').next().unwrap_or(path))
    };
    resource
        .with_mime_type(file.media_type())
        .with_size(file.size())
}

/// `resources/list`: every file of every skill.
#[must_use]
pub fn resources() -> Vec<Resource> {
    skills::list()
        .iter()
        .flat_map(|s| s.files().iter().map(move |f| file_resource(s, f)))
        .collect()
}

/// `resources/read` for a skill file.
///
/// # Errors
/// `-32602` when `uri_text` is not a shipped skill file.
pub fn read_resource(uri_text: &str) -> Result<ReadResourceResult, McpError> {
    let found = split_uri(uri_text).and_then(|(name, path)| skills::file(name, path).ok());
    let file = found.ok_or_else(|| {
        McpError::invalid_params(
            format!("No skill file is served at {}", shown(uri_text)),
            None,
        )
    })?;
    Ok(ReadResourceResult::new(vec![
        ResourceContents::text(file.text(), uri_text).with_mime_type(file.media_type()),
    ]))
}

/// `resources/directory/read`: the direct children of a directory inside a skill.
///
/// # Errors
/// `-32602` when `uri_text` is not a directory of a shipped skill.
pub fn read_directory(uri_text: &str) -> Result<ReadResourceDirectoryResult, McpError> {
    let not_dir = || {
        McpError::invalid_params(
            format!("{} is not a directory resource.", shown(uri_text)),
            None,
        )
    };
    let (name, dir) = split_uri(uri_text).ok_or_else(not_dir)?;
    let dir = dir.trim_end_matches('/');
    let skill = skills::get(name).map_err(|_| not_dir())?;
    let prefix = if dir.is_empty() {
        String::new()
    } else {
        format!("{dir}/")
    };
    let mut children: BTreeMap<String, Resource> = BTreeMap::new();
    for file in skill.files() {
        let Some(rest) = file.path().as_str().strip_prefix(prefix.as_str()) else {
            continue;
        };
        match rest.split_once('/') {
            Some((segment, _)) => {
                let child = format!("{prefix}{segment}");
                children.entry(child.clone()).or_insert_with(|| {
                    Resource::new(uri(name, &child), segment).with_mime_type(DIRECTORY_MIME)
                });
            }
            None => {
                children.insert(file.path().as_str().to_string(), file_resource(skill, file));
            }
        }
    }
    if children.is_empty() {
        return Err(not_dir());
    }
    let mut result = ReadResourceDirectoryResult::with_all_items(children.into_values().collect());
    result.ttl_ms = Some(TTL_MS);
    result.cache_scope = Some(CacheScope::Public);
    Ok(result)
}

/// Input of the `get_skill` tool.
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GetSkillInput {
    /// Skill name, for example `draw-diagram`. Omit to list the skills.
    pub name: Option<String>,
    /// File inside the skill, for example `references/layout.md`. Defaults to `SKILL.md`.
    pub path: Option<String>,
}

/// The structured result and text for the `get_skill` tool.
///
/// # Errors
/// The [`SkillsError`] to report as a structured tool error.
pub fn get_skill_tool(input: &GetSkillInput) -> Result<(serde_json::Value, String), SkillsError> {
    match (&input.name, &input.path) {
        (None, None) => Ok((skills::view::list_value(), skills::view::list_text())),
        (None, Some(_)) => Err(SkillsError::NotFound {
            name: String::new(),
        }),
        (Some(name), path) => {
            let path = path.as_deref().unwrap_or("SKILL.md");
            let value = skills::view::show_value(name, path)?;
            let text = skills::file(name, path)?.text().to_string();
            Ok((value, text))
        }
    }
}

/// Input of the `find_example` tool.
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FindExampleInput {
    /// Words describing the diagram, 1 to 200 characters, for example `swim lane with labeled connectors`.
    pub query: String,
    /// Only examples of this skill.
    pub skill: Option<String>,
    /// Only examples with this tag.
    pub tag: Option<String>,
    /// Most matches to return, 1 to 20 (default 5).
    pub limit: Option<usize>,
    /// Include each match's full file content (default false).
    pub include_content: Option<bool>,
}

/// The structured result and text for the `find_example` tool.
///
/// # Errors
/// The [`SkillsError`] to report as a structured tool error.
pub fn find_example_tool(
    input: &FindExampleInput,
) -> Result<(serde_json::Value, String), SkillsError> {
    let options = skills::examples::FindOptions {
        skill: input.skill.clone(),
        tag: input.tag.clone(),
        limit: input.limit.unwrap_or(skills::examples::DEFAULT_LIMIT),
        include_content: input.include_content.unwrap_or(false),
    };
    let result = skills::examples::find(&input.query, &options)?;
    Ok((
        skills::examples::result_value(&result),
        skills::examples::result_text(&result),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_oversized_uri_is_not_echoed_in_full() {
        let uri = format!("skill://{}", "a".repeat(100_000));
        let message = get_skill(&uri).err().map(|e| e.message.to_string());
        assert!(
            message.is_some_and(|m| m.len() < 400),
            "error message must stay short"
        );
    }
}
