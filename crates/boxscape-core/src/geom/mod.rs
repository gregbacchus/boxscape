//! Geometry resolution: exact, integer-only layout of a validated diagram.
//!
//! See `specs/002-geometry-resolution/contracts` for the normative rules.

pub mod anchors;
pub mod corners;
pub mod jumps;
pub mod labels;
pub mod layout;
pub mod markers;
pub mod metrics;
pub mod num;
pub mod result;
pub mod route;
pub mod spacing;
pub mod text;

use crate::diag::{Diagnostic, Severity};
use crate::limits::{Budget, Limits};
use crate::value::Num;
use layout::Engine;
use result::{Rect, Resolution, ResolvedGeometry};

/// Resolves a loaded diagram to exact geometry (contracts/resolved-geometry.md).
///
/// Pure and deterministic. A document that did not validate returns its errors and no geometry;
/// any resolution error yields every error found and no geometry (all or nothing).
#[must_use]
pub fn resolve(loaded: &crate::Loaded, limits: &Limits) -> Resolution {
    let errors: Vec<Diagnostic> = loaded
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .cloned()
        .collect();
    if loaded.diagram.is_none() || !errors.is_empty() {
        return Resolution::failed(errors);
    }
    let Some(mut engine) = Engine::new(loaded, Budget::new(limits.work)) else {
        return Resolution::failed(errors);
    };
    let elements = if engine.aborted() {
        std::collections::BTreeMap::new()
    } else {
        engine.finish()
    };
    let connectors = if engine.aborted() {
        std::collections::BTreeMap::new()
    } else {
        engine.connectors()
    };
    let diags = std::mem::take(&mut engine.diags);
    if diags.iter().any(|d| d.severity == Severity::Error) {
        return Resolution::failed(diags);
    }
    let canvas = canvas(&engine, &elements);
    let mut geometry = ResolvedGeometry::empty(canvas);
    geometry.elements = elements;
    geometry.connectors = connectors;
    Resolution::succeeded(geometry, diags)
}

/// The canvas rectangle (contracts/layout.md L9).
#[allow(clippy::many_single_char_names)]
fn canvas(
    engine: &Engine<'_>,
    elements: &std::collections::BTreeMap<String, result::ElementGeometry>,
) -> Rect {
    let n = Num::from_thousandths;
    if let Some((w, h)) = engine.canvas_fixed() {
        return Rect {
            x: n(0),
            y: n(0),
            w: n(w),
            h: n(h),
        };
    }
    let m = engine.canvas_margin();
    let mut bounds: Option<(i64, i64, i64, i64)> = None;
    for e in elements.values() {
        let (x, y) = (e.abs.x.thousandths(), e.abs.y.thousandths());
        let (r, b) = (x + e.abs.w.thousandths(), y + e.abs.h.thousandths());
        bounds = Some(bounds.map_or((x, y, r, b), |(l, t, rr, bb)| {
            (l.min(x), t.min(y), rr.max(r), bb.max(b))
        }));
        for badge in e.badges.values() {
            let (x, y) = (badge.r#box.x.thousandths(), badge.r#box.y.thousandths());
            let (r, b) = (
                x + badge.r#box.w.thousandths(),
                y + badge.r#box.h.thousandths(),
            );
            bounds = bounds.map(|(l, t, rr, bb)| (l.min(x), t.min(y), rr.max(r), bb.max(b)));
        }
    }
    if let Some([l, t, r, b]) = engine.connector_bounds() {
        bounds = Some(bounds.map_or((l, t, r, b), |(bl, bt, br, bb)| {
            (bl.min(l), bt.min(t), br.max(r), bb.max(b))
        }));
    }
    match bounds {
        Some((l, t, r, b)) => Rect {
            x: n(l - m),
            y: n(t - m),
            w: n(r - l + 2 * m),
            h: n(b - t + 2 * m),
        },
        None => Rect {
            x: n(0),
            y: n(0),
            w: n(2 * m),
            h: n(2 * m),
        },
    }
}
