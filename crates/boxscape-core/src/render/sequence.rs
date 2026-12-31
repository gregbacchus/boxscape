//! Drawing of sequence diagrams (feature 011).

use tiny_skia::{Path, PathBuilder};

use super::{Canvas, color, number, px, rect, rounded, word};
use crate::diag::Diagnostic;
use crate::geom::layout::{PaintStyles, SequencePaint};
use crate::geom::result::ElementGeometry;
use crate::geom::result::{
    Point, Rect, SequenceBox, SequenceGeometry, SequenceMessage, SequenceParticipant, SequenceTab,
};
use crate::model::id::Id;
use crate::model::theme::{Scalar, Style};

fn at(p: Point) -> (f32, f32) {
    (px(p.x), px(p.y))
}

fn polyline(points: &[(f32, f32)], close: bool) -> Option<Path> {
    let mut b = PathBuilder::new();
    let (first, rest) = points.split_first()?;
    b.move_to(first.0, first.1);
    for p in rest {
        b.line_to(p.0, p.1);
    }
    if close {
        b.close();
    }
    b.finish()
}

fn circle(x: f32, y: f32, r: f32) -> Option<Path> {
    PathBuilder::from_circle(x, y, r)
}

/// `style` with one property replaced.
fn with(style: &Style, key: &str, value: &str) -> Style {
    let mut out = style.clone();
    out.0
        .insert(key.to_string(), Scalar::Text(value.to_string()));
    out
}

impl Canvas {
    /// The sequence diagram of an element; other elements have none.
    pub(super) fn element_sequence(
        &mut self,
        id: Option<&Id>,
        geo: &ElementGeometry,
        styles: &PaintStyles,
    ) -> Result<(), Diagnostic> {
        match (&geo.sequence, id.and_then(|i| styles.sequences.get(i))) {
            (Some(seq), Some(paint)) => self.sequence(seq, paint),
            _ => Ok(()),
        }
    }

    pub(super) fn sequence(
        &mut self,
        g: &SequenceGeometry,
        paint: &SequencePaint,
    ) -> Result<(), Diagnostic> {
        let empty = Style(std::collections::BTreeMap::new());
        let style = |i: usize| paint.styles.get(i).unwrap_or(&empty);
        for b in &g.groups {
            self.panel(b, style(b.paint))?;
        }
        for (p, line) in g.participants.iter().zip(&paint.lifelines) {
            if let Some(path) = polyline(&[at(p.lifeline[0]), at(p.lifeline[1])], false) {
                self.stroke(&path, style(*line), false)?;
            }
        }
        for f in &g.fragments {
            let s = style(f.paint);
            // Frames are outlines, so that nesting and the lifelines stay visible.
            if let Some(path) = rect(f.r#box).map(PathBuilder::from_rect) {
                self.stroke(&path, s, false)?;
            }
            for y in &f.separators {
                let y = px(*y);
                let (left, right) = (px(f.r#box.x), px(f.r#box.x) + px(f.r#box.w));
                if let Some(path) = polyline(&[(left, y), (right, y)], false) {
                    self.stroke(&path, &with(s, "stroke.style", "dashed"), false)?;
                }
            }
        }
        for a in &g.activations {
            self.panel(a, style(a.paint))?;
        }
        // Frame labels sit over the bars that pass through them.
        for f in &g.fragments {
            let s = style(f.paint);
            self.tab(&f.tab, s)?;
            for guard in &f.guards {
                let back = tiny_skia::Rect::from_xywh(
                    px(guard.at.x) - 2.,
                    px(guard.at.y),
                    px(guard.width) + 4.,
                    px(guard.height),
                );
                if let (Some(back), Some(c)) = (back, color(word(s, "fill", "none"), 1.)) {
                    self.fill(&PathBuilder::from_rect(back), c);
                }
                self.text(guard, s)?;
            }
        }
        for p in &g.participants {
            self.head(p, style(p.paint))?;
        }
        for m in &g.messages {
            self.message(m, style(m.paint))?;
        }
        for n in &g.notes {
            self.panel(n, style(n.paint))?;
        }
        for r in &g.rules {
            let s = style(r.paint);
            let (x, y, w, h) = (px(r.r#box.x), px(r.r#box.y), px(r.r#box.w), px(r.r#box.h));
            let middle = y + h / 2.;
            if r.delay {
                for i in 0..3_u8 {
                    let dot = circle(px(r.text.at.x) - 10. - 7. * f32::from(i), middle, 1.5);
                    let other = circle(
                        px(r.text.at.x) + px(r.text.width) + 10. + 7. * f32::from(i),
                        middle,
                        1.5,
                    );
                    for path in [dot, other].into_iter().flatten() {
                        if let Some(c) = color(word(s, "stroke", "#566681"), 1.) {
                            self.fill(&path, c);
                        }
                    }
                }
            } else {
                for line in [middle - 1.5, middle + 1.5] {
                    if let Some(path) = polyline(&[(x, line), (x + w, line)], false) {
                        self.stroke(&path, s, false)?;
                    }
                }
                let pad = 8.;
                let back = tiny_skia::Rect::from_xywh(
                    px(r.text.at.x) - pad,
                    y,
                    px(r.text.width) + 2. * pad,
                    h,
                );
                if let Some(back) = back {
                    let path = PathBuilder::from_rect(back);
                    if let Some(c) = color(word(s, "fill", "#ffffff"), 1.) {
                        self.fill(&path, c);
                    }
                    self.stroke(&path, s, false)?;
                }
            }
            self.text(&r.text, s)?;
        }
        Ok(())
    }

    /// A filled box with its words and corner label.
    fn panel(&mut self, b: &SequenceBox, s: &Style) -> Result<(), Diagnostic> {
        if let Some(path) = rect(b.r#box).and_then(|r| rounded(r, [number(s, "radius", 0.); 4])) {
            if let Some(c) = color(word(s, "fill", "none"), number(s, "opacity", 1.)) {
                self.fill(&path, c);
            }
            self.stroke(&path, s, false)?;
        }
        if let Some(tab) = &b.tab {
            self.tab(tab, s)?;
        }
        if let Some(t) = &b.text {
            self.text(t, s)?;
        }
        Ok(())
    }

    /// The corner label of a frame: a box with one corner cut off.
    fn tab(&mut self, tab: &SequenceTab, s: &Style) -> Result<(), Diagnostic> {
        let Rect { x, y, w, h } = tab.r#box;
        let (x, y, right, bottom) = (px(x), px(y), px(x) + px(w), px(y) + px(h));
        let cut = 7_f32.min(px(h) / 2.);
        let points = [
            (x, y),
            (right, y),
            (right, bottom - cut),
            (right - cut, bottom),
            (x, bottom),
        ];
        if let Some(path) = polyline(&points, true) {
            if let Some(c) = color(word(s, "fill", "none"), 1.) {
                self.fill(&path, c);
            }
            self.stroke(&path, s, false)?;
        }
        self.text(&tab.text, s)
    }

    fn head(&mut self, p: &SequenceParticipant, s: &Style) -> Result<(), Diagnostic> {
        let fill = color(word(s, "fill", "none"), number(s, "opacity", 1.));
        match p.kind.as_str() {
            "actor" => {}
            "database" => {
                self.shape(p.r#box, crate::model::element::Shape::Cylinder, s)?;
            }
            "queue" => {
                self.shape(p.r#box, crate::model::element::Shape::CylinderHorizontal, s)?;
            }
            kind => {
                // A system that is not yours is only outlined.
                let outlined = with(
                    &with(s, "stroke.style", "dashed"),
                    "stroke",
                    word(s, "text.color", "#1f2937"),
                );
                let boundary = kind == "boundary";
                let fill = fill.filter(|_| !boundary);
                let s = if boundary { &outlined } else { s };
                if let Some(path) =
                    rect(p.r#box).and_then(|r| rounded(r, [number(s, "radius", 0.); 4]))
                {
                    if let Some(c) = fill {
                        self.fill(&path, c);
                    }
                    self.stroke(&path, s, false)?;
                }
            }
        }
        if let Some(f) = p.figure {
            self.figure(f, &with(s, "stroke", word(s, "text.color", "#1f2937")))?;
        }
        if let Some(icon) = &p.icon {
            self.icon(icon, s)?;
        }
        self.text(&p.text, s)
    }

    /// A stick figure in `r`.
    fn figure(&mut self, r: Rect, s: &Style) -> Result<(), Diagnostic> {
        let (x, y, size) = (px(r.x), px(r.y), px(r.w));
        let cx = x + size / 2.;
        let head = size * 0.16;
        if let Some(path) = circle(cx, y + head + 1., head) {
            self.stroke(&path, s, false)?;
        }
        let neck = y + 2. * head + 1.;
        let hip = y + size * 0.68;
        let arms = neck + size * 0.12;
        for line in [
            [(cx, neck), (cx, hip)],
            [(cx - size * 0.28, arms), (cx + size * 0.28, arms)],
            [(cx, hip), (cx - size * 0.24, y + size - 1.)],
            [(cx, hip), (cx + size * 0.24, y + size - 1.)],
        ] {
            if let Some(path) = polyline(&line, false) {
                self.stroke(&path, s, false)?;
            }
        }
        Ok(())
    }

    fn message(&mut self, m: &SequenceMessage, s: &Style) -> Result<(), Diagnostic> {
        let points: Vec<(f32, f32)> = m.points.iter().copied().map(at).collect();
        let dashed = matches!(m.kind.as_str(), "reply" | "stream");
        let solid = with(s, "stroke.style", "solid");
        let line = if dashed {
            with(s, "stroke.style", "dashed")
        } else {
            s.clone()
        };
        if let Some(path) = polyline(&points, false) {
            self.stroke(&path, &line, false)?;
        }
        let stroke = word(s, "stroke", "#566681").to_string();
        if let [.., before, tip] = points.as_slice() {
            let toward = if tip.0 >= before.0 { 1. } else { -1. };
            let head = |x: f32| {
                [
                    (x - 9. * toward, tip.1 - 4.5),
                    (x, tip.1),
                    (x - 9. * toward, tip.1 + 4.5),
                ]
            };
            if m.kind == "sync" {
                if let (Some(path), Some(c)) = (polyline(&head(tip.0), true), color(&stroke, 1.)) {
                    self.fill(&path, c);
                }
            } else {
                let count: &[f32] = if m.kind == "stream" { &[0., 6.] } else { &[0.] };
                for back in count {
                    if let Some(path) = polyline(&head(tip.0 - back * toward), false) {
                        self.stroke(&path, &solid, false)?;
                    }
                }
            }
        }
        let outside = if m.found {
            points.first()
        } else if m.lost {
            points.last()
        } else {
            None
        };
        if let (Some(p), Some(c)) = (outside, color(&stroke, 1.)) {
            if let Some(path) = circle(p.0, p.1, 4.) {
                self.fill(&path, c);
            }
        }
        if let Some(d) = m.destroy {
            let (x, y) = at(d);
            let cross = with(&solid, "stroke", word(s, "text.color", "#1f2937"));
            for line in [
                [(x - 7., y - 7.), (x + 7., y + 7.)],
                [(x - 7., y + 7.), (x + 7., y - 7.)],
            ] {
                if let Some(path) = polyline(&line, false) {
                    self.stroke(&path, &cross, false)?;
                }
            }
        }
        if let Some(t) = &m.text {
            self.text(t, s)?;
        }
        Ok(())
    }
}
