//! The `skills.*` error family (contracts/errors.md in specs/007-agent-skills).
use serde_json::{Value, json};

/// A failure of a skills operation, with a stable machine code and a hint for the caller.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum SkillsError {
    /// No skill has that name.
    #[error("no skill is named `{name}`")]
    NotFound {
        /// The requested name.
        name: String,
    },
    /// The skill has no such file.
    #[error("skill `{skill}` has no file `{path}`")]
    FileNotFound {
        /// The skill name.
        skill: String,
        /// The requested path.
        path: String,
    },
    /// A name, file, or target path leaves its root or crosses a symlink.
    #[error("path `{path}` is not a safe relative path inside its root")]
    PathEscape {
        /// The offending path.
        path: String,
    },
    /// Install needs exactly one target.
    #[error("install needs exactly one target")]
    TargetRequired,
    /// `--user` without `--host`.
    #[error("`--user` needs `--host`")]
    HostRequired,
    /// No home directory is known.
    #[error("the home directory is not known")]
    HomeUnknown,
    /// The folder exists but boxscape did not install it.
    #[error("`{skill}` already exists and was not installed by boxscape")]
    Unmanaged {
        /// The skill name.
        skill: String,
    },
    /// The installed folder was edited.
    #[error("`{skill}` was modified after it was installed")]
    Modified {
        /// The skill name.
        skill: String,
    },
    /// The ownership marker is unreadable or names another skill.
    #[error("the install marker of `{skill}` is unreadable or belongs to another skill")]
    BadMarker {
        /// The skill name.
        skill: String,
    },
    /// Export into a non-empty skill folder.
    #[error("`{skill}` already exists and is not empty")]
    NotEmpty {
        /// The skill name.
        skill: String,
    },
    /// An example query or limit is out of range.
    #[error("invalid example query: {reason}")]
    ExampleQuery {
        /// What is wrong.
        reason: String,
    },
    /// A read or write failed.
    #[error("{path}: {message}")]
    Io {
        /// The path involved.
        path: String,
        /// The operating system message.
        message: String,
    },
}

impl SkillsError {
    /// Every code, sorted.
    pub const CODES: &'static [&'static str] = &[
        "skills.bad_marker",
        "skills.example_query",
        "skills.file_not_found",
        "skills.home_unknown",
        "skills.host_required",
        "skills.io",
        "skills.modified",
        "skills.not_empty",
        "skills.not_found",
        "skills.path_escape",
        "skills.target_required",
        "skills.unmanaged",
    ];

    /// The stable machine code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::NotFound { .. } => "skills.not_found",
            Self::FileNotFound { .. } => "skills.file_not_found",
            Self::PathEscape { .. } => "skills.path_escape",
            Self::TargetRequired => "skills.target_required",
            Self::HostRequired => "skills.host_required",
            Self::HomeUnknown => "skills.home_unknown",
            Self::Unmanaged { .. } => "skills.unmanaged",
            Self::Modified { .. } => "skills.modified",
            Self::BadMarker { .. } => "skills.bad_marker",
            Self::NotEmpty { .. } => "skills.not_empty",
            Self::ExampleQuery { .. } => "skills.example_query",
            Self::Io { .. } => "skills.io",
        }
    }

    /// The CLI exit code class: 2 usage, 3 unknown or refused, 4 I/O (INV-C4).
    #[must_use]
    pub const fn exit_class(&self) -> u8 {
        match self {
            Self::TargetRequired | Self::HostRequired | Self::ExampleQuery { .. } => 2,
            Self::HomeUnknown | Self::Io { .. } => 4,
            _ => 3,
        }
    }

    /// How to fix it.
    #[must_use]
    pub fn hint(&self) -> String {
        match self {
            Self::NotFound { .. } => format!(
                "Valid names: {}. Run `boxscape skills list`.",
                super::list()
                    .iter()
                    .map(|s| s.name().as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::FileNotFound { skill, .. } => format!(
                "Files in this skill: {}.",
                super::get(skill).map_or_else(
                    |_| String::from("(unknown skill)"),
                    |s| s
                        .files()
                        .iter()
                        .map(|f| f.path().as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            ),
            Self::PathEscape { .. } => {
                "Use a relative path inside the skill, with no `..`, no leading `/` and no `\\`; target directories must be real directories, not symlinks.".into()
            }
            Self::TargetRequired => {
                "Use exactly one of `--user --host claude|agents`, `--claude <dir>` or `--agents <dir>`.".into()
            }
            Self::HostRequired => "Valid hosts: claude, agents. Example: `--user --host claude`.".into(),
            Self::HomeUnknown => {
                "Set HOME (USERPROFILE on Windows), or use `--claude <dir>` or `--agents <dir>`.".into()
            }
            Self::Unmanaged { .. } => {
                "Re-run with `--force` to replace it, or install into a different directory.".into()
            }
            Self::Modified { .. } => {
                "Re-run with `--force` to replace it, or copy your edits to a differently named skill first.".into()
            }
            Self::BadMarker { .. } => "Re-run with `--force` to replace the folder.".into(),
            Self::NotEmpty { .. } => "Use an empty directory, or `--force`.".into(),
            Self::ExampleQuery { .. } => {
                "Give a query of 1 to 200 characters and a limit from 1 to 20.".into()
            }
            Self::Io { .. } => {
                "Check permissions and free space; nothing was left half-written.".into()
            }
        }
    }

    /// The structured error envelope used for JSON output and MCP tool errors.
    #[must_use]
    pub fn envelope(&self) -> Value {
        let mut error =
            json!({"code": self.code(), "message": self.to_string(), "hint": self.hint()});
        let path = match self {
            Self::PathEscape { path } | Self::Io { path, .. } | Self::FileNotFound { path, .. } => {
                Some(path)
            }
            _ => None,
        };
        if let (Some(path), Some(map)) = (path, error.as_object_mut()) {
            map.insert("path".into(), json!(path));
        }
        json!({"schema_version": "1", "error": error})
    }

    /// One value of every variant, for tests and documentation.
    #[doc(hidden)]
    #[must_use]
    pub fn samples() -> Vec<Self> {
        let s = |v: &str| v.to_string();
        vec![
            Self::NotFound { name: s("nope") },
            Self::FileNotFound {
                skill: s("draw-diagram"),
                path: s("x.md"),
            },
            Self::PathEscape { path: s("../x") },
            Self::TargetRequired,
            Self::HostRequired,
            Self::HomeUnknown,
            Self::Unmanaged {
                skill: s("draw-diagram"),
            },
            Self::Modified {
                skill: s("draw-diagram"),
            },
            Self::BadMarker {
                skill: s("draw-diagram"),
            },
            Self::NotEmpty {
                skill: s("draw-diagram"),
            },
            Self::ExampleQuery { reason: s("empty") },
            Self::Io {
                path: s("/x"),
                message: s("denied"),
            },
        ]
    }
}
