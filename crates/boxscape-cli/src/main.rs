//! Boxscape file adapter.
use base64::{Engine, prelude::BASE64_STANDARD};
use boxscape_core::{
    Limits, Resolver,
    diag::{Diagnostic, ValidationReport, code},
    render,
};
mod icons;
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
    /// Find the names of the built-in icons (cloud, Kubernetes, file types, user interface).
    Icons {
        #[command(subcommand)]
        command: icons::IconsCommand,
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
impl LocalThemes {
    /// The file a `./` path names, only if it is inside the diagram's folder.
    fn beside(&self, reference: &str) -> Option<PathBuf> {
        let root = self.0.as_ref()?;
        let path = root
            .join(reference.strip_prefix("./")?)
            .canonicalize()
            .ok()?;
        (path.starts_with(root) && path.is_file()).then_some(path)
    }
}
impl Resolver for LocalThemes {
    fn theme(&self, reference: &str) -> Option<String> {
        let bytes = read(File::open(self.beside(reference)?).ok()?).ok()?;
        String::from_utf8(bytes).ok()
    }
    fn asset(&self, name: &str) -> Option<Vec<u8>> {
        if name == boxscape_core::icons::BRAND_ASSET {
            return boxscape_brands::installed();
        }
        // A file beside the diagram, held to the same rule as a theme.
        read(File::open(self.beside(name)?).ok()?).ok()
    }
}
fn read(input: impl Read) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    input
        .take(Limits::default().size_bytes as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}
// Preserve the ordered JSON envelope without building a second copy of the
// entire diagnostics array. Always flush before reporting the exit status.
fn write_report(out: impl Write, report: &ValidationReport) -> io::Result<()> {
    let mut out = io::BufWriter::with_capacity(64 * 1024, out);
    out.write_all(br#"{"diagnostics":["#)?;
    for (i, d) in report.diagnostics.iter().enumerate() {
        if i > 0 {
            out.write_all(b",")?;
        }
        serde_json::to_writer(&mut out, &json!(d))?;
    }
    writeln!(
        out,
        "],\"schema_version\":{}}}",
        json!(report.schema_version)
    )?;
    out.flush()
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
        Command::Icons { command } => return icons::run(command),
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
            write_report(io::stderr().lock(), &report)?;
            return Ok(code::exit_code(&report.diagnostics).max(3));
        }
    };
    if let Some(path) = &output {
        fs::write(path, &image.bytes)?;
    }
    if !image.diagnostics.is_empty() {
        write_report(
            io::stderr().lock(),
            &ValidationReport::new(image.diagnostics),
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
            let _ = write_report(io::stderr().lock(), &ValidationReport::new(vec![d]));
            ExitCode::from(4)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Sink {
        calls: usize,
        bytes: Vec<u8>,
    }
    impl Write for Sink {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.calls += 1;
            self.bytes.extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn diagnostic_writes_are_buffered_and_byte_compatible() -> io::Result<()> {
        let report = ValidationReport::new(vec![
            Diagnostic::error(
                code::LIMIT_WORK,
                "a \"quoted\" warning"
            );
            1000
        ]);
        let mut sink = Sink::default();
        write_report(&mut sink, &report)?;
        assert_eq!(sink.bytes, format!("{}\n", json!(report)).as_bytes());
        assert!(sink.calls < 32, "{} writes", sink.calls);
        Ok(())
    }
}
