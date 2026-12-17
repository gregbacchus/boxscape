//! Fuzz: arbitrary bytes never panic, limits are honoured, nothing recurses unboundedly (INV-S1, INV-S2).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::limits::Limits;
use boxscape_core::yaml::{emit, parse};
use proptest::prelude::*;

fn tight() -> Limits {
    Limits {
        size_bytes: 8 * 1024,
        depth: 8,
        string_bytes: 256,
        work: 20_000,
        ..Limits::default()
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    #[test]
    fn arbitrary_bytes_never_panic(bytes in prop::collection::vec(any::<u8>(), 0..1500)) {
        let _ = parse(&bytes, &tight());
    }

    #[test]
    fn yaml_flavoured_garbage_never_panics(s in "[ \\-:#|>\"'\\[\\]{}&*!?%@a-z0-9\n\t,.~]{0,600}") {
        let p = parse(s.as_bytes(), &tight());
        // Anything accepted without errors must survive an emit/parse cycle.
        if p.diagnostics.iter().all(|d| d.severity != boxscape_core::diag::Severity::Error) {
            let out = emit(&p.node);
            let again = parse(out.as_bytes(), &Limits::default());
            prop_assert!(again.diagnostics.is_empty(), "{:?} from {:?}", again.diagnostics, out);
            prop_assert!(again.node.structure_eq(&p.node), "{:?} -> {:?}", s, out);
        }
    }

    #[test]
    fn deep_dash_chains_hit_the_depth_limit(n in 1usize..200) {
        let s = "- ".repeat(n) + "x\n";
        let p = parse(s.as_bytes(), &tight());
        if n > 8 {
            prop_assert!(p.diagnostics.iter().any(|d| d.code == "limit.depth"));
        }
    }

    #[test]
    fn work_budget_bounds_the_parse(n in 1usize..2000) {
        let s = "a: 1\n".repeat(n);
        let limits = Limits { work: 100, ..Limits::default() };
        let p = parse(s.as_bytes(), &limits);
        if n > 200 {
            prop_assert!(p.diagnostics.iter().any(|d| d.code == "limit.work"));
        }
    }
}

/// Regression: found by proptest in CI. A plain scalar containing a comma was emitted unquoted inside a
/// flow pair, so the output no longer parsed back to the same structure.
#[test]
fn comma_in_a_plain_scalar_survives_emit_and_reparse() {
    for s in ["- ,\n", "-\n", "- a,b\n- c\n", "a: ,\n"] {
        let p = parse(s.as_bytes(), &tight());
        if p.diagnostics
            .iter()
            .any(|d| d.severity == boxscape_core::diag::Severity::Error)
        {
            continue;
        }
        let out = emit(&p.node);
        let again = parse(out.as_bytes(), &Limits::default());
        assert!(
            again.diagnostics.is_empty(),
            "{:?} from {out:?}",
            again.diagnostics
        );
        assert!(again.node.structure_eq(&p.node), "{s:?} -> {out:?}");
    }
}
