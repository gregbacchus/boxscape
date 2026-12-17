//! Containers: kinds and slots, layout data, padding, children, nested ids (FR-012 to FR-015a, US4).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::limits::Limits;
use boxscape_core::model::{Body, ContainerKind, Id, LayoutMode, Slot};
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Loaded, load};

fn run(elements: &str) -> Loaded {
    let doc = format!("boxscape: \"0.1\"\ntitle: T\nelements:\n{elements}");
    load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new())
}

fn codes(l: &Loaded) -> Vec<String> {
    l.diagnostics.iter().map(|d| d.code.clone()).collect()
}

fn clean(l: &Loaded) {
    assert!(l.diagnostics.is_empty(), "{:#?}", l.diagnostics);
}

#[test]
fn every_kind_accepts_its_own_slots() {
    let l = run("  g:
    type: container
    slots:
      title: Group
  c:
    type: container
    kind: card
    slots:
      header: Head
      footer: Foot
  p:
    type: container
    kind: panel
    slots:
      title: T
      subtitle: S
  l:
    type: container
    kind: lane
    slots:
      header:
        type: text
        text: Lane
");
    clean(&l);
    let d = l.diagram.unwrap();
    let card = d.elements[&Id::parse("c").unwrap()].container().unwrap();
    assert_eq!(card.kind, ContainerKind::Card);
    assert_eq!(card.slots["header"], Slot::Text("Head".into()));
    let lane = d.elements[&Id::parse("l").unwrap()].container().unwrap();
    assert!(matches!(lane.slots["header"], Slot::Element(_)));
}

#[test]
fn a_slot_the_kind_lacks_is_an_error_with_a_hint() {
    let l = run("  c:
    type: container
    kind: card
    slots:
      title: nope
      heder: typo
");
    let c = codes(&l);
    assert_eq!(
        c.iter().filter(|c| *c == "slot.unknown").count(),
        2,
        "{c:?}"
    );
    let typo = l
        .diagnostics
        .iter()
        .find(|d| d.message.contains("heder"))
        .unwrap();
    assert_eq!(typo.hint.as_deref(), Some("Did you mean 'header'?"));
    let title = l
        .diagnostics
        .iter()
        .find(|d| d.message.contains("'title'"))
        .unwrap();
    assert!(title.hint.as_ref().unwrap().contains("header, footer"));
}

#[test]
fn the_icon_slot_waits_for_feature_005() {
    let l = run("  c:
    type: container
    slots:
      icon: star
");
    let d = l
        .diagnostics
        .iter()
        .find(|d| d.code == "slot.unknown")
        .unwrap();
    assert!(d.hint.as_ref().unwrap().contains("005"), "{d:?}");
}

#[test]
fn layout_modes_and_properties_round_trip() {
    let l = run("  s:
    type: container
    layout:
      mode: stack
      direction: row
      gap: 8
      align: centre
      justify: space-between
      wrap: true
    padding: [4, 8, 4, 8]
    clip: true
    size: [fill, fit]
  g:
    type: container
    layout:
      mode: grid
      columns: 3
      gap: $space.2
    padding: $space.3
");
    assert!(
        l.diagnostics.iter().all(|d| d.code == "ref.unknown_token"),
        "{:#?}",
        l.diagnostics
    );
    let d = l.diagram.unwrap();
    let s = d.elements[&Id::parse("s").unwrap()].container().unwrap();
    assert_eq!(s.layout.as_ref().unwrap().mode, LayoutMode::Stack);
    assert!(s.clip);
    let canon = boxscape_core::canon::canonical_text(&d);
    let again = load(
        canon.as_bytes(),
        &Limits::default(),
        &InMemoryResolver::new(),
    );
    assert_eq!(again.diagram.unwrap(), d);
}

#[test]
fn layout_errors_are_located() {
    let l = run("  a:
    type: container
    layout:
      mode: masonry
  b:
    type: container
    layout:
      direction: row
  c:
    type: container
    layout:
      mode: grid
  d:
    type: container
    layout:
      mode: grid
      columns: 0
  e:
    type: container
    layout:
      mode: stack
      columns: 2
  f:
    type: container
    layout:
      mode: grid
      columns: 2
      direction: row
");
    let c = codes(&l);
    assert!(c.contains(&"schema.bad_enum".to_string()), "{c:?}");
    assert!(c.contains(&"schema.missing_property".to_string()), "{c:?}");
    assert_eq!(
        c.iter().filter(|c| *c == "schema.bad_value").count(),
        3,
        "{c:?}"
    );
    for d in &l.diagnostics {
        assert!(d.location.as_ref().unwrap().line.is_some(), "{d:?}");
    }
}

#[test]
fn children_nest_and_ids_are_diagram_wide() {
    let l = run("  outer:
    type: container
    children:
      inner:
        type: container
        children:
          leaf:
            type: box
          dup:
            type: box
  dup:
    type: box
");
    let dup: Vec<_> = l
        .diagnostics
        .iter()
        .filter(|d| d.code == "id.duplicate")
        .collect();
    assert_eq!(dup.len(), 1, "{:#?}", l.diagnostics);
    assert!(dup[0].related.len() == 1);
    let d = l.diagram.unwrap();
    let outer = d.elements[&Id::parse("outer").unwrap()]
        .container()
        .unwrap();
    let Body::Container(inner) = &outer.children[&Id::parse("inner").unwrap()].body else {
        panic!("inner is a container");
    };
    assert!(inner.children.contains_key(&Id::parse("leaf").unwrap()));
}

#[test]
fn connectors_may_target_nested_elements() {
    let doc = "boxscape: \"0.1\"\ntitle: T\nelements:\n  c:\n    type: container\n    children:\n      a:\n        type: box\n  b:\n    type: box\nconnectors:\n  k:\n    from: a\n    to: b\n";
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    clean(&l);
}

#[test]
fn nested_content_is_checked_too() {
    let l = run("  c:
    type: container
    children:
      a:
        type: box
        size: [10, -1]
        style:
          fill: red
");
    let c = codes(&l);
    assert!(c.contains(&"schema.bad_value".to_string()), "{c:?}");
    assert!(c.contains(&"schema.wrong_type".to_string()), "{c:?}");
    let d = l
        .diagnostics
        .iter()
        .find(|d| d.code == "schema.bad_value")
        .unwrap();
    assert_eq!(d.location.as_ref().unwrap().id.as_deref(), Some("a"));
}

#[test]
fn the_element_limit_counts_nested_elements() {
    let limits = Limits {
        elements: 3,
        ..Limits::default()
    };
    let doc = "boxscape: \"0.1\"\ntitle: T\nelements:\n  c:\n    type: container\n    children:\n      a:\n        type: box\n      b:\n        type: box\n      d:\n        type: box\n";
    let l = load(doc.as_bytes(), &limits, &InMemoryResolver::new());
    assert!(
        codes(&l).contains(&"limit.elements".to_string()),
        "{:?}",
        codes(&l)
    );
}
