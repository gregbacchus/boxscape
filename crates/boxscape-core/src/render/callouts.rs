//! Callout drawing. Lead-lines go under the connectors; end markers and boxes go over them.

use tiny_skia::PathBuilder;

use super::{Canvas, px};
use crate::diag::Diagnostic;
use crate::geom::result::CalloutGeometry;
use crate::model::element::Shape;
use crate::model::theme::{Scalar, Style};

/// The lead-line's style: the callout's, stroked in `leader.color`.
fn ink(s: &Style) -> Style {
    let mut ink = s.clone();
    if let Some(color) = s.0.get("leader.color") {
        ink.0.insert("stroke".to_string(), color.clone());
    }
    ink.0
        .entry("stroke".to_string())
        .or_insert_with(|| Scalar::Text("#a8b4c6".to_string()));
    ink
}

impl Canvas {
    pub(super) fn lead_line(&mut self, c: &CalloutGeometry, s: &Style) -> Result<(), Diagnostic> {
        let Some(leader) = &c.leader else {
            return Ok(());
        };
        let mut path = PathBuilder::new();
        path.move_to(px(leader.from.x), px(leader.from.y));
        path.line_to(px(leader.to.x), px(leader.to.y));
        match path.finish() {
            Some(path) => self.stroke(&path, &ink(s), false),
            None => Ok(()),
        }
    }

    pub(super) fn callout(&mut self, c: &CalloutGeometry, s: &Style) -> Result<(), Diagnostic> {
        if let Some(m) = c.leader.as_ref().and_then(|l| l.marker.as_ref()) {
            self.marker(m, &ink(s))?;
        }
        self.shape(c.r#box, Shape::Rounded, s)?;
        self.text(&c.text, s)
    }
}
