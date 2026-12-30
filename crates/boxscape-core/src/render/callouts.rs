//! Callout drawing. Lead-lines go under the connectors; end markers and boxes go over them.

use tiny_skia::PathBuilder;

use super::{Canvas, color, number, px, rect, rounded, word};
use crate::diag::Diagnostic;
use crate::geom::layout::NoteStyles;
use crate::geom::result::{CalloutGeometry, LegendGeometry, MarkerBadge, Rect, ResolvedGeometry};
use crate::model::diagram::Diagram;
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

/// Corner radii (top left, top right, bottom right, bottom left): square where the bar is, so it
/// sits flush, and `radius` elsewhere.
fn corners(b: Rect, bar: Option<Rect>, radius: f32) -> [f32; 4] {
    let Some(bar) = bar else {
        return [radius; 4];
    };
    let (flat, wide) = (bar.h == b.h, bar.w == b.w);
    let left = flat && bar.x == b.x;
    let right = flat && !left;
    let top = wide && bar.y == b.y;
    let bottom = wide && !top;
    [left || top, right || top, right || bottom, left || bottom]
        .map(|touched| if touched { 0. } else { radius })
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

    /// Callouts, then badges, then the legend.
    pub(super) fn annotations(
        &mut self,
        doc: &Diagram,
        g: &ResolvedGeometry,
        styles: &NoteStyles,
    ) -> Result<(), Diagnostic> {
        for id in doc.callouts.keys() {
            if let (Some(c), Some(s)) = (g.callouts.get(id.as_str()), styles.callouts.get(id)) {
                self.callout(c, s)?;
            }
        }
        for (id, m) in &g.markers {
            if let Some(s) = styles.markers.get(id) {
                self.marker_badge(m, s)?;
            }
        }
        if let (Some(l), Some(s)) = (&g.legend, &styles.legend) {
            self.legend(l, s, &styles.rows)?;
        }
        Ok(())
    }

    fn callout(&mut self, c: &CalloutGeometry, s: &Style) -> Result<(), Diagnostic> {
        if let Some(m) = c.leader.as_ref().and_then(|l| l.marker.as_ref()) {
            self.marker(m, &ink(s))?;
        }
        let radii = corners(c.r#box, c.bar, number(s, "radius", 0.));
        if let Some(path) = rect(c.r#box).and_then(|b| rounded(b, radii)) {
            if let Some(c) = color(word(s, "fill", "none"), number(s, "opacity", 1.)) {
                self.fill(&path, c);
            }
            self.stroke(&path, s, false)?;
        }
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

    fn marker_badge(&mut self, m: &MarkerBadge, s: &Style) -> Result<(), Diagnostic> {
        self.shape(m.r#box, Shape::Rounded, s)?;
        self.text(&m.label, s)
    }

    fn legend(&mut self, l: &LegendGeometry, s: &Style, rows: &[Style]) -> Result<(), Diagnostic> {
        self.shape(l.r#box, Shape::Rounded, s)?;
        self.text(&l.title, s)?;
        for (entry, badge) in l.entries.iter().zip(rows) {
            self.marker_badge(&entry.marker, badge)?;
            self.text(&entry.text, s)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::Num;

    fn style(pairs: &[(&str, &str)]) -> Style {
        Style(
            pairs
                .iter()
                .map(|(k, v)| ((*k).to_string(), Scalar::Text((*v).to_string())))
                .collect(),
        )
    }

    #[test]
    fn only_the_corners_away_from_the_bar_are_rounded() {
        let at = |x: i64, y: i64, w: i64, h: i64| Rect {
            x: Num::from_thousandths(x * 1000),
            y: Num::from_thousandths(y * 1000),
            w: Num::from_thousandths(w * 1000),
            h: Num::from_thousandths(h * 1000),
        };
        let b = at(10, 10, 100, 40);
        let radii = |bar| corners(b, bar, 4.);
        // Order: top left, top right, bottom right, bottom left.
        assert_eq!(radii(Some(at(10, 10, 3, 40))), [0., 4., 4., 0.]);
        assert_eq!(radii(Some(at(107, 10, 3, 40))), [4., 0., 0., 4.]);
        assert_eq!(radii(Some(at(10, 10, 100, 3))), [0., 0., 4., 4.]);
        assert_eq!(radii(Some(at(10, 47, 100, 3))), [4., 4., 0., 0.]);
        assert_eq!(radii(None), [4.; 4]);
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
