//! Shipped-skill content checks (INV-K2, K3, K4, K5, K8) and their negative fixtures.
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::skills::check::{self, FileSet};

fn report(problems: &[check::Problem]) -> String {
    problems
        .iter()
        .map(|p| format!("{}:{}:{}: {}", p.skill, p.path, p.line, p.message))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn shipped_skills_are_valid() {
    let problems = check::validate_shipped();
    assert!(problems.is_empty(), "{}", report(&problems));
}

fn skill(name: &str, body: &str) -> String {
    format!("---\nname: {name}\ndescription: Test skill for {name}.\n---\n{body}")
}

#[test]
fn validity_flags_each_kind_of_breakage() {
    let long_body = "x\n".repeat(600);
    let long = skill("a", &long_body);
    let wrong = skill("b", "# ok\n");
    let ok = skill("c", "# ok\n");
    let files: FileSet = vec![
        ("a/SKILL.md", long.as_bytes()),
        ("wrong/SKILL.md", wrong.as_bytes()),
        ("c/SKILL.md", ok.as_bytes()),
        ("c/Ref.md", b"x"),
        ("c/ref.md", b"x"),
        ("c/.boxscape-skill.json", b"{}"),
        ("d/references/only.md", b"x"),
    ];
    let msgs = report(&check::validate_files(&files));
    for needle in [
        "under 500 lines",
        "does not equal folder",
        "differ only by case",
        ".boxscape-skill.json",
        "has no SKILL.md",
    ] {
        assert!(msgs.contains(needle), "missing {needle:?} in:\n{msgs}");
    }
    assert!(!msgs.contains("c/SKILL.md:1: under"), "{msgs}");
}

#[test]
fn fence_scanner_finds_languages_attributes_and_lines() {
    let text = "intro\n```yaml expect=route.overlap,layout.cycle\nboxscape: x\n```\n\n```sh\nboxscape skills list\n```\n    ```yaml\n    indented\n    ```\n```json tool=get_skill\n{}\n```\n";
    let fences = check::fences(text).unwrap();
    assert_eq!(fences.len(), 3, "{fences:?}");
    assert_eq!(fences[0].lang, "yaml");
    assert_eq!(fences[0].line, 2);
    assert_eq!(fences[0].expect(), vec!["route.overlap", "layout.cycle"]);
    assert_eq!(fences[0].body, "boxscape: x\n");
    assert_eq!(fences[1].lang, "sh");
    assert_eq!(fences[2].attr("tool"), Some("get_skill"));
    assert!(check::fences("```yaml\nnever closed\n").is_err());
    assert!(check::fences("~~~yaml\nx\n~~~\n").is_err());
}

const GOOD: &str = "boxscape: \"0.1\"\ntitle: T\n\nelements:\n  a:\n    type: box\n    text: A\n    at: [10, 10]\n    anchor: [start, start]\n    size: [120, 60]\n";

#[test]
fn diagram_blocks_must_be_clean_and_canonical_unless_they_expect_codes() {
    assert!(check::check_diagram_text(GOOD, &[]).is_empty());
    // Not canonical (property order).
    let messy = GOOD.replace("type: box\n    text: A\n", "text: A\n    type: box\n");
    let p = check::check_diagram_text(&messy, &[]);
    assert!(p.iter().any(|m| m.contains("canonical")), "{p:?}");
    // An error with no expectation.
    let bad = GOOD.replace("type: box", "type: boxx");
    assert!(!check::check_diagram_text(&bad, &[]).is_empty());
    // A warning with no expectation: a box too small for its text.
    let tight = GOOD.replace("[120, 60]", "[20, 10]");
    let got = check::check_diagram_text(&tight, &[]);
    assert!(!got.is_empty(), "text overflow must be reported");
    // The same document, expecting the code it produces, passes.
    let code = got
        .iter()
        .find_map(|m| {
            m.split("produced ")
                .nth(1)
                .map(|c| c.split_whitespace().next().unwrap().to_string())
        })
        .expect("message names the produced code");
    assert!(check::check_diagram_text(&tight, std::slice::from_ref(&code)).is_empty());
    // Expecting a code it does not produce fails.
    let miss = check::check_diagram_text(GOOD, &["layout.overflow".to_string()]);
    assert!(
        miss.iter().any(|m| m.contains("expected layout.overflow")),
        "{miss:?}"
    );
}

#[test]
fn example_files_need_metadata_and_use_expect_headers() {
    let ok = format!("# title: A box\n# description: One box.\n# tags: starter\n{GOOD}");
    let files: FileSet = vec![
        ("s/SKILL.md", skill("s", "# s\n").leak().as_bytes()),
        ("s/examples/a.boxscape.yaml", ok.leak().as_bytes()),
    ];
    let problems = check::check_diagrams(&files);
    assert!(problems.is_empty(), "{}", report(&problems));
    let bare = GOOD.to_string();
    let files: FileSet = vec![
        ("s/SKILL.md", skill("s", "# s\n").leak().as_bytes()),
        ("s/examples/a.boxscape.yaml", bare.leak().as_bytes()),
    ];
    let msgs = report(&check::check_diagrams(&files));
    assert!(msgs.contains("# title:"), "{msgs}");
}

#[test]
fn diagram_fences_in_markdown_are_checked_with_line_numbers() {
    let md = skill(
        "s",
        &format!("# s\n\n```yaml\n{GOOD}```\n\n```yaml expect=layout.overflow\n{GOOD}```\n"),
    );
    let files: FileSet = vec![("s/SKILL.md", md.leak().as_bytes())];
    let msgs = report(&check::check_diagrams(&files));
    assert!(msgs.contains("expected layout.overflow"), "{msgs}");
    assert!(msgs.contains("s/SKILL.md:"), "{msgs}");
    assert!(!msgs.contains("```yaml\nboxscape"), "{msgs}");
}

#[test]
fn shipped_diagrams_are_clean_and_canonical() {
    let problems = check::check_shipped_diagrams();
    assert!(problems.is_empty(), "{}", report(&problems));
}

/// `BOXSCAPE_BLESS=1 cargo test -p boxscape-core --test skills_content bless` rewrites every
/// valid diagram in `skills/` (example files and yaml fences) into canonical form. Review the diff.
#[test]
fn bless_skill_diagrams_when_asked() {
    if std::env::var_os("BOXSCAPE_BLESS").is_none() {
        return;
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills");
    let mut stack = vec![root];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let name = path.to_string_lossy().to_string();
            let text = std::fs::read_to_string(&path).unwrap();
            let blessed = if name.ends_with(".boxscape.yaml") {
                check::canonical_of(&text)
            } else if name.ends_with(".md") {
                check::bless_markdown(&text)
            } else {
                None
            };
            if let Some(new) = blessed {
                if new != text {
                    std::fs::write(&path, new).unwrap();
                }
            }
        }
    }
}
