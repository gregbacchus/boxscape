//! Every `boxscape ...` command shown in a shipped skill is accepted by the real binary (INV-K4, research R8).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use assert_cmd::Command;
use boxscape_core::skills::{
    check::{shell_commands, split_command},
    embedded_files,
};

fn accepts(line: &str) -> bool {
    let mut words = split_command(line).unwrap();
    assert_eq!(words.remove(0), "boxscape", "{line}");
    words.push("--help".to_string());
    Command::cargo_bin("boxscape")
        .unwrap()
        .args(&words)
        .output()
        .unwrap()
        .status
        .success()
}

#[test]
fn commands_in_shipped_skills_are_accepted_by_the_binary() {
    let files = embedded_files();
    let commands = shell_commands(&files);
    assert!(!commands.is_empty(), "the skills show at least one command");
    let bad: Vec<String> = commands
        .iter()
        .filter(|c| !accepts(&c.text))
        .map(|c| format!("{}:{}: `{}`", c.path, c.line, c.text))
        .collect();
    assert!(
        bad.is_empty(),
        "commands the binary rejects:\n{}",
        bad.join("\n")
    );
}

#[test]
fn unknown_subcommands_and_flags_are_rejected() {
    assert!(accepts("boxscape skills list"));
    assert!(!accepts("boxscape skills nope"));
    assert!(!accepts("boxscape render a.yaml --bogus"));
}
