//! Repository automation: `cargo xtask schemas` and `cargo xtask docs`.
//!

mod docs;
mod metrics;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn repo_root() -> PathBuf {
    // `crates/xtask` is two levels below the repository root.
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

fn schemas() -> std::io::Result<()> {
    let dir = repo_root().join("schemas");
    std::fs::create_dir_all(&dir)?;
    for (name, text) in boxscape_core::schema::all() {
        std::fs::write(dir.join(name), text)?;
    }
    Ok(())
}

fn write_docs() -> std::io::Result<()> {
    let root = repo_root();
    let dir = docs::out_dir(&root);
    std::fs::create_dir_all(&dir)?;
    for (name, text) in docs::pages(&root)? {
        std::fs::write(dir.join(name), text)?;
    }
    Ok(())
}

#[allow(clippy::print_stderr)]
fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        Some("schemas") => match schemas() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("xtask schemas: {e}");
                ExitCode::from(1)
            }
        },
        Some("docs") => match write_docs() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("xtask docs: {e}");
                ExitCode::from(1)
            }
        },
        Some("metrics") => {
            let args: Vec<String> = std::env::args().skip(2).collect();
            let fonts = match args.as_slice() {
                [flag, dir] if flag == "--fonts" => PathBuf::from(dir),
                _ => {
                    eprintln!(
                        "usage: cargo xtask metrics --fonts <dir with the four pinned font files>"
                    );
                    return ExitCode::from(2);
                }
            };
            match metrics::run(&repo_root(), &fonts) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("xtask metrics: {e}");
                    ExitCode::from(1)
                }
            }
        }
        _ => {
            eprintln!("usage: cargo xtask <schemas|docs|metrics>");
            ExitCode::from(2)
        }
    }
}
