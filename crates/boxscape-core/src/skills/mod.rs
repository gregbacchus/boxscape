//! Shipped agent skills: embedded content, listing, lookup, digests, example search and install
//! planning. Pure: no I/O, clock, or environment (INV-D2); the CLI and MCP adapters do the effects.
//!
//! The source of truth is the top-level `skills/` directory, embedded at build time.

pub mod check;
pub mod digest;
pub mod error;
pub mod examples;
pub mod frontmatter;
pub mod generated;
pub mod install;
pub mod view;

use std::collections::BTreeMap;
use std::sync::OnceLock;

pub use digest::{Sha256Digest, digest};
pub use error::SkillsError;
pub use frontmatter::Frontmatter;

include!(concat!(env!("OUT_DIR"), "/skills_embedded.rs"));

/// The entry-point skill, always listed first.
pub const ENTRY_SKILL: &str = "draw-diagram";
/// Name of the install marker file inside an installed skill folder (reserved).
pub const MARKER_FILE: &str = ".boxscape-skill.json";

/// A validated skill name: `^[a-z0-9]+(-[a-z0-9]+)*$`, at most 64 characters.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SkillName(String);

impl SkillName {
    /// Validates `name`.
    ///
    /// # Errors
    /// A message saying what is wrong.
    pub fn new(name: &str) -> Result<Self, String> {
        let ok = !name.is_empty()
            && name.len() <= 64
            && name.split('-').all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            });
        if ok {
            Ok(Self(name.to_string()))
        } else {
            Err(format!(
                "`{name}` is not a valid skill name (lowercase letters, digits and single hyphens, 1 to 64 characters)"
            ))
        }
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A safe relative path inside a skill: `/` separated ASCII, no `.`, `..`, or empty segments.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SkillPath(String);

impl SkillPath {
    /// Validates `path`.
    ///
    /// # Errors
    /// A message saying what is wrong.
    pub fn new(path: &str) -> Result<Self, String> {
        let chars_ok = path
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'/'));
        let segments_ok = !path.is_empty()
            && path
                .split('/')
                .all(|seg| !seg.is_empty() && seg != "." && seg != "..");
        if chars_ok && segments_ok {
            Ok(Self(path.to_string()))
        } else {
            Err(format!("`{path}` is not a safe relative path"))
        }
    }

    /// The path as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One file of a skill.
#[derive(Debug, Clone)]
pub struct SkillFile {
    path: SkillPath,
    bytes: &'static [u8],
}

impl SkillFile {
    /// The path relative to the skill folder.
    #[must_use]
    pub const fn path(&self) -> &SkillPath {
        &self.path
    }
    /// The file content.
    #[must_use]
    pub const fn bytes(&self) -> &'static [u8] {
        self.bytes
    }
    /// The content as UTF-8 text (every shipped file is text).
    #[must_use]
    pub fn text(&self) -> &'static str {
        std::str::from_utf8(self.bytes).unwrap_or("")
    }
    /// The size in bytes.
    #[must_use]
    pub const fn size(&self) -> u64 {
        self.bytes.len() as u64
    }
    /// The content digest.
    #[must_use]
    pub fn digest(&self) -> Sha256Digest {
        digest(self.bytes)
    }
    /// The media type, from the extension.
    #[must_use]
    pub fn media_type(&self) -> &'static str {
        media_type(self.path.as_str())
    }
}

/// The media type for a skill file path.
#[must_use]
pub fn media_type(path: &str) -> &'static str {
    match path.rsplit('.').next() {
        Some("md") => "text/markdown",
        Some("yaml" | "yml") => "application/yaml",
        Some("json") => "application/json",
        _ => "text/plain",
    }
}

/// A shipped skill.
#[derive(Debug, Clone)]
pub struct Skill {
    name: SkillName,
    frontmatter: Frontmatter,
    files: Vec<SkillFile>,
}

impl Skill {
    /// The skill name (equals its folder).
    #[must_use]
    pub const fn name(&self) -> &SkillName {
        &self.name
    }
    /// What the skill does and when to use it.
    #[must_use]
    pub fn description(&self) -> &str {
        &self.frontmatter.description
    }
    /// The parsed frontmatter.
    #[must_use]
    pub const fn frontmatter(&self) -> &Frontmatter {
        &self.frontmatter
    }
    /// Every file, `SKILL.md` first, then by path.
    #[must_use]
    pub fn files(&self) -> &[SkillFile] {
        &self.files
    }
    /// The file at `path`, if present.
    #[must_use]
    pub fn find(&self, path: &str) -> Option<&SkillFile> {
        self.files.iter().find(|f| f.path.as_str() == path)
    }
}

/// Builds skills from a set of `(path, bytes)` entries; invalid skills are skipped (the checks report them).
fn build(files: &[(&str, &'static [u8])]) -> Vec<Skill> {
    let mut grouped: BTreeMap<&str, Vec<(&str, &'static [u8])>> = BTreeMap::new();
    for (path, bytes) in files {
        if let Some((folder, rest)) = path.split_once('/') {
            grouped.entry(folder).or_default().push((rest, bytes));
        }
    }
    let mut skills = Vec::new();
    for (folder, entries) in grouped {
        let Ok(name) = SkillName::new(folder) else {
            continue;
        };
        let Some((_, main)) = entries.iter().find(|(p, _)| *p == "SKILL.md") else {
            continue;
        };
        let Ok(text) = std::str::from_utf8(main) else {
            continue;
        };
        let Ok((frontmatter, _)) = frontmatter::parse(text) else {
            continue;
        };
        if frontmatter.name != folder {
            continue;
        }
        let mut list: Vec<SkillFile> = entries
            .iter()
            .filter_map(|(p, b)| {
                SkillPath::new(p)
                    .ok()
                    .map(|path| SkillFile { path, bytes: b })
            })
            .collect();
        list.sort_by(|a, b| {
            (a.path.as_str() != "SKILL.md", &a.path).cmp(&(b.path.as_str() != "SKILL.md", &b.path))
        });
        skills.push(Skill {
            name,
            frontmatter,
            files: list,
        });
    }
    skills.sort_by(|a, b| {
        (a.name.as_str() != ENTRY_SKILL, &a.name).cmp(&(b.name.as_str() != ENTRY_SKILL, &b.name))
    });
    skills
}

/// Every embedded `(path, bytes)` entry, sorted by path.
#[must_use]
pub fn embedded_files() -> Vec<(&'static str, &'static [u8])> {
    EMBEDDED.to_vec()
}

/// Every shipped skill: `draw-diagram` first, then alphabetical.
#[must_use]
pub fn list() -> &'static [Skill] {
    static SKILLS: OnceLock<Vec<Skill>> = OnceLock::new();
    SKILLS.get_or_init(|| build(EMBEDDED))
}

/// The skill called `name`.
///
/// # Errors
/// [`SkillsError::NotFound`] when there is none.
pub fn get(name: &str) -> Result<&'static Skill, SkillsError> {
    list()
        .iter()
        .find(|s| s.name.as_str() == name)
        .ok_or_else(|| SkillsError::NotFound {
            name: name.to_string(),
        })
}

/// The file `path` of skill `name`.
///
/// # Errors
/// [`SkillsError::NotFound`], [`SkillsError::PathEscape`] for an unsafe path, or
/// [`SkillsError::FileNotFound`].
pub fn file(name: &str, path: &str) -> Result<&'static SkillFile, SkillsError> {
    let skill = get(name)?;
    SkillPath::new(path).map_err(|_| SkillsError::PathEscape {
        path: path.to_string(),
    })?;
    skill.find(path).ok_or_else(|| SkillsError::FileNotFound {
        skill: name.to_string(),
        path: path.to_string(),
    })
}
