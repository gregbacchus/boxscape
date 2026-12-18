//! Boxscape file adapter.
use base64::{Engine, prelude::BASE64_STANDARD};
use boxscape_core::{
    Limits, Resolver,
    diag::{Diagnostic, ValidationReport, code},
    render,
};
mod skills;
mod skills_install;

use clap::{Parser, Subcommand, ValueEnum};
use serde_json::json;
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

#[derive(Parser)]
#[command(
    name = "boxscape",
    version,
    about = "Validate and render Boxscape diagrams",
    after_help = "New to boxscape? Run `boxscape skills show draw-diagram` for the how-to guide."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Render diagram YAML to a PNG file or stdout. Invalid diagrams exit 3, I/O errors 4, limits 5.
    #[command(
        after_help = "Example: boxscape render examples/basic/three-boxes.boxscape.yaml -o boxes.png\n\nNew to boxscape? Run `boxscape skills show draw-diagram` for the how-to guide."
    )]
    Render {
        /// Input file or - for stdin. Local themes are relative to the input file.
        input: PathBuf,
        /// Write the PNG to this path instead of stdout.
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Replace the theme list with the current default, preserving inline styles.
        #[arg(long)]
        default_theme: bool,
        /// JSON returns dimensions and the file path or base64 PNG.
        #[arg(long, value_enum, default_value = "png")]
        format: Format,
    },
    /// Built-in how-to guides ("skills") for drawing diagrams; start with `boxscape skills show draw-diagram`.
    Skills {
        #[command(subcommand)]
        command: skills::SkillsCommand,
    },
}
#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Png,
    Json,
}

struct LocalThemes(Option<PathBuf>);
impl Resolver for LocalThemes {
    fn theme(&self, reference: &str) -> Option<String> {
        let root = self.0.as_ref()?;
        let path = root
            .join(reference.strip_prefix("./")?)
            .canonicalize()
            .ok()?;
        if !path.starts_with(root) || !path.is_file() {
            return None;
        }
        let bytes = read(File::open(path).ok()?).ok()?;
        String::from_utf8(bytes).ok()
    }
    fn asset(&self, _: &str) -> Option<Vec<u8>> {
        None
    }
}
fn read(input: impl Read) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    input
        .take(Limits::default().size_bytes as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}
fn run(cli: Cli) -> io::Result<u8> {
    let (input, output, default_theme, format) = match cli.command {
        Command::Render {
            input,
            output,
            default_theme,
            format,
        } => (input, output, default_theme, format),
        Command::Skills { command } => return skills::run(command),
    };
    let (bytes, root) = if input == Path::new("-") {
        (read(io::stdin().lock())?, None)
    } else {
        let path = input.canonicalize()?;
        if output
            .as_deref()
            .and_then(|p| p.canonicalize().ok())
            .as_ref()
            == Some(&path)
        {
            return Err(io::Error::other("Input and output must be different files"));
        }
        (read(File::open(&path)?)?, path.parent().map(Path::to_owned))
    };
    let result = render::png(
        &bytes,
        &Limits::default(),
        &LocalThemes(root),
        default_theme,
    );
    let image = match result {
        Ok(image) => image,
        Err(report) => {
            writeln!(io::stderr(), "{}", json!(report))?;
            return Ok(code::exit_code(&report.diagnostics).max(3));
        }
    };
    if let Some(path) = &output {
        fs::write(path, &image.bytes)?;
    }
    if !image.diagnostics.is_empty() {
        writeln!(
            io::stderr(),
            "{}",
            json!(ValidationReport::new(image.diagnostics))
        )?;
    }
    match format {
        Format::Json => {
            let mut result = json!({"schema_version":"1","width":image.width,"height":image.height,"output":output});
            if output.is_none()
                && let Some(fields) = result.as_object_mut()
            {
                fields.insert("png".into(), BASE64_STANDARD.encode(image.bytes).into());
            }
            writeln!(io::stdout(), "{result}")?;
        }
        Format::Png if output.is_none() => io::stdout().write_all(&image.bytes)?,
        Format::Png => {}
    }
    Ok(0)
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(status) => ExitCode::from(status),
        Err(e) => {
            let d = Diagnostic::error("io.file", e.to_string())
                .with_hint("Check file paths and permissions.");
            let _ = writeln!(io::stderr(), "{}", json!(ValidationReport::new(vec![d])));
            ExitCode::from(4)
        }
    }
}
