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

fn md(name: &str, body: &str) -> String {
    skill(name, body)
}

fn msgs(files: &FileSet, f: impl Fn(&FileSet) -> Vec<check::Problem>) -> String {
    report(&f(files))
}

#[test]
fn cited_codes_must_exist_and_other_dotted_words_are_ignored() {
    let body = "# s\n\nUse `route.marker_clearance` and `skills.not_found`. Files like `a.yaml` or `x.md` are fine. `layout.nonsense` is not. Also `ref.unknown_anchor`. Keys `route.via` and `route.stub` are not codes.\n\n```yaml expect=route.nope\nboxscape: x\n```\n";
    let text = md("s", body);
    let files: FileSet = vec![("s/SKILL.md", text.as_bytes())];
    let out = msgs(&files, check::check_codes);
    assert!(out.contains("layout.nonsense"), "{out}");
    assert!(out.contains("route.nope"), "{out}");
    assert!(!out.contains("route.marker_clearance"), "{out}");
    assert!(!out.contains("skills.not_found"), "{out}");
    assert!(!out.contains("a.yaml"), "{out}");
    assert!(
        out.contains("s/SKILL.md:"),
        "line numbers are reported: {out}"
    );
}

#[test]
fn links_must_resolve_inside_the_shipped_set() {
    let main = md(
        "s",
        "# s\n[ok](references/a.md) [up](../t/SKILL.md) [frag](references/a.md#x) [web](https://example.com) [bad](references/missing.md) [abs](/etc/passwd) [esc](../../x.md) [anchor](#top)\n",
    );
    let other = md("t", "# t\n");
    let files: FileSet = vec![
        ("s/SKILL.md", main.as_bytes()),
        ("s/references/a.md", b"# a\n"),
        ("t/SKILL.md", other.as_bytes()),
    ];
    let out = msgs(&files, check::check_links);
    assert!(out.contains("references/missing.md"), "{out}");
    assert!(out.contains("/etc/passwd"), "{out}");
    assert!(out.contains("../../x.md"), "{out}");
    for fine in ["references/a.md)", "../t/SKILL.md", "example.com", "#top"] {
        assert!(!out.contains(&format!("`{fine}`")), "{fine}: {out}");
    }
    assert_eq!(out.lines().count(), 3, "{out}");
}

const MISTAKE: &str = "```yaml expect=layout.text_overflow\nboxscape: \"0.1\"\ntitle: T\n\nelements:\n  a:\n    type: box\n    text: A\n    at: [10, 10]\n    anchor: [start, start]\n    size: [20, 10]\n```\n";
const CLEAN: &str = "```yaml\nboxscape: \"0.1\"\ntitle: T\n\nelements:\n  a:\n    type: box\n    text: A\n    at: [10, 10]\n    anchor: [start, start]\n    size: [120, 60]\n```\n";

fn gotchas(body: &str) -> String {
    let text = md("s", &format!("# s\n\n## Gotchas\n\n{body}"));
    let files: FileSet = vec![("s/SKILL.md", text.leak().as_bytes())];
    msgs(&files, check::check_gotchas)
}

#[test]
fn a_gotcha_needs_cite_avoid_demonstration_and_clean_example() {
    let good = format!(
        "### Too small\n\n**Cite:** `layout.text_overflow`.\n\n{MISTAKE}\n**Avoid:** size the box for its text.\n\n{CLEAN}\n**Fix:** widen it.\n"
    );
    assert_eq!(gotchas(&good), "", "a complete gotcha passes");
    let no_cite = format!("### Too small\n\n**Avoid:** size it.\n\n{MISTAKE}\n{CLEAN}");
    assert!(gotchas(&no_cite).contains("**Cite:**"));
    let no_avoid =
        format!("### Too small\n\n**Cite:** `layout.text_overflow`.\n\n{MISTAKE}\n{CLEAN}");
    assert!(gotchas(&no_avoid).contains("**Avoid:**"));
    let no_demo = format!(
        "### Too small\n\n**Cite:** `layout.text_overflow`.\n**Avoid:** size it.\n\n{CLEAN}"
    );
    assert!(gotchas(&no_demo).contains("demonstrat"));
    let no_clean = format!(
        "### Too small\n\n**Cite:** `layout.text_overflow`.\n**Avoid:** size it.\n\n{MISTAKE}"
    );
    assert!(gotchas(&no_clean).contains("clean example"));
    let fake = format!("### Too small\n\n**Cite:** `layout.nope`.\n**Avoid:** size it.\n\n{CLEAN}");
    assert!(gotchas(&fake).contains("layout.nope"));
    let none =
        format!("### Drift\n\n**Cite:** No diagnostic.\n**Avoid:** snap to a grid.\n\n{CLEAN}");
    assert_eq!(
        gotchas(&none),
        "",
        "No diagnostic needs only the avoidance example"
    );
}

#[test]
fn skills_need_a_gotchas_section() {
    let text = md("s", "# s\n\nNo gotchas here.\n");
    let files: FileSet = vec![("s/SKILL.md", text.as_bytes())];
    assert!(msgs(&files, check::check_gotchas).contains("## Gotchas"));
}

#[test]
fn all_checks_pass_for_the_shipped_skills() {
    let problems = check::check_shipped();
    assert!(problems.is_empty(), "{}", report(&problems));
}

#[test]
fn skill_examples_do_not_pin_the_top_left_corner_needlessly() {
    // FR-028a: examples rely on defaults; only an example tagged `anchor` may set it.
    let mut bad = Vec::new();
    for (path, bytes) in boxscape_core::skills::embedded_files() {
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        if text.contains("anchor: [start, start]")
            && !text
                .lines()
                .take(4)
                .any(|l| l.starts_with("# tags:") && l.contains("anchor"))
        {
            bad.push(path);
        }
    }
    assert!(
        bad.is_empty(),
        "set `anchor` only where the example is about it: {bad:?}"
    );
}

#[test]
fn shell_commands_and_tool_calls_are_extracted_with_lines() {
    use boxscape_core::skills::check::{shell_commands, split_command, tool_calls};
    let body = "# s\n\n```sh\n# a comment\nboxscape render a.yaml -o \"a b.png\"\nls\n```\n\n```json tool=get_skill\n{\"name\": \"x\"}\n```\n\n```json\n{}\n```\n";
    let files: FileSet = vec![("s/SKILL.md", body.as_bytes())];
    let cmds = shell_commands(&files);
    assert_eq!(cmds.len(), 1);
    assert_eq!(cmds[0].line, 5);
    assert_eq!(
        split_command(&cmds[0].text).unwrap(),
        ["boxscape", "render", "a.yaml", "-o", "a b.png"]
    );
    assert!(split_command("boxscape 'x").is_err());
    let calls = tool_calls(&files);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].tool, "get_skill");
    assert_eq!(calls[0].arguments.as_ref().unwrap()["name"], "x");
}

#[test]
fn tool_arguments_are_checked_against_a_flat_schema() {
    use boxscape_core::skills::check::check_tool_arguments;
    use serde_json::json;
    let schema = json!({"type":"object","properties":{"query":{"type":"string"},"limit":{"type":["integer","null"]}},"required":["query"]});
    assert!(check_tool_arguments(&schema, &json!({"query":"x","limit":3})).is_empty());
    assert!(check_tool_arguments(&schema, &json!({"query":"x","limit":null})).is_empty());
    let bad = check_tool_arguments(&schema, &json!({"limit":"3","extra":1}));
    assert_eq!(bad.len(), 3, "{bad:?}");
    assert!(bad.iter().any(|m| m.contains("unknown argument `extra`")));
    assert!(bad.iter().any(|m| m.contains("`limit` must be integer")));
    assert!(
        bad.iter()
            .any(|m| m.contains("missing required argument `query`"))
    );
    assert_eq!(check_tool_arguments(&schema, &json!([])).len(), 1);
}

#[test]
fn generated_regions_are_checked_and_rewritten() {
    use boxscape_core::skills::{check::check_generated, generated};
    let stale = "# s\n\n<!-- boxscape:generated hue-classes -->\nold\n<!-- /boxscape:generated -->\n\nend\n";
    let files: FileSet = vec![("s/SKILL.md", stale.as_bytes())];
    let problems = check_generated(&files);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].message.contains("stale"), "{problems:?}");
    assert_eq!(problems[0].line, 3);
    let fixed = generated::rewrite(stale).unwrap();
    assert!(fixed.contains("| `blue` | `class: [blue]` |"), "{fixed}");
    assert!(
        fixed.ends_with("<!-- /boxscape:generated -->\n\nend\n"),
        "{fixed}"
    );
    let files: FileSet = vec![("s/SKILL.md", fixed.as_bytes())];
    assert!(check_generated(&files).is_empty());
    assert_eq!(
        generated::rewrite(&fixed).unwrap(),
        fixed,
        "rewrite is idempotent"
    );

    let unknown = "<!-- boxscape:generated nope -->\n<!-- /boxscape:generated -->\n";
    let files: FileSet = vec![("s/SKILL.md", unknown.as_bytes())];
    assert!(check_generated(&files)[0].message.contains("unknown"));
    assert!(generated::rewrite(unknown).is_err());
    let open = "<!-- boxscape:generated limits -->\nx\n";
    let files: FileSet = vec![("s/SKILL.md", open.as_bytes())];
    assert!(check_generated(&files)[0].message.contains("never closed"));
}

#[test]
fn every_generator_produces_a_table() {
    for name in boxscape_core::skills::generated::NAMES {
        let text = boxscape_core::skills::generated::generate(name).unwrap();
        assert!(text.starts_with("| "), "{name}: {text}");
        assert!(text.lines().count() > 3, "{name}");
    }
    assert!(boxscape_core::skills::generated::generate("nope").is_none());
}

#[test]
fn the_developer_skill_is_a_pointer_to_the_shipped_skills() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.agents/skills/boxscape-format/SKILL.md");
    let text = std::fs::read_to_string(path).unwrap();
    assert!(
        text.lines().count() < 40,
        "it must not grow back into a rule list"
    );
    assert!(text.contains("boxscape skills show draw-diagram"));
    assert!(text.contains("Principle IX"));
    assert!(text.contains("BOXSCAPE_BLESS"));
}
