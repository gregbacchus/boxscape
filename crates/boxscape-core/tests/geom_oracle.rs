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
/// unpositioned, so A4 spaces them in ascending order of the other end's center (ties by connector id).
fn spaced_right_side(height: i64, ys: &[i64], reversed: bool) -> Vec<(i64, i64)> {
    let mut doc = format!(
        "boxscape: \"0.1\"\ntitle: T\nelements:\n  t:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n    size: [100, {height}]\n"
    );
    let mut idx: Vec<usize> = (0..ys.len()).collect();
    if reversed {
        idx.reverse();
    }
    for &i in &idx {
        let y = ys[i];
        doc.push_str(&format!(
            "  x{i}:\n    type: box\n    at: [3000, {y}]\n    anchor: [start, start]\n    size: [20, 20]\n"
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
        // Rank connectors by the other end's center (then id): the oracle's order.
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

use serde_json::Value;
use support::geom_oracle::{Prim, curve_controls, curve_point, marker_outline};

fn resolved(doc: &str) -> Value {
    let loaded = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(loaded.is_valid(), "{:#?}\n{doc}", loaded.diagnostics);
    serde_json::to_value(resolve(&loaded, &Limits::default())).unwrap()
}

fn th(v: &Value) -> i128 {
    (v.as_f64().unwrap() * 1000.0).round() as i128
}

fn pt(v: &Value) -> [i128; 2] {
    [th(&v["x"]), th(&v["y"])]
}

proptest! {
    /// R5: curve control points and the label point at parameter t = f match the oracle.
    #[test]
    fn curves_and_their_labels_match_the_oracle(
        bx in 100_i64..600,
        by in -300_i64..300,
        f in prop::sample::select(vec![250_i128, 500, 750]),
    ) {
        let doc = format!(
            "elements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n    size: [40, 40]\n  b:\n    type: box\n    at: [{bx}, {by}]\n    anchor: [start, start]\n    size: [40, 40]\nconnectors:\n  c:\n    from: a.right\n    to: b.left\n    route:\n      style: curve\n    style:\n      font.family: mono\n      font.size: 10\n    labels:\n      - text: Hi\n        at: \"0.{f}\"\n"
        );
        let doc = format!("boxscape: \"0.1\"\ntitle: T\n{doc}");
        let v = resolved(&doc);
        let c = &v["geometry"]["connectors"]["c"];
        let (s, e) = ([40_000_i128, 20_000], [i128::from(bx) * 1000, i128::from(by) * 1000 + 20_000]);
        let (p1, p2) = curve_controls(s, e, [1, 0], [-1, 0]);
        prop_assert_eq!(pt(&c["curve"]["p0"]), s);
        prop_assert_eq!(pt(&c["curve"]["p1"]), p1);
        prop_assert_eq!(pt(&c["curve"]["p2"]), p2);
        prop_assert_eq!(pt(&c["curve"]["p3"]), e);
        let mid = curve_point([s, p1, p2, e], f);
        let b = &c["labels"][0]["box"];
        // The 2-glyph mono label is 12 x 12.5: its center is the curve point.
        prop_assert_eq!([th(&b["x"]) + 6000, th(&b["y"]) + 6250], mid);
    }

    /// M1, M2, M5: every marker, direction and size matches the oracle's outline.
    #[test]
    fn markers_match_the_oracle(
        m in prop::sample::select(vec!["arrow", "arrow-open", "vee", "stealth", "soft", "chevron", "double-chevron", "dot", "circle", "square", "bar", "diamond", "diamond-open"]),
        d in prop::sample::select(vec!["right", "down", "left", "up"]),
        size in 1_i64..40,
    ) {
        let (bx, by, fs, ts, tip) = match d {
            "right" => (500, 0, "right", "left", [500_000, 20_000]),
            "down" => (0, 500, "bottom", "top", [20_000, 500_000]),
            "left" => (-500, 0, "left", "right", [-460_000, 20_000]),
            _ => (0, -500, "top", "bottom", [20_000, -460_000]),
        };
        let doc = format!(
            "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n    size: [40, 40]\n  b:\n    type: box\n    at: [{bx}, {by}]\n    anchor: [start, start]\n    size: [40, 40]\nconnectors:\n  c:\n    from: a.{fs}\n    to: b.{ts}\n    style:\n      marker.size: {size}\n    ends:\n      to: {m}\n"
        );
        let v = resolved(&doc);
        let out = &v["geometry"]["connectors"]["c"]["markers"]["end"];
        let (want, base) = marker_outline(m, tip, d, i128::from(size) * 1000).unwrap();
        prop_assert_eq!(out["parts"].as_array().unwrap().len(), want.len());
        for (got, w) in out["parts"].as_array().unwrap().iter().zip(&want) {
            match w {
                Prim::Circle(c, r, _) => {
                    prop_assert_eq!(pt(&got["center"]), *c);
                    prop_assert_eq!(th(&got["radius"]), *r);
                }
                Prim::Polygon(p, _) | Prim::Polyline(p) => {
                    let pts: Vec<[i128; 2]> = got["points"].as_array().unwrap().iter().map(pt).collect();
                    prop_assert_eq!(&pts, p);
                }
            }
        }
        prop_assert_eq!(pt(&out["base"]), base);
    }
}
