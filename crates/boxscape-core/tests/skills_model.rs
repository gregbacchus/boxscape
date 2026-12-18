//! Skill model: names, paths, digests, frontmatter, and the embedded set (INV-K2).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::skills::{self, SkillName, SkillPath, digest, frontmatter};

#[test]
fn skill_names_follow_the_agent_skills_rules() {
    for ok in ["draw-diagram", "a", "route-diagram-connectors", "x1-y2"] {
        assert!(SkillName::new(ok).is_ok(), "{ok}");
    }
    let long = "a".repeat(65);
    for bad in ["", "Draw", "a_b", "-a", "a-", "a--b", "a b", &long] {
        assert!(SkillName::new(bad).is_err(), "{bad:?}");
    }
    assert!(SkillName::new(&"a".repeat(64)).is_ok());
}

#[test]
fn skill_paths_are_safe_relative_paths() {
    for ok in [
        "SKILL.md",
        "references/layout.md",
        "examples/a-b_c.boxscape.yaml",
    ] {
        assert!(SkillPath::new(ok).is_ok(), "{ok}");
    }
    for bad in [
        "",
        "/etc/passwd",
        "../x",
        "a/../b",
        "a//b",
        "./a",
        "a/.",
        "a\\b",
        "a/",
        "caf\u{e9}.md",
        "a b.md",
        "C:/x",
    ] {
        assert!(SkillPath::new(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn digest_is_sha256_with_prefix() {
    assert_eq!(
        digest(b"abc").as_str(),
        "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(digest(b"").as_str().len(), "sha256:".len() + 64);
}

#[test]
fn frontmatter_parses_required_and_metadata_fields() {
    let text = "---\nname: draw-diagram\ndescription: Draw things, when asked.\nmetadata:\n  author: boxscape\n---\n# Body\n";
    let (fm, body) = frontmatter::parse(text).unwrap();
    assert_eq!(fm.name, "draw-diagram");
    assert_eq!(fm.description, "Draw things, when asked.");
    assert_eq!(
        fm.metadata,
        vec![("author".to_string(), "boxscape".to_string())]
    );
    assert_eq!(body, "# Body\n");
}

#[test]
fn frontmatter_rejects_bad_documents() {
    let cases = [
        ("no fence\n", "start with"),
        ("---\nname: a\n", "closing"),
        ("---\ndescription: d\n---\n", "name"),
        ("---\nname: a\n---\n", "description"),
        (
            "---\nname: a\ndescription: d\nallowed-tools: x\n---\n",
            "allowed-tools",
        ),
        ("---\nname: a\ndescription: d\nother: x\n---\n", "other"),
        ("---\nname: Bad_Name\ndescription: d\n---\n", "name"),
    ];
    for (text, needle) in cases {
        let err = frontmatter::parse(text).unwrap_err();
        assert!(err.contains(needle), "{text:?}: {err}");
    }
    let long = format!("---\nname: a\ndescription: {}\n---\n", "x".repeat(1025));
    assert!(frontmatter::parse(&long).unwrap_err().contains("1024"));
}

#[test]
fn embedded_set_lists_draw_diagram_first_and_serves_files() {
    let all = skills::list();
    assert!(!all.is_empty());
    assert_eq!(all[0].name().as_str(), "draw-diagram");
    let names: Vec<_> = all.iter().map(|s| s.name().as_str()).collect();
    let mut rest = names[1..].to_vec();
    rest.sort_unstable();
    assert_eq!(
        rest,
        names[1..].to_vec(),
        "alphabetical after the entry point"
    );
    let skill = skills::get("draw-diagram").unwrap();
    assert_eq!(skill.files()[0].path().as_str(), "SKILL.md");
    let file = skills::file("draw-diagram", "SKILL.md").unwrap();
    assert!(file.bytes().starts_with(b"---\nname: draw-diagram"));
    assert_eq!(file.size(), file.bytes().len() as u64);
    assert_eq!(file.digest(), digest(file.bytes()));
    assert_eq!(file.media_type(), "text/markdown");
    assert_eq!(
        skills::file("draw-diagram", "examples/hello.boxscape.yaml")
            .unwrap()
            .media_type(),
        "application/yaml"
    );
}

#[test]
fn lookups_fail_with_structured_errors() {
    let e = skills::get("nope").unwrap_err();
    assert_eq!(e.code(), "skills.not_found");
    assert!(e.hint().contains("draw-diagram"));
    let e = skills::file("draw-diagram", "missing.md").unwrap_err();
    assert_eq!(e.code(), "skills.file_not_found");
    assert!(e.hint().contains("SKILL.md"));
    for bad in ["../x", "/etc/passwd", "a\\b", "a/../b"] {
        assert_eq!(
            skills::file("draw-diagram", bad).unwrap_err().code(),
            "skills.path_escape",
            "{bad}"
        );
    }
}
