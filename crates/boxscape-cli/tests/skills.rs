//! `boxscape skills list|show|examples` (contracts/cli.md; INV-I1, INV-I5, INV-K1).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use assert_cmd::Command;
use serde_json::Value;

fn cli(args: &[&str]) -> assert_cmd::assert::Assert {
    Command::cargo_bin("boxscape").unwrap().args(args).assert()
}

fn json(args: &[&str]) -> Value {
    let out = cli(args).success().get_output().stdout.clone();
    serde_json::from_slice(&out).unwrap()
}

#[test]
fn list_text_has_one_line_per_skill_entry_first() {
    let out = cli(&["skills", "list"])
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(out).unwrap();
    let lines: Vec<_> = text.lines().collect();
    assert!(lines[0].starts_with("draw-diagram: "), "{text}");
    assert_eq!(lines.len(), boxscape_core::skills::list().len());
}

#[test]
fn list_json_matches_the_contract() {
    let v = json(&["skills", "list", "--format", "json"]);
    assert_eq!(v["schema_version"], "1");
    let first = &v["skills"][0];
    assert_eq!(first["name"], "draw-diagram");
    assert!(first["description"].as_str().unwrap().len() > 10);
    assert!(first["files"].as_u64().unwrap() >= 2);
    assert!(first["examples"].as_u64().unwrap() >= 1);
}

#[test]
fn show_prints_the_embedded_bytes_and_nothing_else() {
    for skill in boxscape_core::skills::list() {
        for file in skill.files() {
            let target = format!("{}/{}", skill.name().as_str(), file.path().as_str());
            let out = cli(&["skills", "show", &target])
                .success()
                .get_output()
                .stdout
                .clone();
            assert_eq!(out, file.bytes(), "{target}");
        }
    }
    let out = cli(&["skills", "show", "draw-diagram"])
        .success()
        .get_output()
        .stdout
        .clone();
    assert_eq!(
        out,
        boxscape_core::skills::file("draw-diagram", "SKILL.md")
            .unwrap()
            .bytes()
    );
}

#[test]
fn show_files_lists_path_size_digest() {
    let text = String::from_utf8(
        cli(&["skills", "show", "draw-diagram", "--files"])
            .success()
            .get_output()
            .stdout
            .clone(),
    )
    .unwrap();
    let first: Vec<_> = text.lines().next().unwrap().split('\t').collect();
    assert_eq!(first[0], "SKILL.md");
    assert!(first[1].parse::<u64>().is_ok());
    assert!(first[2].starts_with("sha256:") && first[2].len() == 71);
    let v = json(&[
        "skills",
        "show",
        "draw-diagram",
        "--files",
        "--format",
        "json",
    ]);
    assert_eq!(v["name"], "draw-diagram");
    assert_eq!(v["files"][0]["path"], "SKILL.md");
    assert_eq!(v["files"][0]["media_type"], "text/markdown");
    assert_eq!(v["files"][0]["digest"], first[2]);
}

#[test]
fn show_json_wraps_the_content() {
    let v = json(&["skills", "show", "draw-diagram", "--format", "json"]);
    assert_eq!(v["schema_version"], "1");
    assert_eq!(v["path"], "SKILL.md");
    assert!(
        v["content"]
            .as_str()
            .unwrap()
            .starts_with("---\nname: draw-diagram")
    );
}

fn error_of(args: &[&str], exit: i32, code: &str) {
    let out = cli(args).code(exit).get_output().clone();
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains(&format!("error[{code}]")), "{err}");
    assert!(err.contains("hint:"), "{err}");
    assert!(
        out.stdout.is_empty(),
        "errors never write stdout in text mode"
    );
    let mut with_json: Vec<&str> = args.to_vec();
    with_json.extend(["--format", "json"]);
    let out = cli(&with_json).code(exit).get_output().stdout.clone();
    let v: Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(v["error"]["code"], code);
}

#[test]
fn unknown_skill_and_file_and_unsafe_paths_are_structured_errors() {
    error_of(&["skills", "show", "nope"], 3, "skills.not_found");
    error_of(
        &["skills", "show", "draw-diagram/nope.md"],
        3,
        "skills.file_not_found",
    );
    error_of(
        &["skills", "show", "draw-diagram/../x"],
        3,
        "skills.path_escape",
    );
    error_of(
        &["skills", "show", "draw-diagram//SKILL.md"],
        3,
        "skills.path_escape",
    );
    error_of(
        &["skills", "show", "draw-diagram/a\\b"],
        3,
        "skills.path_escape",
    );
    let hint = String::from_utf8(
        cli(&["skills", "show", "nope"])
            .code(3)
            .get_output()
            .stderr
            .clone(),
    )
    .unwrap();
    assert!(hint.contains("draw-diagram"), "{hint}");
}

#[test]
fn help_points_agents_at_the_skills() {
    for args in [vec!["--help"], vec!["render", "--help"]] {
        let out = String::from_utf8(cli(&args).success().get_output().stdout.clone()).unwrap();
        assert!(
            out.contains("boxscape skills show draw-diagram"),
            "{args:?}: {out}"
        );
    }
    let out = String::from_utf8(
        cli(&["skills", "--help"])
            .success()
            .get_output()
            .stdout
            .clone(),
    )
    .unwrap();
    for word in ["list", "show", "examples", "install", "export"] {
        assert!(out.contains(word), "{word}");
    }
    for sub in ["install", "export"] {
        let help = String::from_utf8(
            cli(&["skills", sub, "--help"])
                .success()
                .get_output()
                .stdout
                .clone(),
        )
        .unwrap();
        assert!(help.contains("Failure modes"), "{sub}: {help}");
        assert!(help.contains("Example"), "{sub}: {help}");
    }
}

#[test]
fn examples_search_matches_the_core_ranking() {
    let v = json(&["skills", "examples", "starter", "--format", "json"]);
    assert_eq!(v["schema_version"], "1");
    assert_eq!(v["query"], "starter");
    let want = boxscape_core::skills::examples::find("starter", &Default::default()).unwrap();
    assert_eq!(v, boxscape_core::skills::examples::result_value(&want));
    assert!(v["matches"][0]["content"].is_null());
    let with_content = json(&[
        "skills",
        "examples",
        "starter",
        "--content",
        "--format",
        "json",
    ]);
    assert!(
        with_content["matches"][0]["content"]
            .as_str()
            .unwrap()
            .contains("boxscape:")
    );
    let limited = json(&[
        "skills", "examples", "starter", "--limit", "1", "--format", "json",
    ]);
    assert_eq!(limited["matches"].as_array().unwrap().len(), 1);
    let none = json(&[
        "skills", "examples", "starter", "--skill", "nope", "--format", "json",
    ]);
    assert!(none["matches"].as_array().unwrap().is_empty());
    assert!(none["hint"].as_str().unwrap().contains("Available tags"));
}

#[test]
fn examples_text_lists_score_path_title() {
    let out = String::from_utf8(
        cli(&["skills", "examples", "starter"])
            .success()
            .get_output()
            .stdout
            .clone(),
    )
    .unwrap();
    let first = out.lines().next().unwrap();
    let mut parts = first.splitn(3, ' ');
    assert!(parts.next().unwrap().parse::<u32>().is_ok(), "{first}");
    assert!(parts.next().unwrap().contains("/examples/"), "{first}");
}

#[test]
fn examples_usage_errors_exit_2() {
    error_of(
        &["skills", "examples", "x", "--limit", "0"],
        2,
        "skills.example_query",
    );
    error_of(
        &["skills", "examples", "x", "--limit", "21"],
        2,
        "skills.example_query",
    );
    error_of(&["skills", "examples", "   "], 2, "skills.example_query");
}
