//! The pure planner behind `boxscape skills install` and `export` (research R6, INV-K6, INV-K7).
//!
//! The CLI reads the target folder into a [`TargetState`], asks [`plan`] what to do, and performs
//! the effects. Nothing here touches the file system.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{MARKER_FILE, Skill, SkillName, SkillsError};

/// The marker file written into every installed skill folder: the tool version and the digest of
/// each shipped file, which lets a later run tell untouched files from edited ones.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallMarker {
    /// Marker format version, `"1"`.
    pub schema_version: String,
    /// Always `"boxscape"`.
    pub tool: String,
    /// The boxscape version that installed the skill.
    pub tool_version: String,
    /// The skill folder name.
    pub skill: String,
    /// Relative path to `sha256:<hex>` digest, for every shipped file except the marker.
    pub files: BTreeMap<String, String>,
}

impl InstallMarker {
    /// The marker for a shipped skill.
    #[must_use]
    pub fn new(skill: &Skill, tool_version: &str) -> Self {
        let files = skill
            .files()
            .iter()
            .map(|f| (f.path().as_str().to_string(), f.digest().to_string()))
            .collect();
        Self::from_files(skill.name().as_str(), tool_version, files)
    }

    /// A marker from explicit parts.
    #[must_use]
    pub fn from_files(skill: &str, tool_version: &str, files: BTreeMap<String, String>) -> Self {
        Self {
            schema_version: "1".to_string(),
            tool: "boxscape".to_string(),
            tool_version: tool_version.to_string(),
            skill: skill.to_string(),
            files,
        }
    }

    /// The marker as file bytes: sorted keys, pretty-printed, one trailing newline, no timestamp.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut text = serde_json::to_string_pretty(self).unwrap_or_default();
        text.push('\n');
        text.into_bytes()
    }

    /// Reads a marker.
    ///
    /// # Errors
    /// A message when the bytes are not a boxscape marker.
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let marker: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if marker.tool != "boxscape" || marker.schema_version != "1" {
            return Err("not a boxscape install marker".to_string());
        }
        Ok(marker)
    }
}

/// What the CLI found at `<root>/<skill>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetState {
    /// Nothing is there.
    Absent,
    /// A folder (or a symbolic link) is there.
    Present {
        /// The marker: `None` when there is no marker file, `Some(Err(_))` when it cannot be read.
        marker: Option<Result<InstallMarker, String>>,
        /// Relative path to digest of every file except the marker.
        files: BTreeMap<String, String>,
        /// The skill folder is a symbolic link.
        symlink: bool,
    },
}

/// Whether the plan is for `install` (with a marker) or `export` (plain files).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Write the marker; replace only pristine folders.
    Install,
    /// No marker; refuse any non-empty folder.
    Export,
}

/// Planner options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    /// Replace folders that are not pristine (never a symbolic link).
    pub force: bool,
    /// Install or export.
    pub mode: Mode,
}

/// Why a skill is not written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// A folder without a marker.
    Unmanaged,
    /// Files were edited, added or removed since install.
    Modified,
    /// The marker is unreadable or names another skill.
    BadMarker,
    /// The skill folder is a symbolic link.
    Symlink,
    /// Export into a non-empty folder.
    NotEmpty,
}

impl Reason {
    /// The stable word used in JSON output.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unmanaged => "unmanaged",
            Self::Modified => "modified",
            Self::BadMarker => "bad_marker",
            Self::Symlink => "symlink",
            Self::NotEmpty => "not_empty",
        }
    }
}

impl Reason {
    /// The structured error for a refusal of `skill`.
    #[must_use]
    pub fn error(self, skill: &str) -> SkillsError {
        let skill = skill.to_string();
        match self {
            Self::Unmanaged => SkillsError::Unmanaged { skill },
            Self::Modified => SkillsError::Modified { skill },
            Self::BadMarker => SkillsError::BadMarker { skill },
            Self::Symlink => SkillsError::PathEscape { path: skill },
            Self::NotEmpty => SkillsError::NotEmpty { skill },
        }
    }
}

/// What to do with one skill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Write a new folder.
    Create,
    /// Replace an existing folder.
    Update,
    /// Already up to date.
    Unchanged,
    /// Leave it alone.
    Refuse(Reason),
}

impl Action {
    /// The stable word used in JSON output.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Update => "update",
            Self::Unchanged => "unchanged",
            Self::Refuse(_) => "refuse",
        }
    }
}

/// The plan for one skill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillPlan {
    /// The skill.
    pub skill: SkillName,
    /// What to do.
    pub action: Action,
    /// Relative paths to write (shipped files, and the marker for an install).
    pub write: Vec<String>,
    /// Relative paths in the old folder that the new version no longer ships.
    pub remove: Vec<String>,
}

fn shipped_paths(skill: &Skill, mode: Mode) -> Vec<String> {
    let mut paths: Vec<String> = skill
        .files()
        .iter()
        .map(|f| f.path().as_str().to_string())
        .collect();
    if mode == Mode::Install {
        paths.push(MARKER_FILE.to_string());
    }
    paths
}

fn stale_paths(skill: &Skill, files: &BTreeMap<String, String>) -> Vec<String> {
    files
        .keys()
        .filter(|p| skill.find(p).is_none())
        .cloned()
        .collect()
}

/// Decides what to do with one skill. Pure and deterministic.
#[must_use]
pub fn plan(
    skill: &Skill,
    state: &TargetState,
    options: &Options,
    tool_version: &str,
) -> SkillPlan {
    let name = skill.name().clone();
    let refuse = |reason| SkillPlan {
        skill: name.clone(),
        action: Action::Refuse(reason),
        write: Vec::new(),
        remove: Vec::new(),
    };
    let replace = |files: &BTreeMap<String, String>| SkillPlan {
        skill: name.clone(),
        action: Action::Update,
        write: shipped_paths(skill, options.mode),
        remove: stale_paths(skill, files),
    };
    let TargetState::Present {
        marker,
        files,
        symlink,
    } = state
    else {
        return SkillPlan {
            skill: name,
            action: Action::Create,
            write: shipped_paths(skill, options.mode),
            remove: Vec::new(),
        };
    };
    if *symlink {
        return refuse(Reason::Symlink);
    }
    if options.mode == Mode::Export {
        return if files.is_empty() && marker.is_none() {
            SkillPlan {
                skill: name,
                action: Action::Create,
                write: shipped_paths(skill, options.mode),
                remove: Vec::new(),
            }
        } else if options.force {
            replace(files)
        } else {
            refuse(Reason::NotEmpty)
        };
    }
    if marker.is_none() && files.is_empty() {
        // An empty folder holds nothing to lose: install into it.
        return SkillPlan {
            skill: name,
            action: Action::Create,
            write: shipped_paths(skill, options.mode),
            remove: Vec::new(),
        };
    }
    let problem = match marker {
        None => Some(Reason::Unmanaged),
        Some(Err(_)) => Some(Reason::BadMarker),
        Some(Ok(m)) if m.skill != skill.name().as_str() => Some(Reason::BadMarker),
        Some(Ok(m)) if m.files != *files => Some(Reason::Modified),
        Some(Ok(_)) => None,
    };
    if let Some(reason) = problem {
        return if options.force {
            replace(files)
        } else {
            refuse(reason)
        };
    }
    let current = InstallMarker::new(skill, tool_version).files;
    if *files == current {
        SkillPlan {
            skill: name,
            action: Action::Unchanged,
            write: Vec::new(),
            remove: Vec::new(),
        }
    } else {
        replace(files)
    }
}

/// The state a folder would be in after the plan is carried out: a model of the effects, used by
/// tests. `None` when the plan leaves the folder as it was (unchanged or refused).
#[must_use]
pub fn apply_plan(
    skill: &Skill,
    plan: &SkillPlan,
    tool_version: &str,
    mode: Mode,
) -> Option<TargetState> {
    match plan.action {
        Action::Create | Action::Update => {
            let marker = InstallMarker::new(skill, tool_version);
            Some(TargetState::Present {
                files: marker.files.clone(),
                marker: (mode == Mode::Install).then_some(Ok(marker)),
                symlink: false,
            })
        }
        Action::Unchanged | Action::Refuse(_) => None,
    }
}
