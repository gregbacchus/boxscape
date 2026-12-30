//! Feature 009: callouts.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::canon;
use boxscape_core::geom::resolve;
use boxscape_core::geom::result::{Rect, ResolvedGeometry};
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Limits, load};

const HEAD: &str = "boxscape: \"0.1\"\ntitle: T\n";
const BOXES: &str = "elements:
  api:
    type: box
    text: API
  db:
    type: box
    text: Database
connectors:
  query:
    from: api.right
    to: db.left
";

fn run(body: &str) -> (Option<ResolvedGeometry>, Vec<String>) {
    let loaded = load(
        format!("{HEAD}{body}").as_bytes(),
        &Limits::default(),
        &InMemoryResolver::new(),
    );
    let r = resolve(&loaded, &Limits::default());
    let codes = r.diagnostics.iter().map(|d| d.code.to_string()).collect();
    (r.geometry, codes)
}

fn solve(body: &str) -> ResolvedGeometry {
    let (g, codes) = run(body);
    assert!(codes.is_empty(), "{codes:?}");
    g.unwrap()
}

fn r(r: Rect) -> [i64; 4] {
    [r.x, r.y, r.w, r.h].map(boxscape_core::value::Num::thousandths)
}

fn overlap(a: Rect, b: Rect) -> bool {
    let (a, b) = (r(a), r(b));
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

#[test]
fn a_callout_is_centered_at_its_point_and_its_lead_line_reaches_the_target() {
    let g = solve(&format!(
        "{BOXES}callouts:\n  n:\n    text: Retries\n    target: api.top\n    at: [0, -100]\n"
    ));
    let c = &g.callouts["n"];
    let b = r(c.r#box);
    assert_eq!([b[0] + b[2] / 2, b[1] + b[3] / 2], [0, -100_000]);
    let leader = c.leader.as_ref().unwrap();
    let api = r(g.elements["api"].abs);
    assert_eq!(leader.to.x.thousandths(), api[0] + api[2] / 2);
    assert_eq!(leader.to.y.thousandths(), api[1]);
}

#[test]
fn callouts_never_move_anything_else() {
    let without = solve(BOXES);
    let with = solve(&format!(
        "{BOXES}callouts:\n  n:\n    text: Retries three times\n    target: api\n"
    ));
    assert_eq!(without.elements, with.elements);
    assert_eq!(without.connectors, with.connectors);
}

#[test]
fn automatic_placement_overlaps_nothing() {
    let g = solve(&format!(
        "{BOXES}callouts:
  a:
    text: Retries three times before giving up
    target: api
  b:
    text: Primary only
    target: db
  c:
    text: Over TLS
    target: query
"
    ));
    let boxes: Vec<Rect> = g.callouts.values().map(|c| c.r#box).collect();
    for (i, a) in boxes.iter().enumerate() {
        for e in g.elements.values() {
            assert!(!overlap(*a, e.abs), "callout {i} overlaps an element");
        }
        for b in &boxes[i + 1..] {
            assert!(!overlap(*a, *b), "callouts overlap");
        }
    }
}

#[test]
fn callouts_hug_their_text_and_wrap() {
    let long = "word ".repeat(60);
    let body = format!(
        "{BOXES}callouts:\n  a:\n    text: {long}end\n    target: api\n  b:\n    text: hi\n    target: db\n"
    );
    let g = solve(&body);
    let (a, b) = (&g.callouts["a"], &g.callouts["b"]);
    assert!(r(a.r#box)[2] <= 200_000 && a.text.lines.len() > 1);
    assert!(r(b.r#box)[2] < 60_000);
    // A share group opts back into one width.
    let g = solve(&format!(
        "styles:\n  - select: callout\n    set:\n      width.share: notes\n{body}"
    ));
    assert_eq!(r(g.callouts["a"].r#box)[2], r(g.callouts["b"].r#box)[2]);
}

#[test]
fn the_accent_bar_is_on_the_side_the_lead_line_leaves_from() {
    for (at, side) in [
        ("[-300, 25]", 0),
        ("[600, 25]", 1),
        ("[80, -200]", 2),
        ("[80, 300]", 3),
    ] {
        let g = solve(&format!(
            "{BOXES}callouts:\n  n:\n    text: note\n    target: api\n    at: {at}\n"
        ));
        let c = &g.callouts["n"];
        let (b, bar) = (r(c.r#box), r(c.bar.unwrap()));
        let from = c.leader.as_ref().unwrap().from;
        let (fx, fy) = (from.x.thousandths(), from.y.thousandths());
        // The box was left of, right of, above or below the target.
        match side {
            0 => assert_eq!(
                (bar[0] + bar[2], fx, bar[3]),
                (b[0] + b[2], b[0] + b[2], b[3])
            ),
            1 => assert_eq!((bar[0], fx, bar[3]), (b[0], b[0], b[3])),
            2 => assert_eq!(
                (bar[1] + bar[3], fy, bar[2]),
                (b[1] + b[3], b[1] + b[3], b[2])
            ),
            _ => assert_eq!((bar[1], fy, bar[2]), (b[1], b[1], b[2])),
        }
    }
    let note = solve(&format!(
        "{BOXES}callouts:\n  n:\n    text: x\n    at: [0, -200]\n"
    ));
    let c = &note.callouts["n"];
    assert_eq!(r(c.bar.unwrap())[0], r(c.r#box)[0]);
}

#[test]
fn a_note_needs_a_position_and_unknown_targets_are_named() {
    let (_, codes) = run(&format!("{BOXES}callouts:\n  n:\n    text: x\n"));
    assert_eq!(codes, ["schema.missing_property"]);
    let (_, codes) = run(&format!(
        "{BOXES}callouts:\n  n:\n    text: x\n    target: nope\n"
    ));
    assert_eq!(codes, ["ref.unknown_element"]);
    let (_, codes) = run(&format!(
        "{BOXES}callouts:\n  api:\n    text: x\n    at: [0, 0]\n"
    ));
    assert_eq!(codes, ["id.duplicate"]);
}

#[test]
fn an_authored_callout_on_top_of_something_is_warned_about() {
    let (g, codes) = run(&format!(
        "{BOXES}callouts:\n  n:\n    text: x\n    at: [\"api.center\", \"api.center\"]\n"
    ));
    assert!(g.is_some());
    assert_eq!(codes, ["layout.callout_overlap"]);
}

#[test]
fn canonical_form_round_trips() {
    let doc = format!(
        "{HEAD}\n{}\ncallouts:\n  n:\n    text: Over TLS\n    target: query@0.25\n    at: [10, 20]\n",
        BOXES.replace("connectors:", "\nconnectors:")
    );
    let loaded = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(loaded.diagnostics.is_empty(), "{:?}", loaded.diagnostics);
    assert_eq!(canon::canonicalize(&loaded).unwrap(), doc);
}
