//! `boxscape icons ...`: find the names of the bundled icons.
use std::io::{self, Write};

use boxscape_core::icons;
use clap::{Subcommand, ValueEnum, builder::PossibleValuesParser};

/// Output format of the icons commands.
#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Format {
    /// One name per line.
    Text,
    /// A versioned JSON document (`schema_version`).
    Json,
}

#[derive(Subcommand)]
pub enum IconsCommand {
    /// Find icon names by what they show, best match first.
    ///
    /// Use the names as `icon:` in a diagram. Every word must match a name, title, category, tag
    /// or file extension. No match is not an error.
    #[command(after_help = "Example: boxscape icons search object storage --library aws")]
    Search {
        /// Words to look for, such as `queue` or `managed identity`.
        #[arg(required = true)]
        words: Vec<String>,
        /// Only this library.
        #[arg(long, value_parser = PossibleValuesParser::new(icons::libraries()))]
        library: Option<String>,
        /// Most names to print, 1 to 50.
        #[arg(long, default_value_t = 10)]
        limit: usize,
        /// text (default) or json.
        #[arg(long, value_enum, default_value = "text")]
        format: Format,
    },
}

pub fn run(command: IconsCommand) -> io::Result<u8> {
    let IconsCommand::Search {
        words,
        library,
        limit,
        format,
    } = command;
    let found = icons::search(&words.join(" "), library.as_deref(), limit);
    let mut out = io::stdout().lock();
    match format {
        Format::Json => writeln!(out, "{}", icons::search_value(&found))?,
        Format::Text => {
            for name in found {
                writeln!(out, "{name}")?;
            }
        }
    }
    Ok(0)
}
