//! Direct PNG output from the same layout.geometry used for inspection.
//! Layout stays fixed-point. Only the rasterizer uses floating-point device coordinates.
#![allow(clippy::cast_precision_loss, clippy::many_single_char_names)]
mod connectors;
mod fonts;

use crate::{
    Budget, Limits, Loaded, Resolver,
    diag::{Diagnostic, ValidationReport, code},
    geom::{
        self,
        result::{Point, Rect, ResolvedGeometry},
    },
    model::{Body, Element, Scalar, Shape, Slot, Style},
    theme::{effective_connector_style, effective_style_of_chain},
    value::Num,
};
use tiny_skia::{
    Color, FillRule, Mask, Paint, Path, PathBuilder, Pixmap, Stroke, StrokeDash, Transform,
};

/// A PNG and the diagnostics generated while resolving it.
#[derive(Debug)]
pub struct Png {
    /// Encoded file contents.
    pub bytes: Vec<u8>,
    /// Raster width in pixels.
    pub width: u32,
    /// Raster height in pixels.
    pub height: u32,
    /// Non-fatal layout warnings.
    pub diagnostics: Vec<Diagnostic>,
}

fn limit() -> Diagnostic {
    Diagnostic::error(
        code::LIMIT_WORK,
        "PNG exceeds the raster size or drawing work limit.",
    )
    .with_hint("Reduce the canvas or split the diagram.")
}

/// Validate and render a complete diagram. `default_theme` replaces the theme list only.
///
/// # Errors
/// Returns the collected diagnostics if validation, layout or rasterization fails.
pub fn png(
    bytes: &[u8],
    limits: &Limits,
    resolver: &dyn Resolver,
    default_theme: bool,
) -> Result<Png, ValidationReport> {
    let loaded = crate::load_with_theme(bytes, limits, resolver, default_theme);
    let layout = geom::resolve(&loaded, limits);
    let mut diagnostics = layout.diagnostics;
    let Some(g) = layout.geometry else {
        return Err(ValidationReport::new(diagnostics));
    };
    diagnostics.extend(loaded.diagnostics.iter().cloned());
    let result = draw(&loaded, &g, limits).map_err(|error| {
        diagnostics.push(error);
        ValidationReport::new(std::mem::take(&mut diagnostics))
    })?;
    let bytes = result
        .encode_png()
        .map_err(|_| ValidationReport::new(vec![limit()]))?;
    Ok(Png {
        bytes,
        width: result.width(),
        height: result.height(),
        diagnostics,
    })
}

fn px(n: Num) -> f32 {
    n.thousandths() as f32 / 1000.0
}
fn point(p: Point) -> (f32, f32) {
    (px(p.x), px(p.y))
}
fn word<'a>(s: &'a Style, key: &str, default: &'a str) -> &'a str {
    match s.0.get(key) {
        Some(Scalar::Text(t)) => t,
        _ => default,
    }
}
fn number(s: &Style, key: &str, default: f32) -> f32 {
    match s.0.get(key) {
        Some(Scalar::Number(n)) => px(*n),
        _ => default,
    }
}
fn color(s: &str, opacity: f32) -> Option<Color> {
    let hex = s.strip_prefix('#')?;
    let full = if hex.len() == 3 {
        hex.chars().flat_map(|c| [c, c]).collect::<String>()
    } else {
        hex.to_owned()
    };
    let value = u32::from_str_radix(&full, 16).ok()?;
    let [r, g, b, a] = if full.len() == 6 {
        (value << 8 | 255).to_be_bytes()
    } else {
        value.to_be_bytes()
    };
    let mut c = Color::from_rgba8(r, g, b, a);
    c.set_alpha(c.alpha() * opacity.clamp(0., 1.));
    Some(c)
}
fn rect(r: Rect) -> Option<tiny_skia::Rect> {
    tiny_skia::Rect::from_xywh(px(r.x), px(r.y), px(r.w), px(r.h))
}
/// The visible end face of a cylinder: the top ellipse, or the left one for a horizontal cylinder.
fn face(r: Rect, shape: Shape) -> Option<Path> {
    let horizontal = match shape {
        Shape::Cylinder => false,
        Shape::CylinderHorizontal => true,
        _ => return None,
    };
    cylinder(rect(r)?, horizontal).map(|(_, face)| face)
}

/// A cylinder's body outline (one closed contour) and its end face, drawn upright and then transposed
/// when `horizontal`. The cap half-height is `min(w, h) / 6`, as in the anchors.
fn cylinder(bounds: tiny_skia::Rect, horizontal: bool) -> Option<(Path, Path)> {
    let (x, y) = (bounds.left(), bounds.top());
    let (uw, uh) = if horizontal {
        (bounds.height(), bounds.width())
    } else {
        (bounds.width(), bounds.height())
    };
    let cap = uw.min(uh) / geom::num::CYLINDER_CAP_DIV as f32;
    let delta = cap * 4. / 3.;
    let (top, base) = (cap, uh - cap);
    // (u, v) are across and along the upright cylinder.
    let map = |u: f32, v: f32| {
        if horizontal {
            (x + v, y + u)
        } else {
            (x + u, y + v)
        }
    };
    let mut body = PathBuilder::new();
    let (px, py) = map(0., top);
    body.move_to(px, py);
    let (c1, c2, to) = (map(0., top - delta), map(uw, top - delta), map(uw, top));
    body.cubic_to(c1.0, c1.1, c2.0, c2.1, to.0, to.1);
    let to = map(uw, base);
    body.line_to(to.0, to.1);
    let (c1, c2, to) = (map(uw, base + delta), map(0., base + delta), map(0., base));
    body.cubic_to(c1.0, c1.1, c2.0, c2.1, to.0, to.1);
    body.close();
    let mut face = PathBuilder::new();
    face.move_to(px, py);
    let (c1, c2, to) = (map(0., top - delta), map(uw, top - delta), map(uw, top));
    face.cubic_to(c1.0, c1.1, c2.0, c2.1, to.0, to.1);
    let (c1, c2, to) = (map(uw, top + delta), map(0., top + delta), map(0., top));
    face.cubic_to(c1.0, c1.1, c2.0, c2.1, to.0, to.1);
    face.close();
    Some((body.finish()?, face.finish()?))
}
fn outline(r: Rect, shape: Shape, radius: f32) -> Option<Path> {
    let bounds = rect(r)?;
    let (x, y, right, bottom) = (bounds.left(), bounds.top(), bounds.right(), bounds.bottom());
    let (w, h) = (bounds.width(), bounds.height());
    let mut path = PathBuilder::new();
    match shape {
        Shape::Ellipse => return PathBuilder::from_oval(bounds),
        Shape::Diamond => {
            path.move_to(x + w / 2., y);
            path.line_to(right, y + h / 2.);
            path.line_to(x + w / 2., bottom);
            path.line_to(x, y + h / 2.);
        }
        Shape::Cylinder | Shape::CylinderHorizontal => {
            return cylinder(bounds, shape == Shape::CylinderHorizontal).map(|(body, _)| body);
        }
        Shape::Rectangle | Shape::Rounded => {
            let r = radius.min(w.min(h) / 2.);
            if r <= 0. {
                return Some(PathBuilder::from_rect(bounds));
            }
            let k = r * 0.447_715_25;
            path.move_to(x + r, y);
            path.line_to(right - r, y);
            path.cubic_to(right - k, y, right, y + k, right, y + r);
            path.line_to(right, bottom - r);
            path.cubic_to(right, bottom - k, right - k, bottom, right - r, bottom);
            path.line_to(x + r, bottom);
            path.cubic_to(x + k, bottom, x, bottom - k, x, bottom - r);
            path.line_to(x, y + r);
            path.cubic_to(x, y + k, x + k, y, x + r, y);
        }
    }
    path.close();
    path.finish()
}

/// The surface a label sits on: the fill of the deepest container under its center, else the canvas.
/// `surfaces` is in painting order, outermost first.
fn surface_under(surfaces: &[(Rect, Color)], background: Color, label: Rect) -> Color {
    let (cx, cy) = (
        px(label.x) + px(label.w) / 2.,
        px(label.y) + px(label.h) / 2.,
    );
    surfaces
        .iter()
        .rev()
        .find(|(r, _)| {
            cx >= px(r.x) && cx <= px(r.x) + px(r.w) && cy >= px(r.y) && cy <= px(r.y) + px(r.h)
        })
        .map_or(background, |(_, c)| *c)
}

/// `src` painted over the opaque `dst`; the result is opaque.
fn composite(src: Color, dst: Color) -> Color {
    let a = src.alpha();
    let mix = |s: f32, d: f32| s * a + d * (1. - a);
    Color::from_rgba(
        mix(src.red(), dst.red()),
        mix(src.green(), dst.green()),
        mix(src.blue(), dst.blue()),
        1.,
    )
    .unwrap_or(dst)
}

/// `r` grown by `pad` on every side.
fn padded(r: Rect, pad: f32) -> Option<tiny_skia::Rect> {
    tiny_skia::Rect::from_xywh(
        px(r.x) - pad,
        px(r.y) - pad,
        px(r.w) + 2. * pad,
        px(r.h) + 2. * pad,
    )
}

struct Canvas {
    image: Pixmap,
    transform: Transform,
    background: Color,
    clip: Option<Mask>,
    budget: Budget,
    /// Container fills painted so far, outermost first: what a connector label sits on.
    surfaces: Vec<(Rect, Color)>,
}
impl Canvas {
    fn spend(&mut self, work: u64) -> Result<(), Diagnostic> {
        self.budget.spend(work).map_or(Ok(()), Err)
    }
    /// Fills and strokes one box outline; a cylinder also gets its end face.
    fn shape(&mut self, r: Rect, shape: Shape, style: &Style) -> Result<(), Diagnostic> {
        if let Some(path) = outline(r, shape, number(style, "radius", 0.)) {
            if let Some(c) = color(word(style, "fill", "none"), number(style, "opacity", 1.)) {
                self.fill(&path, c);
            }
            self.stroke(&path, style, false)?;
            // A cylinder's end face is highlighted so it reads even without a stroke; a fill that is
            // already near white is shaded instead.
            if let Some(end) = face(r, shape) {
                if let Some(base) = color(word(style, "fill", "none"), 1.) {
                    let luma = 0.2126 * base.red() + 0.7152 * base.green() + 0.0722 * base.blue();
                    let (tone, alpha) = if luma > 0.97 {
                        ("#000000", 0.07)
                    } else {
                        ("#ffffff", 0.4)
                    };
                    if let Some(c) = color(tone, alpha * number(style, "opacity", 1.)) {
                        self.fill(&end, c);
                    }
                }
                self.stroke(&end, style, false)?;
            }
        }
        Ok(())
    }
    fn fill(&mut self, path: &Path, c: Color) {
        let mut paint = Paint::default();
        paint.set_color(c);
        self.image.fill_path(
            path,
            &paint,
            FillRule::Winding,
            self.transform,
            self.clip.as_ref(),
        );
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn stroke(&mut self, path: &Path, s: &Style, marker: bool) -> Result<(), Diagnostic> {
        let Some(c) = color(word(s, "stroke", "none"), number(s, "opacity", 1.)) else {
            return Ok(());
        };
        let width = number(s, "stroke.width", 1.);
        if width <= 0. {
            return Ok(());
        }
        let bounds = path.bounds();
        // Charge path complexity and covered pixels before dash generation or rasterization.
        let units = |v: f32| u64::from(v.ceil().clamp(1., 16_384.) as u32);
        let points = path.points().len() as u64;
        let span = units(bounds.width()) + units(bounds.height());
        self.spend(points.saturating_mul(span))?;
        self.spend(units(bounds.width() + width).saturating_mul(units(bounds.height() + width)))?;
        let mut paint = Paint::default();
        paint.set_color(c);
        let dash = match (marker, word(s, "stroke.style", "")) {
            (false, "dashed") => StrokeDash::new(vec![6., 4.], 0.),
            (false, "dotted") => StrokeDash::new(vec![1., 3.], 0.),
            _ => None,
        };
        self.image.stroke_path(
            path,
            &paint,
            &Stroke {
                width,
                dash,
                ..Stroke::default()
            },
            self.transform,
            self.clip.as_ref(),
        );
        Ok(())
    }
    fn clip_to(&mut self, r: Rect) -> Result<(), Diagnostic> {
        self.spend(u64::from(self.image.width()) * u64::from(self.image.height()))?;
        let mut mask = Mask::new(self.image.width(), self.image.height()).ok_or_else(limit)?;
        if let Some(bounds) = rect(r) {
            mask.fill_path(
                &PathBuilder::from_rect(bounds),
                FillRule::Winding,
                true,
                self.transform,
            );
        }
        self.clip = Some(mask);
        Ok(())
    }
}

fn dimension(n: Num) -> Result<u32, Diagnostic> {
    u32::try_from((n.thousandths().max(1) + 999) / 1000)
        .ok()
        .filter(|v| *v <= 16384)
        .ok_or_else(limit)
}

fn draw(l: &Loaded, g: &ResolvedGeometry, limits: &Limits) -> Result<Pixmap, Diagnostic> {
    let doc = l.diagram.as_ref().ok_or_else(limit)?;
    let r = g.canvas;
    let (width, height) = (dimension(r.w)?, dimension(r.h)?);
    let pixels = u64::from(width) * u64::from(height);
    if pixels > 16_777_216 || pixels > limits.work {
        return Err(limit());
    }
    let bg = doc
        .canvas
        .as_ref()
        .and_then(|c| c.background.as_deref())
        .unwrap_or("$color.canvas");
    let bg = match bg
        .strip_prefix('$')
        .and_then(|key| l.themes.tokens.get(key))
    {
        Some(Scalar::Text(t)) => t,
        _ => bg,
    };
    let background = color(bg, 1.).unwrap_or(Color::TRANSPARENT);
    let mut canvas = Canvas {
        image: Pixmap::new(width, height).ok_or_else(limit)?,
        background,
        transform: Transform::from_translate(-px(r.x), -px(r.y)),
        clip: None,
        budget: Budget::new(limits.work),
        surfaces: Vec::new(),
    };
    canvas.image.fill(background);
    let mut elements = doc.walk_elements();
    elements.sort_by_key(|e| (e.ancestors.len(), e.element.z));
    let mut clips = std::collections::BTreeMap::new();
    for e in elements {
        let Some(id) = e.id else { continue };
        let Some(geo) = g.elements.get(id.as_str()) else {
            continue;
        };
        canvas.clip = None;
        let mut clip = None;
        for ancestor in &e.ancestors {
            if let Some(bounds) = clips.get(&std::ptr::from_ref(*ancestor)) {
                clip = Some(match clip {
                    Some(previous) => intersect(previous, *bounds),
                    None => *bounds,
                });
            }
        }
        if let Some(bounds) = clip {
            canvas.clip_to(bounds)?;
        }
        if geo.clipped {
            clips.insert(std::ptr::from_ref(e.element), geo.content);
        }
        let mut chain = e.ancestors;
        chain.push(e.element);
        let style = effective_style_of_chain(l, &chain);
        canvas.spend(area(geo.abs))?;
        let shape = match e.element.body {
            Body::Box { shape, .. } => Some(shape),
            Body::Container(_) => Some(Shape::Rectangle),
            Body::Text { .. } => None,
        };
        if let Some(shape) = shape {
            canvas.shape(geo.abs, shape, &style)?;
            if matches!(e.element.body, Body::Container(_)) {
                if let Some(c) = color(word(&style, "fill", "none"), number(&style, "opacity", 1.))
                {
                    let base = surface_under(&canvas.surfaces, canvas.background, geo.abs);
                    canvas.surfaces.push((geo.abs, composite(c, base)));
                }
            }
        }
        if let Some(text) = &geo.text {
            canvas.text(text, &style)?;
        }
        if let Body::Container(c) = &e.element.body {
            for (name, slot) in &geo.slots {
                let Some(t) = &slot.text else { continue };
                let synthetic = Element::new(Body::Text {
                    text: String::new(),
                });
                let mut slot_chain = chain.clone();
                slot_chain.push(match c.slots.get(name) {
                    Some(Slot::Element(el)) => el,
                    _ => &synthetic,
                });
                canvas.text(t, &effective_style_of_chain(l, &slot_chain))?;
            }
        }
    }
    canvas.clip = None;
    for id in doc.connectors.keys() {
        if let (Some(c), Some(s)) = (
            g.connectors.get(id.as_str()),
            effective_connector_style(l, id),
        ) {
            canvas.connector(c, g, &s)?;
        }
    }
    Ok(canvas.image)
}

fn area(r: Rect) -> u64 {
    let units = |v: Num| v.thousandths().unsigned_abs().div_ceil(1000);
    units(r.w).saturating_mul(units(r.h))
}
fn intersect(a: Rect, b: Rect) -> Rect {
    let axis = |a: Num, w: Num, b: Num, h: Num| {
        let start = a.max(b);
        let end = (a.thousandths() + w.thousandths()).min(b.thousandths() + h.thousandths());
        (
            start,
            Num::from_thousandths((end - start.thousandths()).max(0)),
        )
    };
    let (x, w) = axis(a.x, a.w, b.x, b.w);
    let (y, h) = axis(a.y, a.h, b.y, b.h);
    Rect { x, y, w, h }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::cast_possible_truncation)]
    use super::*;
    use tiny_skia::PathSegment;

    fn contours(path: &Path) -> usize {
        path.segments()
            .filter(|s| matches!(s, PathSegment::MoveTo(_)))
            .count()
    }

    fn rect_of(w: f64, h: f64) -> Rect {
        Rect {
            x: Num::from_thousandths(0),
            y: Num::from_thousandths(0),
            w: Num::from_thousandths((w * 1000.) as i64),
            h: Num::from_thousandths((h * 1000.) as i64),
        }
    }

    #[test]
    fn a_cylinder_fills_as_one_contour() {
        // A second contour (the front lip of the top ellipse) wound the other way cancels the fill and
        // left a hole at the top.
        for shape in [Shape::Cylinder, Shape::CylinderHorizontal] {
            let path = outline(rect_of(120., 60.), shape, 0.).unwrap();
            assert_eq!(contours(&path), 1, "{shape:?}");
        }
    }

    fn rect_at(x: i64, y: i64, w: i64, h: i64) -> Rect {
        let t = |v: i64| Num::from_thousandths(v * 1000);
        Rect {
            x: t(x),
            y: t(y),
            w: t(w),
            h: t(h),
        }
    }

    fn rgb(r: u8, g: u8, b: u8) -> Color {
        Color::from_rgba8(r, g, b, 255)
    }

    #[test]
    fn a_label_sits_on_the_canvas_when_no_container_is_under_it() {
        let white = rgb(255, 255, 255);
        let blue = rgb(219, 234, 254);
        let surfaces = vec![(rect_at(0, 0, 100, 100), blue)];
        assert_eq!(
            surface_under(&surfaces, white, rect_at(200, 200, 40, 10)),
            white
        );
    }

    #[test]
    fn a_label_takes_the_deepest_container_under_its_center() {
        let white = rgb(255, 255, 255);
        let (blue, amber) = (rgb(219, 234, 254), rgb(254, 243, 199));
        // painted outermost first, so the last match is the deepest
        let surfaces = vec![
            (rect_at(0, 0, 100, 100), blue),
            (rect_at(10, 10, 30, 30), amber),
        ];
        assert_eq!(
            surface_under(&surfaces, white, rect_at(15, 15, 10, 10)),
            amber
        );
        assert_eq!(
            surface_under(&surfaces, white, rect_at(60, 60, 10, 10)),
            blue
        );
    }

    #[test]
    fn a_translucent_container_blends_over_what_is_behind_it() {
        let white = rgb(255, 255, 255);
        let half_black = Color::from_rgba8(0, 0, 0, 128);
        let got = composite(half_black, white);
        assert!(
            (got.red() - 0.498).abs() < 0.01 && (got.alpha() - 1.0).abs() < 1e-6,
            "{got:?}"
        );
    }

    #[test]
    fn label_padding_grows_the_background_on_every_side() {
        let b = padded(rect_at(10, 20, 40, 10), 4.).unwrap();
        assert_eq!(
            (b.left(), b.top(), b.width(), b.height()),
            (6., 16., 48., 18.)
        );
    }

    #[test]
    fn a_cylinder_has_a_separate_end_face() {
        let end = face(rect_of(120., 60.), Shape::Cylinder).unwrap();
        assert_eq!(contours(&end), 1);
        assert!(face(rect_of(120., 60.), Shape::Rectangle).is_none());
    }
}
