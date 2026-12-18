//! `boxscape skills ...`: list, read, search and install the skills shipped in the binary.
use std::io::{self, Write};

use std::path::PathBuf;

use boxscape_core::skills::{
    self, SkillsError, examples,
    install::{Action, Mode, Options},
    view,
};
use clap::{Subcommand, ValueEnum};

use crate::skills_install::{self as fsx, Host, Outcome, Target};

/// Output format of the skills commands.
#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Format {
    /// Plain text (raw file content for `show`).
    Text,
    /// A versioned JSON document (`schema_version`).
    Json,
}

#[derive(Subcommand)]
pub enum SkillsCommand {
    /// List the built-in skills: how-to guides for drawing diagrams, written for AI agents.
    ///
    /// Start with `draw-diagram`. Text output is one `name: description` line per skill;
    /// `--format json` adds file and example counts.
    #[command(after_help = "Example: boxscape skills list --format json")]
    List {
        /// text (default) or json.
        #[arg(long, value_enum, default_value = "text")]
        format: Format,
    },
    /// Search the worked examples in all skills by what they show.
    ///
    /// Use it when you know what you want to draw ("decision diamond", "swim lane", "badge") but
    /// not which skill has an example. Prints ranked matches; `--content` includes each file so
    /// you can copy and adapt it. No match is not an error: the hint lists the available tags.
    #[command(
        after_help = "Example: boxscape skills examples \"swim lane with labeled connectors\" --content"
    )]
    Examples {
        /// Words describing the diagram, 1 to 200 characters.
        query: String,
        /// Only examples of this skill.
        #[arg(long)]
        skill: Option<String>,
        /// Only examples with this tag.
        #[arg(long)]
        tag: Option<String>,
        /// Most matches to return, 1 to 20.
        #[arg(long, default_value_t = 5)]
        limit: usize,
        /// Include each example's full file content.
        #[arg(long)]
        content: bool,
        /// text (default) or json.
        #[arg(long, value_enum, default_value = "text")]
        format: Format,
    },
    /// Print a skill's SKILL.md, one of its files, or its file list.
    ///
    /// Give `<name>` for the SKILL.md, or `<name>/<file>` for a reference or an example, for
    /// example `draw-diagram/references/layout.md`. Unknown names exit 3 with the valid names
    /// in the hint.
    #[command(
        after_help = "Examples:\n  boxscape skills show draw-diagram\n  boxscape skills show draw-diagram --files"
    )]
    Show {
        /// `<name>` or `<name>/<file>`.
        target: String,
        /// List the skill's files (path, size, digest) instead of printing a file.
        #[arg(long)]
        files: bool,
        /// text (default, raw file content) or json (content wrapped with metadata).
        #[arg(long, value_enum, default_value = "text")]
        format: Format,
    },
    /// Copy the skills into a host's skills folder, ready for an agent to use.
    ///
    /// Choose exactly one target: `--user --host claude|agents` (your home directory),
    /// `--claude <dir>` (`<dir>/.claude/skills`) or `--agents <dir>` (`<dir>/.agents/skills`).
    /// Each skill folder gets a marker file recording what was installed, so re-running updates
    /// untouched skills safely and does nothing when they are current. A folder you edited, or
    /// one boxscape did not install, is refused (exit 3) unless you pass `--force`; other
    /// folders in the skills directory are never touched. Use `--dry-run` to see the plan.
    #[command(
        after_help = "Examples:\n  boxscape skills install --claude .\n  boxscape skills install --user --host claude --dry-run\n\nFailure modes: skills.target_required, skills.host_required (exit 2); skills.unmanaged, skills.modified, skills.bad_marker, skills.path_escape (exit 3); skills.home_unknown, skills.io (exit 4)."
    )]
    Install {
        /// Install into your home directory (needs `--host`).
        #[arg(long)]
        user: bool,
        /// With `--user`: `claude` (`~/.claude/skills`) or `agents` (`~/.agents/skills`).
        #[arg(long, value_enum)]
        host: Option<Host>,
        /// Install into `<dir>/.claude/skills`; `<dir>` must exist.
        #[arg(long, value_name = "DIR")]
        claude: Option<PathBuf>,
        /// Install into `<dir>/.agents/skills`; `<dir>` must exist.
        #[arg(long, value_name = "DIR")]
        agents: Option<PathBuf>,
        /// Only this skill (repeatable); default is all.
        #[arg(long)]
        skill: Vec<String>,
        /// Replace folders that are edited or not installed by boxscape.
        #[arg(long)]
        force: bool,
        /// Report what would happen and write nothing.
        #[arg(long)]
        dry_run: bool,
        /// text (default) or json.
        #[arg(long, value_enum, default_value = "text")]
        format: Format,
    },
    /// Write the skills as plain Agent Skills folders into any directory (no marker file).
    ///
    /// Use it to hand the skills to a tool that has no install target. Writes `<dir>/<skill>/...`
    /// with the exact shipped bytes. `<dir>` is created when its parent exists. A skill folder
    /// that already has content is refused (`skills.not_empty`, exit 3) unless you pass `--force`.
    #[command(
        after_help = "Example: boxscape skills export ./agent-skills\n\nFailure modes: skills.not_empty, skills.not_found (exit 3); skills.io (exit 4)."
    )]
    Export {
        /// The directory to write into.
        dir: PathBuf,
        /// Only this skill (repeatable); default is all.
        #[arg(long)]
        skill: Vec<String>,
        /// Replace skill folders that already have content.
        #[arg(long)]
        force: bool,
        /// Report what would happen and write nothing.
        #[arg(long)]
        dry_run: bool,
        /// text (default) or json.
        #[arg(long, value_enum, default_value = "text")]
        format: Format,
    },
}

fn home() -> Option<PathBuf> {
    ["HOME", "USERPROFILE"]
        .iter()
        .filter_map(std::env::var_os)
        .find(|v| !v.is_empty())
        .map(PathBuf::from)
}

fn report(
    target: &Target,
    outcomes: &[Outcome],
    dry_run: bool,
    marker: bool,
    format: Format,
) -> io::Result<u8> {
    let version = env!("CARGO_PKG_VERSION");
    if format == Format::Json {
        let value = fsx::result_value(target, outcomes, dry_run, marker, version);
        writeln!(io::stdout(), "{value}")?;
    } else {
        let mut out = io::stdout();
        writeln!(
            out,
            "{} {}{}",
            if marker { "install into" } else { "export to" },
            target.root.display(),
            if dry_run { " (dry run)" } else { "" }
        )?;
        for o in outcomes {
            writeln!(
                out,
                "  {}: {}",
                o.plan.skill.as_str(),
                o.plan.action.as_str()
            )?;
        }
    }
    let mut refused = false;
    for o in outcomes {
        if let (Action::Refuse(_), Some(err)) = (o.plan.action, &o.error) {
            refused = true;
            if format == Format::Text {
                writeln!(
                    io::stderr(),
                    "error[{}]: {err}\nhint: {}",
                    err.code(),
                    err.hint()
                )?;
            }
        }
    }
    Ok(if refused { 3 } else { 0 })
}

#[allow(clippy::too_many_arguments)]
fn install(
    names: &[String],
    force: bool,
    dry_run: bool,
    format: Format,
    mode: Mode,
    target: Result<Target, SkillsError>,
) -> io::Result<u8> {
    let target = match target {
        Ok(t) => t,
        Err(err) => return emit_error(&err, format),
    };
    let options = Options { force, mode };
    let version = env!("CARGO_PKG_VERSION");
    match fsx::run_all(names, &target, options, dry_run, version) {
        Ok(outcomes) => report(&target, &outcomes, dry_run, mode == Mode::Install, format),
        Err(err) => emit_error(&err, format),
    }
}

fn emit_error(err: &SkillsError, format: Format) -> io::Result<u8> {
    if format == Format::Json {
        writeln!(io::stdout(), "{}", err.envelope())?;
    } else {
        writeln!(
            io::stderr(),
            "error[{}]: {err}\nhint: {}",
            err.code(),
            err.hint()
        )?;
    }
    Ok(err.exit_class())
}

fn print_json(value: &serde_json::Value) -> io::Result<u8> {
    writeln!(io::stdout(), "{value}")?;
    Ok(0)
}

pub fn run(command: SkillsCommand) -> io::Result<u8> {
    match command {
        SkillsCommand::List { format } => match format {
            Format::Text => {
                io::stdout().write_all(view::list_text().as_bytes())?;
                Ok(0)
            }
            Format::Json => print_json(&view::list_value()),
        },
        SkillsCommand::Examples {
            query,
            skill,
            tag,
            limit,
            content,
            format,
        } => {
            let options = examples::FindOptions {
                skill,
                tag,
                limit,
                include_content: content,
            };
            match examples::find(&query, &options) {
                Ok(result) if format == Format::Json => {
                    print_json(&examples::result_value(&result))
                }
                Ok(result) => {
                    io::stdout().write_all(examples::result_text(&result).as_bytes())?;
                    Ok(0)
                }
                Err(err) => emit_error(&err, format),
            }
        }
        SkillsCommand::Install {
            user,
            host,
            claude,
            agents,
            skill,
            force,
            dry_run,
            format,
        } => {
            let target = fsx::install_target(
                user,
                host,
                claude.as_deref(),
                agents.as_deref(),
                home(),
                dry_run,
            );
            install(&skill, force, dry_run, format, Mode::Install, target)
        }
        SkillsCommand::Export {
            dir,
            skill,
            force,
            dry_run,
            format,
        } => {
            let target = fsx::export_target(&dir, dry_run);
            install(&skill, force, dry_run, format, Mode::Export, target)
        }
        SkillsCommand::Show {
            target,
            files,
            format,
        } => {
            let result = show(&target, files, format);
            match result {
                Ok(Shown::Bytes(bytes)) => {
                    io::stdout().write_all(&bytes)?;
                    Ok(0)
                }
                Ok(Shown::Json(value)) => print_json(&value),
                Err(err) => emit_error(&err, format),
            }
        }
    }
}

enum Shown {
    Bytes(Vec<u8>),
    Json(serde_json::Value),
}

fn show(target: &str, files: bool, format: Format) -> Result<Shown, SkillsError> {
    let (name, path) = view::parse_target(target)?;
    if files {
        return match format {
            Format::Json => view::files_value(&name).map(Shown::Json),
            Format::Text => view::files_text(&name).map(|t| Shown::Bytes(t.into_bytes())),
        };
    }
    match format {
        Format::Json => view::show_value(&name, &path).map(Shown::Json),
        Format::Text => skills::file(&name, &path).map(|f| Shown::Bytes(f.bytes().to_vec())),
    }
}
