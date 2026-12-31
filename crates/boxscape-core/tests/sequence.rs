//! Feature 011: sequence diagrams.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::canon;
use boxscape_core::geom::resolve;
use boxscape_core::geom::result::{Rect, SequenceGeometry};
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Limits, Loaded, load};

fn doc(body: &str) -> String {
    format!("boxscape: \"0.1\"\ntitle: T\n\nelements:\n  s:\n    type: sequence\n{body}")
}

const BASIC: &str = "    participants:\n      a: Alice\n      b: Bob\n      c: Carol\n    steps:\n      - from: a\n        to: b\n        text: A rather long request label that has to fit between the two lifelines\n        activate: true\n      - from: b\n        to: b\n        text: think\n      - fragment: alt\n        text: ok\n        steps:\n          - from: b\n            to: c\n            text: store\n            type: async\n        else:\n          - text: not ok\n            steps:\n              - note: nothing to do\n                over: b\n      - divider: Later\n      - delay: a day later\n      - ref: Cleanup\n        over:\n          - a\n          - c\n      - from: b\n        to: a\n        text: done\n        type: reply\n        deactivate: true\n";

fn read(body: &str) -> Loaded {
    load(
        doc(body).as_bytes(),
        &Limits::default(),
        &InMemoryResolver::new(),
    )
}

fn geometry(body: &str) -> SequenceGeometry {
    let loaded = read(body);
    assert!(loaded.diagnostics.is_empty(), "{:?}", loaded.diagnostics);
    let r = resolve(&loaded, &Limits::default());
    let g = r.geometry.unwrap_or_else(|| panic!("{:?}", r.diagnostics));
    g.elements["s"].sequence.clone().unwrap()
}

fn r(r: Rect) -> [i64; 4] {
    [r.x, r.y, r.w, r.h].map(boxscape_core::value::Num::thousandths)
}

#[test]
fn heads_are_equal_labels_fit_and_time_runs_down() {
    let g = geometry(BASIC);
    let heads: Vec<_> = g.participants.iter().map(|p| r(p.r#box)).collect();
    assert_eq!(heads.len(), 3);
    assert!(
        heads
            .windows(2)
            .all(|w| w[0][2] == w[1][2] && w[0][3] == w[1][3] && w[0][0] + w[0][2] < w[1][0])
    );
    let first = &g.messages[0];
    let label = first.text.as_ref().unwrap();
    let (from, to) = (
        first.points[0].x.thousandths(),
        first.points[1].x.thousandths(),
    );
    assert!(label.at.x.thousandths() >= from.min(to));
    assert!(label.at.x.thousandths() + label.width.thousandths() <= from.max(to));
    assert!(label.lines.len() > 1, "long labels wrap");
    let ys: Vec<_> = g
        .messages
        .iter()
        .map(|m| m.points[0].y.thousandths())
        .collect();
    assert!(ys.windows(2).all(|w| w[0] < w[1]), "{ys:?}");
    assert_eq!(g.messages.len(), 4);
    assert_eq!(g.activations.len(), 1);
    assert_eq!(g.fragments.len(), 1);
    assert_eq!((g.notes.len(), g.rules.len()), (2, 2));
}

#[test]
fn canonical_form_round_trips() {
    let text = doc(BASIC);
    let loaded = read(BASIC);
    assert!(loaded.diagnostics.is_empty(), "{:?}", loaded.diagnostics);
    assert_eq!(canon::canonicalize(&loaded).unwrap(), text);
}

#[test]
fn every_problem_is_reported_at_once() {
    let loaded = read(
        "    participants:\n      a: A\n      b: B\n    steps:\n      - from: a\n        to: bee\n        text: x\n      - from: b\n        to: a\n        type: reply\n      - from: a\n        to: b\n        deactivate: true\n      - from: a\n        to: b\n        create: true\n",
    );
    let codes: Vec<&str> = loaded.diagnostics.iter().map(|d| &*d.code).collect();
    for want in [
        "ref.unknown_participant",
        "sequence.reply_without_call",
        "sequence.not_active",
        "sequence.lifetime",
    ] {
        assert!(codes.contains(&want), "{want}: {codes:?}");
    }
}

#[test]
fn creation_destruction_and_outside_messages() {
    let g = geometry(
        "    participants:\n      a: A\n      b: B\n    steps:\n      - to: a\n        text: found\n      - from: a\n        to: b\n        create: true\n      - from: a\n        to: b\n        destroy: true\n      - from: a\n        text: lost\n",
    );
    assert!(r(g.participants[1].r#box)[1] > r(g.participants[0].r#box)[1]);
    assert!(g.messages[2].destroy.is_some());
    assert!(g.participants[1].lifeline[1].y < g.participants[0].lifeline[1].y);
    assert!(g.messages[0].found && g.messages[3].lost);
}

#[test]
fn a_sequence_is_drawn_and_sized_to_its_content() {
    let text = doc(BASIC);
    let png = boxscape_core::render::png(
        text.as_bytes(),
        &Limits::default(),
        &InMemoryResolver::new(),
        false,
    )
    .unwrap();
    assert!(png.width > 300 && png.height > 300);
}

#[test]
fn a_participant_cannot_create_itself() {
    let loaded = read(
        "    participants:\n      a: A\n    steps:\n      - from: a\n        to: a\n        create: true\n",
    );
    assert!(
        loaded
            .diagnostics
            .iter()
            .any(|d| d.code == "sequence.lifetime")
    );
}

#[test]
fn creation_in_a_further_branch_counts_afterwards() {
    let loaded = read(
        "    participants:\n      a: A\n      b: B\n    steps:\n      - fragment: alt\n        steps: []\n        else:\n          - steps:\n              - from: a\n                to: b\n                create: true\n      - from: a\n        to: b\n",
    );
    assert!(loaded.diagnostics.is_empty(), "{:?}", loaded.diagnostics);
}

#[test]
fn only_the_first_unknown_names_get_a_suggestion() {
    let steps = "      - from: a\n        to: bb\n".repeat(30);
    let loaded = read(&format!(
        "    participants:\n      a: A\n      bc: B\n    steps:\n{steps}"
    ));
    let guessed = loaded
        .diagnostics
        .iter()
        .filter(|d| {
            d.hint
                .as_deref()
                .is_some_and(|h| h.starts_with("Did you mean"))
        })
        .count();
    assert_eq!((loaded.diagnostics.len(), guessed), (30, 20));
}
