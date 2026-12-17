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
        Shape::Cylinder => {
            let cap = w.min(h) / geom::num::CYLINDER_CAP_DIV as f32;
            let delta = cap * 4. / 3.;
            let (top, base) = (y + cap, bottom - cap);
            path.move_to(x, top);
            path.cubic_to(x, top - delta, right, top - delta, right, top);
            path.line_to(right, base);
            path.cubic_to(right, base + delta, x, base + delta, x, base);
            path.close();
            path.move_to(x, top);
            path.cubic_to(x, top + delta, right, top + delta, right, top);
            return path.finish();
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

struct Canvas {
    image: Pixmap,
    transform: Transform,
    background: Color,
    clip: Option<Mask>,
    budget: Budget,
}
impl Canvas {
    fn spend(&mut self, work: u64) -> Result<(), Diagnostic> {
        self.budget.spend(work).map_or(Ok(()), Err)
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
        .unwrap_or("$colour.canvas");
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
        if let Some(path) = shape.and_then(|s| outline(geo.abs, s, number(&style, "radius", 0.))) {
            if let Some(c) = color(word(&style, "fill", "none"), number(&style, "opacity", 1.)) {
                canvas.fill(&path, c);
            }
            canvas.stroke(&path, &style, false)?;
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
