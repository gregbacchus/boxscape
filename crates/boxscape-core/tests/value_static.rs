//! Static checks on value forms: unknown ids and slots, cycles, chain depth, tokens (FR-011c).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::limits::Limits;
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Loaded, load};

fn run(elements: &str, limits: &Limits) -> Loaded {
    let doc = format!(
        "boxscape: \"0.1\"\ntitle: T\ntheme:\n  - boxscape/default@1\nelements:\n{elements}"
    );
    load(doc.as_bytes(), limits, &InMemoryResolver::new())
}

fn codes(l: &Loaded) -> Vec<String> {
    l.diagnostics.iter().map(|d| d.code.clone()).collect()
}

#[test]
fn valid_references_are_clean() {
    let l = run(
        "  a:
    type: box
    at: [0, 0]
    size: [100, 40]
  b:
    type: box
    at: [\"a.right + 20\", \"a.top\"]
    size: [$space.4, 40]
  c:
    type: container
    kind: card
    slots:
      header: H
  d:
    type: box
    at: [\"c.header.left\", \"c.bottom - 8\"]
",
        &Limits::default(),
    );
    assert!(l.diagnostics.is_empty(), "{:#?}", l.diagnostics);
}

#[test]
fn unknown_element_and_slot_are_reported_with_hints() {
    let l = run(
        "  a:
    type: box
  b:
    type: box
    at: [\"aa.right\", \"a.top\"]
  c:
    type: container
    kind: card
    slots:
      header: H
  d:
    type: box
    at: [\"c.heder.left\", 0]
  e:
    type: box
    at: [\"a.top.left\", 0]
",
        &Limits::default(),
    );
    let c = codes(&l);
    assert!(c.contains(&"ref.unknown_element".to_string()), "{c:?}");
    assert_eq!(
        c.iter().filter(|c| *c == "ref.unknown_slot").count(),
        2,
        "{c:?}"
    );
    let e = l
        .diagnostics
        .iter()
        .find(|d| d.code == "ref.unknown_element")
        .unwrap();
    assert_eq!(e.hint.as_deref(), Some("Did you mean 'a'?"));
    let s = l
        .diagnostics
        .iter()
        .find(|d| d.message.contains("heder"))
        .unwrap();
    assert_eq!(s.hint.as_deref(), Some("Did you mean 'header'?"));
}

#[test]
fn cycles_list_every_element_involved() {
    let l = run(
        "  a:
    type: box
    at: [\"b.right\", 0]
  b:
    type: box
    at: [\"c.right\", 0]
  c:
    type: box
    at: [\"a.right\", 0]
  s:
    type: box
    size: [\"s.right\", 10]
  ok:
    type: box
",
        &Limits::default(),
    );
    let cyc: Vec<_> = l
        .diagnostics
        .iter()
        .filter(|d| d.code == "value.cycle")
        .collect();
    assert_eq!(cyc.len(), 2, "{:#?}", l.diagnostics);
    let big = cyc
        .iter()
        .find(|d| d.message.contains("a -> b -> c"))
        .unwrap_or_else(|| panic!("{cyc:#?}"));
    assert!(big.related.len() >= 2);
}

#[test]
fn long_chains_hit_the_depth_limit() {
    let mut els = String::from("  e0:\n    type: box\n");
    for i in 1..8 {
        els.push_str(&format!(
            "  e{i}:\n    type: box\n    at: [\"e{}.right\", 0]\n",
            i - 1
        ));
    }
    let limits = Limits {
        ref_depth: 4,
        ..Limits::default()
    };
    let l = run(&els, &limits);
    assert!(
        codes(&l).contains(&"limit.ref_depth".to_string()),
        "{:?}",
        codes(&l)
    );
    assert!(run(&els, &Limits::default()).diagnostics.is_empty());
}

#[test]
fn unknown_tokens_in_values_are_reported() {
    let l = run(
        "  a:
    type: box
    size: [$space.nope, 10]
    margin: $space.missing
  b:
    type: box
    at: [\"a.right + $space.gone\", 0]
",
        &Limits::default(),
    );
    let n = codes(&l)
        .iter()
        .filter(|c| *c == "ref.unknown_token")
        .count();
    assert_eq!(n, 3, "{:#?}", l.diagnostics);
}
