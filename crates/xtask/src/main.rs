//! Repository automation: `cargo xtask schemas` and `cargo xtask docs`.
//!
//! Both subcommands are stubs until the generators land (tasks T080 and T084).

use std::process::ExitCode;

#[allow(clippy::print_stderr)]
fn main() -> ExitCode {
    let arg = std::env::args().nth(1);
    if matches!(arg.as_deref(), Some("schemas" | "docs")) {
        eprintln!("xtask: subcommand not implemented yet");
    } else {
        eprintln!("usage: cargo xtask <schemas|docs>");
    }
    ExitCode::from(2)
}
