//! Order independence: shuffled property order canonicalizes to identical bytes (FR-003). The order of
//! `elements` and `children` is the authored order and is preserved (feature 005, FR-044).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

mod support;

use boxscape_core::canon::{canonicalize, to_node};
use boxscape_core::limits::Limits;
use boxscape_core::load;
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::yaml::emit;
use proptest::prelude::*;
use support::generate::{Rng, shuffle};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    #[test]
    fn shuffled_property_order_has_identical_canonical_text(d in support::generate::diagram(), seed in 1u64..u64::MAX) {
        let mut node = to_node(&d);
        let canonical = emit(&node);
        // `theme` and `styles` are order-significant lists; shuffle only reorders mappings and leaves lists alone.
        shuffle(&mut node, &mut Rng(seed));
        let shuffled = emit(&node);
        let l = load(shuffled.as_bytes(), &Limits::default(), &InMemoryResolver::new());
        prop_assert!(l.is_valid(), "{:?}\n{}", l.diagnostics, shuffled);
        prop_assert_eq!(canonicalize(&l).unwrap(), canonical);
    }
}

#[test]
fn class_and_label_order_do_not_matter() {
    let a = "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n    class:\n      - zed\n      - alpha\n      - zed\nconnectors:\n  c:\n    from: a\n    to: a\n    labels:\n      - text: two\n        at: end\n      - text: one\n        at: start\n";
    let b = "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    class:\n      - alpha\n      - zed\n    type: box\nconnectors:\n  c:\n    labels:\n      - at: start\n        text: one\n      - at: end\n        text: two\n    to: a\n    from: a\n";
    let run = |s: &str| {
        canonicalize(&load(
            s.as_bytes(),
            &Limits::default(),
            &InMemoryResolver::new(),
        ))
        .unwrap()
    };
    assert_eq!(run(a), run(b));
}
