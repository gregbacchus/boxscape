//! Round-trip laws (FR-040, INV-M1): canonical text parses back to the same model and is a fixed point.
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

mod support;

use boxscape_core::canon::canonical_text;
use boxscape_core::limits::Limits;
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Loaded, load};
use proptest::prelude::*;

fn run(text: &str) -> Loaded {
    load(
        text.as_bytes(),
        &Limits::default(),
        &InMemoryResolver::new(),
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    #[test]
    fn canonical_text_parses_back_to_the_same_model(d in support::generate::diagram()) {
        let text = canonical_text(&d);
        let l = run(&text);
        prop_assert!(l.is_valid(), "{:?}\n{}", l.diagnostics, text);
        prop_assert_eq!(l.diagram.as_ref(), Some(&d), "text was:\n{}", text);
    }

    #[test]
    fn canonicalization_is_idempotent(d in support::generate::diagram()) {
        let once = canonical_text(&d);
        let l = run(&once);
        let twice = boxscape_core::canon::canonicalize(&l).unwrap();
        prop_assert_eq!(once, twice);
    }
}
