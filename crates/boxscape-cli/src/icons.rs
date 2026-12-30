//! `boxscape icons ...`: find the names of the bundled icons.
use std::io::{self, Write};
use std::path::PathBuf;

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

/// What can be installed.
#[derive(Clone, Copy, ValueEnum)]
pub enum Pack {
    /// Brand and product logos, including AI providers.
    Brands,
}

#[derive(Subcommand)]
pub enum IconsCommand {
    /// Install the optional brand logos, used as `icon: brand:<name>`.
    ///
    /// Downloads one pinned release of the theSVG collection (about 20 MB), checks its SHA-256 and
    /// writes it to `BOXSCAPE_ICON_DIR`, or `boxscape/icons` in your data folder. Each logo belongs
    /// to its owner and carries its own terms.
    #[command(
        after_help = "Example: boxscape icons install brands\n\nFailure modes: icons.download, icons.checksum, icons.archive, icons.io, icons.home_unknown (exit 4)."
    )]
    Install {
        /// What to install.
        pack: Pack,
        /// Use this release tarball instead of downloading it.
        #[arg(long)]
        from: Option<PathBuf>,
        /// text (default) or json.
        #[arg(long, value_enum, default_value = "text")]
        format: Format,
    },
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
        #[arg(long, value_parser = PossibleValuesParser::new(icons::libraries().chain([icons::BRAND])))]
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
    match command {
        IconsCommand::Install {
            pack: Pack::Brands,
            from,
            format,
        } => install(from.as_deref(), format),
        IconsCommand::Search {
            words,
            library,
            limit,
            format,
        } => {
            let brand = boxscape_brands::installed().and_then(|b| icons::open(&b));
            let found = icons::search(&words.join(" "), library.as_deref(), limit, brand.as_ref());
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
    }
}

fn install(from: Option<&std::path::Path>, format: Format) -> io::Result<u8> {
    let result = boxscape_brands::dir().and_then(|dir| boxscape_brands::install(from, &dir));
    match result {
        Ok(done) => {
            match format {
                Format::Json => writeln!(io::stdout(), "{}", done.value())?,
                Format::Text => writeln!(
                    io::stdout(),
                    "Installed {} brand icons to {}",
                    done.count,
                    done.path.display()
                )?,
            }
            Ok(0)
        }
        Err(e) => {
            writeln!(io::stderr(), "{}", e.envelope())?;
            Ok(4)
        }
    }
}
