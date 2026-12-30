//! Routes are owner-local, while markers and labels are already in diagram space.
use super::{
    Canvas, Diagnostic, GapMask, Num, PathBuilder, ResolvedGeometry, Scalar, Style, color, geom,
    number, padded, point, px, word,
};
use geom::{
    result::{ConnectorGeometry, Hop, MarkerFill, MarkerOutline, MarkerPart, Point, Segment},
    text,
};

fn line(path: &mut PathBuilder, p: Point) {
    path.line_to(px(p.x), px(p.y));
}
fn hop(path: &mut PathBuilder, s: &Segment, h: &Hop, reversed: bool) {
    let (a, b) = if reversed {
        (px(h.to), px(h.from))
    } else {
        (px(h.from), px(h.to))
    };
    let offset = |v, d| {
        if s.from.y == s.to.y {
            (v, px(s.from.y) - d)
        } else {
            (px(s.from.x) + d, v)
        }
    };
    let (x, y) = offset(a, 0.);
    path.line_to(x, y);
    let (x, y) = offset(b, 0.);
    match h.shape.as_str() {
        "gap" => path.move_to(x, y),
        "square" => {
            for v in [a, b] {
                let (u, w) = offset(v, px(h.size) / 2.);
                path.line_to(u, w);
            }
            path.line_to(x, y);
        }
        _ => {
            let (u, w) = offset(f32::midpoint(a, b), px(h.size));
            path.quad_to(u, w, x, y);
        }
    }
}

fn route(c: &ConnectorGeometry, x: f32, y: f32) -> Option<tiny_skia::Path> {
    let mut path = PathBuilder::new();
    let endpoint = |p: Point, m: &Option<geom::result::MarkerOutline>| {
        m.as_ref()
            .map_or_else(|| point(p), |m| (px(m.base.x) - x, px(m.base.y) - y))
    };
    let start = c
        .curve
        .map(|v| v.p0)
        .or_else(|| c.path.first().map(|s| s.from))?;
    let (a, b) = endpoint(start, &c.markers.start);
    path.move_to(a, b);
    if let Some(cv) = c.curve {
        let (u, v) = endpoint(cv.p3, &c.markers.end);
        path.cubic_to(px(cv.p1.x), px(cv.p1.y), px(cv.p2.x), px(cv.p2.y), u, v);
    }
    let mut remaining = c.hops.as_slice();
    let mut corners = c.corners.iter().peekable();
    for (i, s) in c.path.iter().enumerate() {
        let n = remaining.iter().take_while(|h| h.segment == i).count();
        let (here, rest) = remaining.split_at(n);
        remaining = rest;
        if s.from.x > s.to.x || s.from.y > s.to.y {
            for h in here.iter().rev() {
                hop(&mut path, s, h, true);
            }
        } else {
            for h in here {
                hop(&mut path, s, h, false);
            }
        }
        if let Some(bend) = corners.next_if(|b| b.bend == i + 1) {
            line(&mut path, bend.from);
            path.quad_to(
                px(bend.control.x),
                px(bend.control.y),
                px(bend.to.x),
                px(bend.to.y),
            );
        } else if i + 1 == c.path.len() {
            let (u, v) = endpoint(s.to, &c.markers.end);
            path.line_to(u, v);
        } else {
            line(&mut path, s.to);
        }
    }
    path.finish()
}

impl Canvas {
    /// Strokes a connector line, cut where its labels sit; nothing is painted behind the text.
    fn stroke_route(
        &mut self,
        path: &tiny_skia::Path,
        c: &ConnectorGeometry,
        s: &Style,
        (x, y): (f32, f32),
    ) -> Result<(), Diagnostic> {
        let original = self.transform;
        let pad = number(s, "label.padding", 0.);
        let gaps: Vec<_> = c
            .labels
            .iter()
            .filter_map(|l| padded(l.r#box, pad))
            .collect();
        let prepared = GapMask::prepare(
            &mut self.gaps,
            self.image.width(),
            self.image.height(),
            self.clip.as_ref(),
            &gaps,
            original,
            &mut self.budget,
        )?;
        let saved = prepared.map(|gap| {
            let clip = self.clip.replace(gap.mask);
            (gap.dirty, clip)
        });
        self.transform = original.post_translate(x, y);
        let stroked = self.stroke(path, s, false);
        self.transform = original;
        if let Some((dirty, clip)) = saved {
            let mask = std::mem::replace(&mut self.clip, clip);
            if self.clip.is_none() {
                self.gaps = mask.map(|mask| GapMask { mask, dirty });
            }
        }
        stroked
    }
    /// Draws one end marker in the line's color.
    pub(super) fn marker(&mut self, m: &MarkerOutline, s: &Style) -> Result<(), Diagnostic> {
        for part in &m.parts {
            let mut p = PathBuilder::new();
            let fill = match part {
                MarkerPart::Circle {
                    center,
                    radius,
                    fill,
                } => {
                    p.push_circle(px(center.x), px(center.y), px(*radius));
                    *fill
                }
                MarkerPart::Polygon { points, .. } | MarkerPart::Polyline { points } => {
                    if let Some((first, rest)) = points.split_first() {
                        p.move_to(px(first.x), px(first.y));
                        for pt in rest {
                            line(&mut p, *pt);
                        }
                    }
                    if let MarkerPart::Polygon { fill, .. } = part {
                        p.close();
                        *fill
                    } else {
                        MarkerFill::None
                    }
                }
            };
            if let Some(path) = p.finish() {
                if fill == MarkerFill::Line {
                    if let Some(ink) = color(word(s, "stroke", "none"), number(s, "opacity", 1.)) {
                        self.fill(&path, ink);
                    }
                }
                self.stroke(&path, s, true)?;
            }
        }
        Ok(())
    }

    pub(super) fn connector(
        &mut self,
        c: &ConnectorGeometry,
        g: &ResolvedGeometry,
        s: &Style,
    ) -> Result<(), Diagnostic> {
        let (x, y) = g
            .elements
            .get(&c.owner)
            .filter(|_| c.owner != "root")
            .map_or((0., 0.), |e| (px(e.content.x), px(e.content.y)));
        if let Some(path) = route(c, x, y) {
            self.stroke_route(&path, c, s, (x, y))?;
        }
        for m in c.markers.start.iter().chain(&c.markers.end) {
            self.marker(m, s)?;
        }
        for label in &c.labels {
            let r = label.r#box;
            let num = |k: &str, default| match s.0.get(k) {
                Some(Scalar::Number(v)) => *v,
                _ => Num::from_thousandths(default),
            };
            let weight =
                if word(s, "font.weight", "") == "bold" || number(s, "font.weight", 400.) >= 600. {
                    700
                } else {
                    400
                };
            let selection = text::select_font(word(s, "font.family", "sans"), weight);
            let layout = text::layout(
                &label.text,
                selection.font,
                num("font.size", 14000),
                num("line.height", geom::num::LINE_HEIGHT_DEFAULT),
                None,
                text::Align::Start,
            );
            self.text(
                &layout.into_box(
                    Point { x: r.x, y: r.y },
                    selection.font,
                    selection.substituted,
                ),
                s,
            )?;
        }
        Ok(())
    }
}
