//! `boxscape icons` (feature 010).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use assert_cmd::Command;

fn boxscape(args: &[&str]) -> assert_cmd::assert::Assert {
    Command::cargo_bin("boxscape").unwrap().args(args).assert()
}

#[test]
fn search_prints_one_name_per_line() {
    let out = boxscape(&["icons", "search", "aws", "lambda", "--limit", "2"]).success();
    let text = String::from_utf8_lossy(&out.get_output().stdout).into_owned();
    assert!(text.starts_with("aws:aws-lambda\n"), "{text}");
}

#[test]
fn search_has_versioned_json_and_an_empty_result_is_not_an_error() {
    let out = boxscape(&["icons", "search", "zzzzqq", "--format", "json"]).success();
    let v: serde_json::Value = serde_json::from_slice(&out.get_output().stdout).unwrap();
    assert_eq!(v["schema_version"], "1");
    assert_eq!(v["matches"], serde_json::json!([]));
    assert!(v["hint"].is_string());
}

#[test]
fn an_unknown_library_is_a_usage_error() {
    boxscape(&["icons", "search", "x", "--library", "nope"]).code(2);
}
