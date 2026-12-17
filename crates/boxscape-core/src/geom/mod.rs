//! Geometry resolution: exact, integer-only layout of a validated diagram.
//!
//! See `specs/002-geometry-resolution/contracts` for the normative rules.

pub mod anchors;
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
use crate::model::diagram::Diagram;
use crate::value::Num;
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
    let Some(diagram) = loaded.diagram.as_ref().filter(|_| errors.is_empty()) else {
        return Resolution::failed(errors);
    };
    let mut budget = Budget::new(limits.work);
    let mut diags = Vec::new();
    let mut geometry = None;
    stage_all(diagram, loaded, &mut budget, &mut diags, &mut geometry);
    match geometry {
        Some(g) if !diags.iter().any(|d| d.severity == Severity::Error) => {
            Resolution::succeeded(g, diags)
        }
        _ => Resolution::failed(diags),
    }
}

/// Runs the resolution stages in order. Later stages are added by their tasks.
fn stage_all(
    diagram: &Diagram,
    _loaded: &crate::Loaded,
    budget: &mut Budget,
    diags: &mut Vec<Diagnostic>,
    geometry: &mut Option<ResolvedGeometry>,
) {
    if let Some(d) = budget.spend(diagram.elements.len() as u64) {
        diags.push(d);
        return;
    }
    let m = num::CANVAS_MARGIN_DEFAULT;
    let side = Num::from_thousandths(2 * m);
    let canvas = Rect {
        x: Num::from_thousandths(0),
        y: Num::from_thousandths(0),
        w: side,
        h: side,
    };
    *geometry = Some(ResolvedGeometry::empty(canvas));
}
