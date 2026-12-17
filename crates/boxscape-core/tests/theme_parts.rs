//! Parts of a box (`::badge`, `::zone`): selectors and the part cascade (006 contracts/part-styling.md).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::limits::Limits;
use boxscape_core::model::{Id, Scalar};
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::theme::effective_part_style;
use boxscape_core::theme::selector::{Selector, Subject};
use boxscape_core::value::Num;
use boxscape_core::{Loaded, load};

fn run(doc: &str) -> Loaded {
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    l
}

fn text(s: &str) -> Option<Scalar> {
    Some(Scalar::Text(s.into()))
}

#[test]
fn badge_and_zone_are_selector_parts() {
    assert!(Selector::parse("box::badge").is_ok());
    assert!(Selector::parse(".rose::badge").is_ok());
    assert!(Selector::parse("box::zone").is_ok());
}

#[test]
fn slotted_rules_match_only_their_part_and_box_rules_never_match_parts() {
    let badge = Subject::new("box", &["rose"]).with_slot("badge");
    let plain = Subject::new("box", &["rose"]);
    let zone = Subject::new("box", &[]).with_slot("zone");
    let s = Selector::parse("box::badge").unwrap();
    assert!(s.matches(&badge, &[]));
    assert!(!s.matches(&plain, &[]));
    assert!(!s.matches(&zone, &[]));
    assert!(!Selector::parse("box").unwrap().matches(&badge, &[]));
    assert!(
        Selector::parse(".rose::badge")
            .unwrap()
            .matches(&badge, &[])
    );
}

const DOC: &str = "boxscape: \"0.1\"
title: T
styles:
  - select: box
    set:
      fill: \"#111111\"
      stroke.width: 9
      text.color: \"#222222\"
      font.size: 20
      line.height: 1.5
  - select: box::badge
    set:
      fill: \"#333333\"
      font.size: 10
  - select: .hot::badge
    set:
      fill: \"#aa0000\"
elements:
  a:
    type: box
    class:
      - hot
";

#[test]
fn a_part_starts_from_inherited_text_properties_not_box_properties() {
    let l = run(DOC);
    let id = Id::parse("a").unwrap();
    let s = effective_part_style(&l, &id, "badge", &[], None);
    // Rule fill beats nothing from the box; stroke width of the box does not flow into the part.
    assert_eq!(s.0.get("fill").cloned(), text("#333333"));
    assert_eq!(s.0.get("stroke.width"), None);
    // line.height inherited from the box; font.size set by the part rule.
    assert_eq!(
        s.0.get("line.height"),
        Some(&Scalar::Number(Num::from_thousandths(1_500)))
    );
    assert_eq!(
        s.0.get("font.size"),
        Some(&Scalar::Number(Num::from_thousandths(10_000)))
    );
}

#[test]
fn part_classes_and_inline_style_apply_in_order() {
    let l = run(DOC);
    let id = Id::parse("a").unwrap();
    let hot = vec!["hot".to_string()];
    let s = effective_part_style(&l, &id, "badge", &hot, None);
    assert_eq!(s.0.get("fill").cloned(), text("#aa0000"));
    let mut inline = boxscape_core::model::Style::default();
    inline
        .0
        .insert("fill".into(), Scalar::Text("#00ff00".into()));
    let s = effective_part_style(&l, &id, "badge", &hot, Some(&inline));
    assert_eq!(s.0.get("fill").cloned(), text("#00ff00"));
}

#[test]
fn a_zone_without_rules_looks_like_the_boxes_text() {
    let l = run(DOC);
    let id = Id::parse("a").unwrap();
    let s = effective_part_style(&l, &id, "zone", &[], None);
    assert_eq!(
        s.0.get("font.size"),
        Some(&Scalar::Number(Num::from_thousandths(20_000)))
    );
    assert_eq!(s.0.get("text.color").cloned(), text("#222222"));
    assert_eq!(s.0.get("fill"), None);
}

#[test]
fn the_built_in_muted_and_small_classes_style_zones_badges_and_elements() {
    let l = run(
        "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n    class:\n      - muted\n",
    );
    let id = Id::parse("a").unwrap();
    let muted = vec!["muted".to_string()];
    let small = vec!["small".to_string()];
    for slot in ["zone", "badge"] {
        let m = effective_part_style(&l, &id, slot, &muted, None);
        assert_eq!(
            m.0.get("text.color").cloned(),
            text("$color.text-muted").map(|_| Scalar::Text("#64748b".into())),
            "{slot}"
        );
        let s = effective_part_style(&l, &id, slot, &small, None);
        assert_eq!(
            s.0.get("font.size"),
            Some(&Scalar::Number(Num::from_thousandths(12_000))),
            "{slot}"
        );
    }
    // On the element itself.
    let own = boxscape_core::theme::effective_style(&l, &id);
    assert_eq!(
        own.0.get("text.color").cloned(),
        Some(Scalar::Text("#64748b".into()))
    );
}
