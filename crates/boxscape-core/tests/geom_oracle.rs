//! The geometry resolver against the independent oracle (spec G-083): the oracle is written from the
//! contracts alone, so a disagreement means the contract or the code is wrong.
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

mod support;

use boxscape_core::geom::resolve;
use boxscape_core::limits::Limits;
use boxscape_core::load;
use boxscape_core::resolver::InMemoryResolver;
use proptest::prelude::*;
use support::geom_oracle::{even_fractions, frac};

/// A tall box `t` with `n` connectors leaving its right side towards boxes far to the right. Ends are
/// unpositioned, so A4 spaces them in ascending order of the other end's centre (ties by connector id).
fn spaced_right_side(height: i64, ys: &[i64], reversed: bool) -> Vec<(i64, i64)> {
    let mut doc = format!(
        "boxscape: \"0.1\"\ntitle: T\nelements:\n  t:\n    type: box\n    at: [0, 0]\n    size: [100, {height}]\n"
    );
    let mut idx: Vec<usize> = (0..ys.len()).collect();
    if reversed {
        idx.reverse();
    }
    for &i in &idx {
        let y = ys[i];
        doc.push_str(&format!(
            "  x{i}:\n    type: box\n    at: [3000, {y}]\n    size: [20, 20]\n"
        ));
    }
    doc.push_str("connectors:\n");
    for &i in &idx {
        doc.push_str(&format!("  c{i:02}:\n    from: t\n    to: x{i}\n"));
    }
    let loaded = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(loaded.is_valid(), "{:#?}\n{doc}", loaded.diagnostics);
    let g = resolve(&loaded, &Limits::default()).geometry.unwrap();
    (0..ys.len())
        .map(|i| {
            let c = &g.connectors[&format!("c{i:02}")];
            (
                c.start.point.y.thousandths(),
                c.start.fraction.thousandths(),
            )
        })
        .collect()
}

proptest! {
    #[test]
    fn spaced_ends_match_the_oracle(
        height in 20_i64..400,
        ys in prop::collection::vec(0_i64..400, 1..9),
    ) {
        let got = spaced_right_side(height, &ys, false);
        // Rank connectors by the other end's centre (then id): the oracle's order.
        let mut order: Vec<usize> = (0..ys.len()).collect();
        order.sort_by_key(|&i| (ys[i], i));
        let fractions = even_fractions(ys.len() as i128);
        for (rank, &i) in order.iter().enumerate() {
            let f = fractions[rank];
            let y = frac(i128::from(height) * 1000, f);
            prop_assert_eq!(got[i], (y as i64, f as i64), "connector c{:02} rank {}", i, rank);
        }
    }
}

#[test]
fn the_oracle_rounds_half_away_from_zero() {
    use support::geom_oracle::{isqrt, round_div};
    assert_eq!(round_div(5, 2), 3);
    assert_eq!(round_div(-5, 2), -3);
    assert_eq!(round_div(4, 3), 1);
    assert_eq!(isqrt(1_000_000), 1000);
    assert_eq!(isqrt(999_999), 999);
}

proptest! {
    /// SC-007: declaration order changes no resolved coordinate.
    #[test]
    fn declaration_order_changes_nothing(
        height in 20_i64..400,
        ys in prop::collection::vec(0_i64..400, 1..9),
    ) {
        prop_assert_eq!(
            spaced_right_side(height, &ys, false),
            spaced_right_side(height, &ys, true)
        );
    }
}
