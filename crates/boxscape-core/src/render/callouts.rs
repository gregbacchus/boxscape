//! Callout drawing. Lead-lines go under the connectors; end markers and boxes go over them.

use tiny_skia::PathBuilder;

use super::{Canvas, px};
use crate::diag::Diagnostic;
use crate::geom::result::CalloutGeometry;
use crate::model::element::Shape;
use crate::model::theme::{Scalar, Style};

/// The lead-line's style: the callout's, stroked in `leader.color`, else the bar's color.
fn ink(s: &Style) -> Style {
    let mut ink = s.clone();
    if let Some(color) =
        s.0.get("leader.color")
            .or_else(|| s.0.get("callout.bar.color"))
    {
        ink.0.insert("stroke".to_string(), color.clone());
    }
    match s.0.get("leader.style") {
        Some(style) => ink.0.insert("stroke.style".to_string(), style.clone()),
        None => ink.0.remove("stroke.style"),
    };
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
        if let Some(bar) = c.bar {
            let mut paint = Style(std::collections::BTreeMap::new());
            if let Some(color) = s.0.get("callout.bar.color") {
                paint.0.insert("fill".to_string(), color.clone());
            }
            if let Some(opacity) = s.0.get("opacity") {
                paint.0.insert("opacity".to_string(), opacity.clone());
            }
            self.shape(bar, Shape::Rectangle, &paint)?;
        }
        self.text(&c.text, s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn style(pairs: &[(&str, &str)]) -> Style {
        Style(
            pairs
                .iter()
                .map(|(k, v)| ((*k).to_string(), Scalar::Text((*v).to_string())))
                .collect(),
        )
    }

    #[test]
    fn the_lead_line_follows_the_bar_color_unless_leader_color_is_set() {
        let stroke = |s: &Style| ink(s).0.get("stroke").cloned();
        assert_eq!(
            stroke(&style(&[
                ("callout.bar.color", "#111111"),
                ("stroke", "#999999")
            ])),
            Some(Scalar::Text("#111111".into()))
        );
        assert_eq!(
            stroke(&style(&[
                ("callout.bar.color", "#111111"),
                ("leader.color", "#222222")
            ])),
            Some(Scalar::Text("#222222".into()))
        );
    }
}
