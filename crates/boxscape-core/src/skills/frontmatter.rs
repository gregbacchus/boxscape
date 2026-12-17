//! `SKILL.md` frontmatter: flat `name`, `description`, and an optional `metadata` map (contracts/skill-format.md rule 2).
use super::SkillName;
use crate::limits::Limits;
use crate::yaml::{self, Kind, Node};

/// The parsed frontmatter of a skill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frontmatter {
    /// The skill name.
    pub name: String,
    /// What the skill does and when to use it (1 to 1024 characters).
    pub description: String,
    /// Optional `metadata` scalars in document order.
    pub metadata: Vec<(String, String)>,
}

/// Longest allowed description.
pub const MAX_DESCRIPTION: usize = 1024;

/// Splits `text` into the frontmatter source and the body after the closing fence.
fn split(text: &str) -> Result<(&str, &str), String> {
    let rest = text
        .strip_prefix("---\n")
        .ok_or("the file must start with a `---` frontmatter fence")?;
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end_matches(['\n', '\r']) == "---" {
            let front = rest.get(..offset).unwrap_or("");
            let body = rest.get(offset + line.len()..).unwrap_or("");
            return Ok((front, body));
        }
        offset += line.len();
    }
    Err("the frontmatter has no closing `---` fence".into())
}

fn scalar(node: &Node, key: &str) -> Result<String, String> {
    match &node.kind {
        Kind::Scalar { value, .. } => Ok(value.clone()),
        Kind::Null => Ok(String::new()),
        _ => Err(format!("`{key}` must be a plain string")),
    }
}

/// Parses frontmatter and returns it with the body that follows.
///
/// # Errors
/// A message naming what is wrong (missing fence, missing or invalid `name` or `description`,
/// an unknown key, `allowed-tools`).
pub fn parse(text: &str) -> Result<(Frontmatter, &str), String> {
    let (front, body) = split(text)?;
    let parsed = yaml::parse(front.as_bytes(), &Limits::default());
    if let Some(d) = parsed.diagnostics.first() {
        return Err(format!("frontmatter is not valid YAML here: {}", d.message));
    }
    let Kind::Map(entries) = &parsed.node.kind else {
        return Err("frontmatter must be a mapping with `name` and `description`".into());
    };
    let (mut name, mut description, mut metadata) = (None, None, Vec::new());
    for entry in entries {
        match entry.key.as_str() {
            "name" => name = Some(scalar(&entry.value, "name")?),
            "description" => description = Some(scalar(&entry.value, "description")?),
            "metadata" => {
                if let Kind::Map(items) = &entry.value.kind {
                    for item in items {
                        metadata.push((item.key.clone(), scalar(&item.value, &item.key)?));
                    }
                } else {
                    return Err("`metadata` must be a mapping of strings".into());
                }
            }
            "allowed-tools" => {
                return Err(
                    "`allowed-tools` is not allowed in shipped skills (MCP hosts ignore it)".into(),
                );
            }
            other => return Err(format!("unknown frontmatter key `{other}`")),
        }
    }
    let name = name.ok_or("frontmatter is missing `name`")?;
    SkillName::new(&name).map_err(|e| format!("invalid `name`: {e}"))?;
    let description = description.ok_or("frontmatter is missing `description`")?;
    if description.is_empty() {
        return Err("`description` must not be empty".into());
    }
    if description.chars().count() > MAX_DESCRIPTION {
        return Err(format!(
            "`description` is longer than {MAX_DESCRIPTION} characters"
        ));
    }
    Ok((
        Frontmatter {
            name,
            description,
            metadata,
        },
        body,
    ))
}
