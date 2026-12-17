//! Example metadata and search (INV-K7, research R7).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::skills::examples::{self, Example, FindOptions, parse_header};
use proptest::prelude::*;

fn ex(skill: &str, file: &str, title: &str, description: &str, tags: &[&str]) -> Example {
    Example {
        skill: skill.into(),
        path: format!("examples/{file}.boxscape.yaml"),
        title: title.into(),
        description: description.into(),
        tags: tags.iter().map(ToString::to_string).collect(),
        expect: vec![],
    }
}

fn corpus() -> Vec<Example> {
    vec![
        ex(
            "draw-flowchart",
            "decision-diamond",
            "Decision diamond with yes/no branches",
            "A decision with two labeled exits.",
            &["decision", "diamond", "flowchart", "labels"],
        ),
        ex(
            "draw-swimlane-diagram",
            "handoff",
            "Swim lane handoff between teams",
            "Two lanes with a connector crossing between them.",
            &["swim-lane", "handoff", "lanes"],
        ),
        ex(
            "fit-diagram-text",
            "badge",
            "Badge on a box",
            "A count badge on the top-right corner.",
            &["badge", "text"],
        ),
        ex(
            "route-diagram-connectors",
            "labels",
            "Connector labels with room",
            "Boxes spaced so labels clear the markers.",
            &["connectors", "labels", "spacing"],
        ),
    ]
}

#[test]
fn header_parses_all_fields() {
    let text = "# title: A box\n# description: One box.\n# tags: Starter\n# expect: a.b, c.d\nboxscape: x\n";
    // Uppercase tags are rejected.
    assert!(parse_header(text).unwrap_err().contains("lowercase"));
    let ok = "# title: A box\n# description: One box.\n# tags: starter, box, box\n# expect: c.d, a.b\nboxscape: x\n";
    let h = parse_header(ok).unwrap();
    assert_eq!(h.title, "A box");
    assert_eq!(h.tags, vec!["box", "starter"]);
    assert_eq!(h.expect, vec!["a.b", "c.d"]);
}

#[test]
fn header_reports_each_missing_field() {
    for (text, needle) in [
        ("# description: d\n# tags: a\nx: 1\n", "# title:"),
        ("# title: t\n# tags: a\nx: 1\n", "# description:"),
        ("# title: t\n# description: d\nx: 1\n", "# tags:"),
        (
            "# title: t\n# description:\n# tags: a\nx: 1\n",
            "# description:",
        ),
        (
            "# title: t\n# description: d\n# tags: a,b,c,d,e,f,g,h,i\nx: 1\n",
            "more than 8",
        ),
    ] {
        assert!(parse_header(text).unwrap_err().contains(needle), "{text:?}");
    }
}

#[test]
fn ranking_prefers_tags_then_titles_and_folds_plurals() {
    let c = corpus();
    let r = examples::find_in(&c, "decision diamond", &FindOptions::default()).unwrap();
    assert_eq!(r.matches[0].path, "examples/decision-diamond.boxscape.yaml");
    let r = examples::find_in(
        &c,
        "swim lane with labeled connectors",
        &FindOptions::default(),
    )
    .unwrap();
    assert_eq!(
        r.matches[0].skill, "draw-swimlane-diagram",
        "{:?}",
        r.matches
    );
    let r = examples::find_in(&c, "badges", &FindOptions::default()).unwrap();
    assert_eq!(r.matches[0].skill, "fit-diagram-text");
    assert!(r.matches[0].score > 0);
    // Scores are sorted descending, ties broken by skill then path.
    let r = examples::find_in(&c, "labels", &FindOptions::default()).unwrap();
    let scores: Vec<u32> = r.matches.iter().map(|m| m.score).collect();
    let mut sorted = scores.clone();
    sorted.sort_by(|a, b| b.cmp(a));
    assert_eq!(scores, sorted);
}

#[test]
fn filters_limit_and_content() {
    let c = corpus();
    let r = examples::find_in(
        &c,
        "labels",
        &FindOptions {
            skill: Some("route-diagram-connectors".into()),
            ..FindOptions::default()
        },
    )
    .unwrap();
    assert!(
        r.matches
            .iter()
            .all(|m| m.skill == "route-diagram-connectors")
    );
    let r = examples::find_in(
        &c,
        "labels",
        &FindOptions {
            tag: Some("spacing".into()),
            ..FindOptions::default()
        },
    )
    .unwrap();
    assert_eq!(r.matches.len(), 1);
    let r = examples::find_in(
        &c,
        "labels",
        &FindOptions {
            limit: 1,
            ..FindOptions::default()
        },
    )
    .unwrap();
    assert_eq!(r.matches.len(), 1);
    assert!(r.matches[0].content.is_none());
}

#[test]
fn no_match_is_an_empty_list_with_a_hint_listing_tags() {
    let r = examples::find_in(&corpus(), "zebra", &FindOptions::default()).unwrap();
    assert!(r.matches.is_empty());
    let hint = r.hint.unwrap();
    assert!(
        hint.contains("badge") && hint.contains("swim-lane"),
        "{hint}"
    );
}

#[test]
fn bad_queries_and_limits_are_usage_errors() {
    let c = corpus();
    for q in ["", "   ", &"x".repeat(201)] {
        let e = examples::find_in(&c, q, &FindOptions::default()).unwrap_err();
        assert_eq!(e.code(), "skills.example_query", "{q:?}");
    }
    for limit in [0, 21] {
        let e = examples::find_in(
            &c,
            "labels",
            &FindOptions {
                limit,
                ..FindOptions::default()
            },
        )
        .unwrap_err();
        assert_eq!(e.code(), "skills.example_query");
    }
}

#[test]
fn shipped_examples_are_found_by_their_own_title_first() {
    let shipped = examples::index();
    assert!(!shipped.is_empty());
    for e in shipped {
        let r = examples::find_in(
            shipped,
            &e.title,
            &FindOptions {
                limit: 20,
                ..FindOptions::default()
            },
        )
        .unwrap();
        assert_eq!(
            r.matches[0].path,
            e.path,
            "{}: {:?}",
            e.title,
            r.matches
                .iter()
                .map(|m| (&m.path, m.score))
                .collect::<Vec<_>>()
        );
        assert_eq!(r.matches[0].skill, e.skill);
    }
}

#[test]
fn include_content_returns_the_file() {
    let r = examples::find(
        "starter",
        &FindOptions {
            include_content: true,
            ..FindOptions::default()
        },
    )
    .unwrap();
    let m = &r.matches[0];
    let file = boxscape_core::skills::file(&m.skill, &m.path).unwrap();
    assert_eq!(m.content.as_deref(), Some(file.text()));
}

proptest! {
    #[test]
    fn search_is_deterministic_and_order_independent(words in proptest::collection::vec("[a-z]{3,8}", 1..5)) {
        let c = corpus();
        let q1 = words.join(" ");
        let mut rev = words.clone();
        rev.reverse();
        let q2 = rev.join(" ");
        let a = examples::find_in(&c, &q1, &FindOptions::default()).unwrap();
        let b = examples::find_in(&c, &q1, &FindOptions::default()).unwrap();
        let r = examples::find_in(&c, &q2, &FindOptions::default()).unwrap();
        prop_assert_eq!(&a, &b);
        prop_assert_eq!(&a.matches, &r.matches);
    }
}

#[test]
fn json_and_text_views_follow_the_contract() {
    let r = examples::find_in(&corpus(), "badge", &FindOptions::default()).unwrap();
    let v = examples::result_value(&r);
    assert_eq!(v["schema_version"], "1");
    assert_eq!(v["query"], "badge");
    assert_eq!(v["matches"][0]["skill"], "fit-diagram-text");
    assert!(v["matches"][0].get("content").is_none());
    assert!(v["hint"].is_null());
    let text = examples::result_text(&r);
    assert!(
        text.starts_with(&format!(
            "{} fit-diagram-text/examples/badge.boxscape.yaml Badge on a box",
            r.matches[0].score
        )),
        "{text}"
    );
}
