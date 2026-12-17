//! End marker outlines (specs/002-geometry-resolution/contracts/markers.md).
//!
//! The catalogue is data in marker space (tip at the origin, travelling toward +x, thousandths
//! of the marker size `s`). [`outline`] scales it (P-scale), rotates it exactly into one of the
//! four axis directions and translates it to the tip.

use crate::model::connector::{Marker, Side};

/// Whether a closed primitive is filled with the stroke colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fill {
    /// Filled with the stroke colour.
    Line,
    /// Outline only.
    None,
}

/// One primitive of an outline, in whichever space the caller is working in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// A closed polygon.
    Polygon {
        /// Vertices.
        points: Vec<[i64; 2]>,
        /// Fill.
        fill: Fill,
        /// True when the joins are round (`soft`).
        join: bool,
    },
    /// An open polyline.
    Polyline {
        /// Vertices.
        points: Vec<[i64; 2]>,
    },
    /// A circle.
    Circle {
        /// Centre.
        centre: [i64; 2],
        /// Radius.
        radius: i64,
        /// Fill.
        fill: Fill,
    },
}

/// A marker outline and the point where a renderer ends the visible line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outline {
    /// Primitives, in catalogue order.
    pub parts: Vec<Part>,
    /// The base point.
    pub base: [i64; 2],
}

fn polygon(points: &[[i64; 2]], fill: Fill) -> Part {
    Part::Polygon {
        points: points.to_vec(),
        fill,
        join: false,
    }
}

fn polyline(points: &[[i64; 2]]) -> Part {
    Part::Polyline {
        points: points.to_vec(),
    }
}

const ARROW: [[i64; 2]; 3] = [[0, 0], [-1000, -500], [-1000, 500]];
const DIAMOND: [[i64; 2]; 4] = [[0, 0], [-500, -500], [-1000, 0], [-500, 500]];

/// The catalogue entry in marker space: parts and base. `None` for `none`.
fn spec(marker: Marker) -> Option<(Vec<Part>, [i64; 2])> {
    let circle = |fill| Part::Circle {
        centre: [-500, 0],
        radius: 500,
        fill,
    };
    Some(match marker {
        Marker::None => return None,
        Marker::Arrow => (vec![polygon(&ARROW, Fill::Line)], [-1000, 0]),
        Marker::ArrowOpen => (vec![polygon(&ARROW, Fill::None)], [-1000, 0]),
        Marker::Vee => (
            vec![polyline(&[[-1000, -500], [0, 0], [-1000, 500]])],
            [0, 0],
        ),
        Marker::Stealth => (
            vec![polygon(
                &[[0, 0], [-1000, -500], [-700, 0], [-1000, 500]],
                Fill::Line,
            )],
            [-700, 0],
        ),
        Marker::Soft => (
            vec![Part::Polygon {
                points: ARROW.to_vec(),
                fill: Fill::Line,
                join: true,
            }],
            [-1000, 0],
        ),
        Marker::Chevron => (vec![polyline(&[[-600, -500], [0, 0], [-600, 500]])], [0, 0]),
        Marker::DoubleChevron => (
            vec![
                polyline(&[[-1100, -500], [-500, 0], [-1100, 500]]),
                polyline(&[[-600, -500], [0, 0], [-600, 500]]),
            ],
            [0, 0],
        ),
        Marker::Dot => (vec![circle(Fill::Line)], [-1000, 0]),
        Marker::Circle => (vec![circle(Fill::None)], [-1000, 0]),
        Marker::Square => (
            vec![polygon(
                &[[-1000, -500], [0, -500], [0, 500], [-1000, 500]],
                Fill::Line,
            )],
            [-1000, 0],
        ),
        Marker::Bar => (vec![polyline(&[[-250, -500], [-250, 500]])], [-250, 0]),
        Marker::Diamond => (vec![polygon(&DIAMOND, Fill::Line)], [-1000, 0]),
        Marker::DiamondOpen => (vec![polygon(&DIAMOND, Fill::None)], [-1000, 0]),
    })
}

/// `round(v × s / 1000)`, halves away from zero (P-scale).
fn scale(v: i64, s: i64) -> i64 {
    let n = i128::from(v) * i128::from(s);
    let q = (2 * n.abs() + 1000) / 2000;
    i64::try_from(if n < 0 { -q } else { q }).unwrap_or(0)
}

/// Rotates a marker-space point so that +x points along `dir`.
const fn rotate(p: [i64; 2], dir: Side) -> [i64; 2] {
    match dir {
        Side::Right => p,
        Side::Bottom => [-p[1], p[0]],
        Side::Left => [-p[0], -p[1]],
        Side::Top => [p[1], -p[0]],
    }
}

/// The marker's outline at `tip`, travelling toward `dir`, at size `s` (thousandths). `None`
/// for the `none` marker.
#[must_use]
pub fn outline(marker: Marker, tip: [i64; 2], dir: Side, s: i64) -> Option<Outline> {
    let (parts, base) = spec(marker)?;
    let map = |p: [i64; 2]| {
        let r = rotate([scale(p[0], s), scale(p[1], s)], dir);
        [tip[0] + r[0], tip[1] + r[1]]
    };
    let parts = parts
        .into_iter()
        .map(|part| match part {
            Part::Polygon { points, fill, join } => Part::Polygon {
                points: points.into_iter().map(map).collect(),
                fill,
                join,
            },
            Part::Polyline { points } => Part::Polyline {
                points: points.into_iter().map(map).collect(),
            },
            Part::Circle {
                centre,
                radius,
                fill,
            } => Part::Circle {
                centre: map(centre),
                radius: scale(radius, s),
                fill,
            },
        })
        .collect();
    Some(Outline {
        parts,
        base: map(base),
    })
}

/// How far the outline reaches back along the line from the tip, at size `s`.
#[must_use]
pub fn extent(marker: Marker, s: i64) -> i64 {
    let Some((parts, _)) = spec(marker) else {
        return 0;
    };
    let deepest = parts
        .iter()
        .flat_map(|p| match p {
            Part::Polygon { points, .. } | Part::Polyline { points } => {
                points.iter().map(|q| -q[0]).collect::<Vec<_>>()
            }
            Part::Circle { centre, radius, .. } => vec![-(centre[0] - radius)],
        })
        .max()
        .unwrap_or(0);
    scale(deepest, s)
}
