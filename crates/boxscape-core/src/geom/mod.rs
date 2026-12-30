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

use crate::diag::{Diagnostic, Severity, code};
use crate::limits::{Budget, Limits};
use layout::Engine;
use result::{Rect, Resolution, ResolvedGeometry};

/// Resolves a loaded diagram to exact geometry (contracts/resolved-geometry.md).
///
/// Pure and deterministic. A document that did not validate returns its errors and no geometry;
/// any resolution error yields every error found and no geometry (all or nothing).
#[must_use]
pub fn resolve(loaded: &crate::Loaded, limits: &Limits) -> Resolution {
    resolve_with_styles(
        loaded,
        limits,
        None,
        crate::theme::cascade::Cascade::default(),
    )
}

pub(crate) fn resolve_with_styles(
    loaded: &crate::Loaded,
    limits: &Limits,
    styles: Option<&mut layout::PaintStyles>,
    cascade: crate::theme::cascade::Cascade,
) -> Resolution {
    let errors: Vec<Diagnostic> = loaded
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .cloned()
        .collect();
    if loaded.diagram.is_none() || !errors.is_empty() {
        return Resolution::failed(errors);
    }
    let Some(mut engine) = Engine::with_cascade(loaded, Budget::new(limits.work), cascade) else {
        return Resolution::failed(errors);
    };
    let elements = if engine.aborted() {
        std::collections::BTreeMap::new()
    } else {
        engine.finish_with_anchors(styles.is_none())
    };
    let connectors = if engine.aborted() {
        std::collections::BTreeMap::new()
    } else {
        engine.connectors()
    };
    let notes = if engine.aborted() {
        layout::Annotations::default()
    } else {
        engine.annotations(&elements, &connectors)
    };
    let mut diags = std::mem::take(&mut engine.diags);
    if diags.iter().any(|d| d.severity == Severity::Error) {
        return Resolution::failed(diags);
    }
    let Ok(canvas) = canvas(&engine, &elements, &notes) else {
        diags.push(
            Diagnostic::error(
                code::RESOLVE_OVERFLOW,
                "The canvas bounds or dimensions are outside the range of +/-1000000 diagram units.",
            )
            .with_hint("Reduce the canvas size or margin, or move diagram content closer together.")
            .at(loaded.spans.location("canvas", true)),
        );
        return Resolution::failed(diags);
    };
    let mut geometry = ResolvedGeometry::empty(canvas);
    geometry.elements = elements;
    geometry.connectors = connectors;
    geometry.callouts = notes.callouts;
    geometry.markers = notes.markers;
    geometry.legend = notes.legend;
    if let Some(out) = styles {
        *out = engine.into_styles();
    }
    Resolution::succeeded(geometry, diags)
}

/// The canvas rectangle (contracts/layout.md L9).
#[allow(clippy::many_single_char_names)]
fn canvas(
    engine: &Engine<'_>,
    elements: &std::collections::BTreeMap<String, result::ElementGeometry>,
    notes: &layout::Annotations,
) -> Result<Rect, num::Overflow> {
    if let Some((w, h)) = engine.canvas_fixed() {
        return checked_canvas(0, 0, i128::from(w), i128::from(h));
    }
    let m = i128::from(engine.canvas_margin());
    let mut bounds: Option<(i128, i128, i128, i128)> = None;
    let units = |n: crate::value::Num| i128::from(n.thousandths());
    for e in elements.values() {
        let (x, y) = (units(e.abs.x), units(e.abs.y));
        let (r, b) = (x + units(e.abs.w), y + units(e.abs.h));
        bounds = Some(bounds.map_or((x, y, r, b), |(l, t, rr, bb)| {
            (l.min(x), t.min(y), rr.max(r), bb.max(b))
        }));
        for badge in e.badges.values() {
            let (x, y) = (units(badge.r#box.x), units(badge.r#box.y));
            let (r, b) = (x + units(badge.r#box.w), y + units(badge.r#box.h));
            bounds = bounds.map(|(l, t, rr, bb)| (l.min(x), t.min(y), rr.max(r), bb.max(b)));
        }
    }
    for rect in notes.boxes() {
        let (x, y) = (units(rect.x), units(rect.y));
        let (r, b) = (x + units(rect.w), y + units(rect.h));
        bounds = Some(bounds.map_or((x, y, r, b), |(l, t, rr, bb)| {
            (l.min(x), t.min(y), rr.max(r), bb.max(b))
        }));
    }
    if let Some([l, t, r, b]) = engine
        .connector_bounds()
        .map(|bounds| bounds.map(i128::from))
    {
        bounds = Some(bounds.map_or((l, t, r, b), |(bl, bt, br, bb)| {
            (bl.min(l), bt.min(t), br.max(r), bb.max(b))
        }));
    }
    match bounds {
        Some((l, t, r, b)) => checked_canvas(l - m, t - m, r - l + 2 * m, b - t + 2 * m),
        None => checked_canvas(0, 0, 2 * m, 2 * m),
    }
}

fn checked_canvas(x: i128, y: i128, w: i128, h: i128) -> Result<Rect, num::Overflow> {
    num::check(x + w)?;
    num::check(y + h)?;
    Ok(Rect {
        x: num::check(x)?,
        y: num::check(y)?,
        w: num::check(w)?,
        h: num::check(h)?,
    })
}
