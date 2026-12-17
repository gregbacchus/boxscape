//! `boxscape skills ...`: list, read, search and install the skills shipped in the binary.
use std::io::{self, Write};

use boxscape_core::skills::{self, SkillsError, view};
use clap::{Subcommand, ValueEnum};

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
