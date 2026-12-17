//! Connector corner rounding against the independent oracle (feature 003, FR-009, FR-010):
//! the oracle is written from `specs/003-modern-themes/contracts/connector-rounding.md` alone.
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

mod support;

use boxscape_core::geom::corners::{HopSpan, corners_for};
use proptest::prelude::*;
use support::geom_oracle::oracle_corners;

/// An orthogonal polyline: alternating horizontal and vertical legs of the given signed lengths.
fn build(start: [i64; 2], legs: &[i64], horizontal_first: bool) -> Vec<[i64; 2]> {
    let mut pts = vec![start];
    let (mut x, mut y) = (start[0], start[1]);
    for (i, l) in legs.iter().enumerate() {
        if (i % 2 == 0) == horizontal_first {
            x += l;
        } else {
            y += l;
        }
        pts.push([x, y]);
    }
    pts
}

fn legs() -> impl Strategy<Value = Vec<i64>> {
    prop::collection::vec(prop_oneof![(1_i64..400_000), (-400_000_i64..-1)], 1..8)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn corners_equal_the_oracle(
        legs in legs(),
        horizontal_first in any::<bool>(),
        radius in 0_i64..300_000,
        hop_picks in prop::collection::vec((0_usize..8, 0_i64..1000, 0_i64..40_000), 0..4),
        start_clear in 0_i64..30_000,
        end_clear in 0_i64..30_000,
    ) {
        let poly = build([5_000, -7_000], &legs, horizontal_first);
        let nseg = poly.len() - 1;
        // Hop spans lie strictly inside their segment.
        let mut spans = Vec::new();
        for (s, frac, width) in hop_picks {
            let seg = s % nseg;
            let (a, b) = (poly[seg], poly[seg + 1]);
            let axis = usize::from(a[0] == b[0]);
            let (lo_end, hi_end) = (a[axis].min(b[axis]), a[axis].max(b[axis]));
            let len = hi_end - lo_end;
            let lo = lo_end + len * frac / 1000;
            let hi = (lo + width).min(hi_end);
            spans.push((seg, lo, hi));
        }
        let hops: Vec<HopSpan> = spans.iter().map(|&(segment, lo, hi)| HopSpan { segment, lo, hi }).collect();
        let got = corners_for(&poly, &hops, radius, start_clear, end_clear);
        let want = oracle_corners(
            &poly.iter().map(|p| [i128::from(p[0]), i128::from(p[1])]).collect::<Vec<_>>(),
            &spans.iter().map(|&(s, lo, hi)| (s, i128::from(lo), i128::from(hi))).collect::<Vec<_>>(),
            i128::from(radius),
            i128::from(start_clear),
            i128::from(end_clear),
        );
        prop_assert_eq!(got.len(), want.len());
        for (g, w) in got.iter().zip(&want) {
            prop_assert_eq!(g.bend, w.bend);
            prop_assert_eq!(g.from.map(i128::from), w.from);
            prop_assert_eq!(g.control.map(i128::from), w.control);
            prop_assert_eq!(g.to.map(i128::from), w.to);
        }
    }

    #[test]
    fn corners_never_overlap_or_leave_their_segments(
        legs in legs(),
        horizontal_first in any::<bool>(),
        radius in 1_i64..300_000,
    ) {
        let poly = build([0, 0], &legs, horizontal_first);
        let got = corners_for(&poly, &[], radius, 0, 0);
        for c in &got {
            let (p, q, r) = (poly[c.bend - 1], poly[c.bend], poly[c.bend + 1]);
            let d_in = (q[0] - c.from[0]).abs() + (q[1] - c.from[1]).abs();
            let d_out = (c.to[0] - q[0]).abs() + (c.to[1] - q[1]).abs();
            prop_assert_eq!(d_in, d_out);
            prop_assert!(d_in <= radius);
            prop_assert!(2 * d_in <= (q[0] - p[0]).abs() + (q[1] - p[1]).abs());
            prop_assert!(2 * d_in <= (r[0] - q[0]).abs() + (r[1] - q[1]).abs());
        }
    }
}

#[test]
fn radius_zero_gives_no_corners() {
    let poly = build([0, 0], &[100_000, 50_000, 100_000], true);
    assert!(corners_for(&poly, &[], 0, 0, 0).is_empty());
}

/// SC-004: independently derived radii and end clearances from the seven hand-worked diagrams.
#[test]
fn resolved_fixtures_match_oracle() {
    use boxscape_core::{
        geom::{resolve, result::Point},
        limits::Limits,
        resolver::InMemoryResolver,
    };
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/geometry");
    let resolver = InMemoryResolver::new().with_theme(
        "./plain.theme.yaml",
        include_str!("../../../examples/geometry/plain.theme.yaml"),
    );
    let point = |p: Point| [p.x, p.y].map(|x| i128::from(x.thousandths()));
    for (name, radius, end) in [
        ("adjacent", 40, 0),
        ("beside-hop", 16, 0),
        ("clamped", 100, 0),
        ("curve", 16, 0),
        ("elbow", 16, 0),
        ("marker", 30, 30),
        ("zero", 0, 0),
    ] {
        let input = std::fs::read(dir.join(format!("round-{name}.boxscape.yaml"))).unwrap();
        let limits = Limits::default();
        let loaded = boxscape_core::load(&input, &limits, &resolver);
        let geometry = resolve(&loaded, &limits).geometry.unwrap();
        let c = &geometry.connectors["c"];
        let poly = c
            .path
            .first()
            .map(|s| point(s.from))
            .into_iter()
            .chain(c.path.iter().map(|s| point(s.to)))
            .collect::<Vec<_>>();
        let hops = c
            .hops
            .iter()
            .map(|h| {
                let a = i128::from(h.from.thousandths());
                let b = i128::from(h.to.thousandths());
                (h.segment, a.min(b), a.max(b))
            })
            .collect::<Vec<_>>();
        let expected = oracle_corners(&poly, &hops, radius * 1000, 0, end * 1000);
        assert_eq!(c.corners.len(), expected.len(), "{name}");
        for (actual, want) in c.corners.iter().zip(expected) {
            let (a, b, d) = (point(actual.from), point(actual.control), point(actual.to));
            assert_eq!(
                (actual.bend, a, b, d),
                (want.bend, want.from, want.control, want.to),
                "{name}"
            );
            // Twice the sum of the two edge midpoints = four times B(1/2).
            for axis in 0..2 {
                assert_eq!(
                    (a[axis] + b[axis]) + (b[axis] + d[axis]),
                    want.midpoint_times_four(axis)
                );
            }
        }
    }
}
