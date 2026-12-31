//! Direct PNG output from the same layout.geometry used for inspection.
//! Layout stays fixed-point. Only the rasterizer uses floating-point device coordinates.
#![allow(clippy::cast_precision_loss, clippy::many_single_char_names)]
mod callouts;
mod connectors;
mod fonts;
mod icons;
mod sequence;
mod tables;

use crate::{
    Budget, Limits, Loaded, Resolver,
    diag::{Diagnostic, ValidationReport, code},
    geom::layout::PaintStyles,
    geom::{
        self,
        result::{Point, Rect, ResolvedGeometry},
    },
    model::{Body, Scalar, Shape, Style},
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
/// Returns the collected diagnostics if validation, layout, rasterization, or encoding fails.
pub fn png(
    bytes: &[u8],
    limits: &Limits,
    resolver: &dyn Resolver,
    default_theme: bool,
) -> Result<Png, ValidationReport> {
    png_with_encoder(bytes, limits, resolver, default_theme, encode_png)
}

fn png_with_encoder(
    bytes: &[u8],
    limits: &Limits,
    resolver: &dyn Resolver,
    default_theme: bool,
    encode: impl FnOnce(Pixmap) -> Result<Vec<u8>, png::EncodingError>,
) -> Result<Png, ValidationReport> {
    let mut cascade = crate::theme::cascade::Cascade::default();
    let mut loaded = crate::load_with_theme(
        bytes,
        limits,
        resolver,
        default_theme,
        Some(&mut cascade.selectors),
    );
    let mut styles = PaintStyles::default();
    let layout = geom::resolve_with_styles(&loaded, limits, Some(&mut styles), cascade);
    let mut diagnostics = layout.diagnostics;
    let Some(g) = layout.geometry else {
        return Err(ValidationReport::new(diagnostics));
    };
    loaded.spans = crate::SpanTable::default();
    diagnostics.append(&mut loaded.diagnostics);
    let result = draw(&loaded, &g, &styles, limits).map_err(|error| {
        diagnostics.push(error);
        ValidationReport::new(std::mem::take(&mut diagnostics))
    })?;
    drop(styles);
    drop(g);
    drop(loaded);
    let (width, height) = (result.width(), result.height());
    let bytes = encode(result).map_err(|error| {
        diagnostics.push(
            Diagnostic::error(
                code::RENDER_PNG_ENCODE,
                format!("PNG encoding failed: {error}"),
            )
            .with_hint("Report the failure with the diagram and Boxscape version."),
        );
        ValidationReport::new(std::mem::take(&mut diagnostics))
    })?;
    Ok(Png {
        bytes,
        width,
        height,
        diagnostics,
    })
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn encode_png(pixmap: Pixmap) -> Result<Vec<u8>, png::EncodingError> {
    let (width, height) = (pixmap.width(), pixmap.height());
    // PNG needs straight alpha. Drawing is finished, so convert the owned raster in place.
    let mut rgba = pixmap.take();
    for pixel in rgba.chunks_exact_mut(4) {
        let [red, green, blue, alpha] = pixel else {
            continue;
        };
        if *alpha == 255 || (*red, *green, *blue, *alpha) == (0, 0, 0, 0) {
            continue;
        }
        // Match tiny-skia's demultiply(), including saturating infinity to 255 and NaN to 0.
        let normalized_alpha = f64::from(*alpha) / 255.0;
        let straight = |channel| (f64::from(channel) / normalized_alpha + 0.5) as u8;
        (*red, *green, *blue) = (straight(*red), straight(*green), straight(*blue));
    }

    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&rgba)?;
    writer.finish()?;
    Ok(bytes)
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
        Shape::Rectangle | Shape::Rounded => return rounded(bounds, [radius; 4]),
    }
    path.close();
    path.finish()
}

/// A rectangle with its own radius at each corner: top left, top right, bottom right, bottom left.
fn rounded(bounds: tiny_skia::Rect, radii: [f32; 4]) -> Option<Path> {
    let (x, y, right, bottom) = (bounds.left(), bounds.top(), bounds.right(), bounds.bottom());
    let most = bounds.width().min(bounds.height()) / 2.;
    let [tl, tr, br, bl] = radii.map(|r| r.min(most).max(0.));
    if [tl, tr, br, bl].iter().all(|r| *r <= 0.) {
        return Some(PathBuilder::from_rect(bounds));
    }
    // The distance of a Bézier control point from the corner, for a quarter circle.
    let k = 0.447_715_25;
    let mut path = PathBuilder::new();
    path.move_to(x + tl, y);
    path.line_to(right - tr, y);
    path.cubic_to(right - tr * k, y, right, y + tr * k, right, y + tr);
    path.line_to(right, bottom - br);
    path.cubic_to(
        right,
        bottom - br * k,
        right - br * k,
        bottom,
        right - br,
        bottom,
    );
    path.line_to(x + bl, bottom);
    path.cubic_to(x + bl * k, bottom, x, bottom - bl * k, x, bottom - bl);
    path.line_to(x, y + tl);
    path.cubic_to(x, y + tl * k, x + tl * k, y, x + tl, y);
    path.close();
    path.finish()
}

/// A white mask shared by successive routes. Only the antialiased bounds of
/// the previous and current gaps need to be touched after initialization.
struct GapMask {
    mask: Mask,
    dirty: tiny_skia::IntRect,
}

impl GapMask {
    fn rows(mask: &mut Mask, bounds: tiny_skia::IntRect) -> impl Iterator<Item = &mut [u8]> {
        let width = mask.width() as usize;
        mask.data_mut()
            .chunks_exact_mut(width)
            .skip(bounds.top().unsigned_abs() as usize)
            .take(bounds.height() as usize)
            .filter_map(move |row| {
                row.get_mut(
                    bounds.left().unsigned_abs() as usize..bounds.right().unsigned_abs() as usize,
                )
            })
    }

    fn prepare(
        scratch: &mut Option<Self>,
        width: u32,
        height: u32,
        existing: Option<&Mask>,
        gaps: &[tiny_skia::Rect],
        transform: Transform,
        budget: &mut Budget,
    ) -> Result<Option<Self>, Diagnostic> {
        let mut holes = PathBuilder::new();
        for gap in gaps {
            holes.push_rect(*gap);
        }
        let Some(path) = holes.finish().and_then(|p| p.transform(transform)) else {
            return Ok(None);
        };
        let Some(bounds) = path
            .bounds()
            .outset(1., 1.)
            .and_then(|r| r.round_out())
            .and_then(|r| r.intersect(&tiny_skia::IntRect::from_xywh(0, 0, width, height)?))
        else {
            return Ok(None);
        };
        let pixels = u64::from(width) * u64::from(height);
        let work = u64::from(bounds.width()) * u64::from(bounds.height());
        if let Some(d) = budget.spend(
            work + if scratch.is_none() || existing.is_some() {
                pixels
            } else {
                0
            },
        ) {
            return Err(d);
        }
        let mut mask = if let Some(clip) = existing {
            clip.clone()
        } else if let Some(mut previous) = scratch.take() {
            for row in Self::rows(&mut previous.mask, previous.dirty) {
                row.fill(255);
            }
            previous.mask
        } else {
            let mut m = Mask::new(width, height).ok_or_else(limit)?;
            m.data_mut().fill(255);
            m
        };
        for row in Self::rows(&mut mask, bounds) {
            row.fill(0);
        }
        mask.fill_path(&path, FillRule::Winding, true, Transform::identity());
        let stride = width as usize;
        for (i, row) in Self::rows(&mut mask, bounds).enumerate() {
            let start = (i + bounds.top().unsigned_abs() as usize) * stride
                + bounds.left().unsigned_abs() as usize;
            if let Some(clip) = existing.and_then(|m| m.data().get(start..start + row.len())) {
                for (hole, kept) in row.iter_mut().zip(clip) {
                    *hole = u8::try_from((u16::from(*kept) * u16::from(!*hole) + 127) / 255)
                        .unwrap_or(0);
                }
            } else {
                for hole in row {
                    *hole = !*hole;
                }
            }
        }
        Ok(Some(Self {
            mask,
            dirty: bounds,
        }))
    }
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
    /// The installed brand icons.
    brand: Option<std::sync::Arc<crate::icons::Library>>,
    image: Pixmap,
    transform: Transform,
    clip: Option<Mask>,
    clip_bounds: Option<Rect>,
    gaps: Option<GapMask>,
    budget: Budget,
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
    fn clip_to(&mut self, bounds: Option<Rect>) -> Result<(), Diagnostic> {
        if self.clip_bounds == bounds {
            return Ok(());
        }
        self.clip_bounds = bounds;
        let Some(r) = bounds else {
            self.clip = None;
            return Ok(());
        };
        self.spend(u64::from(self.image.width()) * u64::from(self.image.height()))?;
        let mut mask = if let Some(mut previous) = self.clip.take() {
            previous.clear();
            previous
        } else {
            Mask::new(self.image.width(), self.image.height()).ok_or_else(limit)?
        };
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

fn draw(
    l: &Loaded,
    g: &ResolvedGeometry,
    styles: &PaintStyles,
    limits: &Limits,
) -> Result<Pixmap, Diagnostic> {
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
        brand: l.brand.clone(),
        image: Pixmap::new(width, height).ok_or_else(limit)?,
        transform: Transform::from_translate(-px(r.x), -px(r.y)),
        clip: None,
        clip_bounds: None,
        gaps: None,
        budget: Budget::new(limits.work),
    };
    canvas.image.fill(background);
    let mut elements = doc.walk_elements();
    elements.sort_by_key(|e| (e.ancestors.len(), e.element.z));
    let mut clips = std::collections::BTreeMap::new();
    let mut badged = Vec::new();
    for e in elements {
        let Some(id) = e.id else { continue };
        let Some(geo) = g.elements.get(id.as_str()) else {
            continue;
        };
        let mut clip = None;
        for ancestor in &e.ancestors {
            if let Some(bounds) = clips.get(&std::ptr::from_ref(*ancestor)) {
                clip = Some(match clip {
                    Some(previous) => intersect(previous, *bounds),
                    None => *bounds,
                });
            }
        }
        canvas.clip_to(clip)?;
        if !geo.badges.is_empty() {
            badged.push((id, geo, clip));
        }
        if geo.clipped {
            clips.insert(std::ptr::from_ref(e.element), geo.content);
        }
        let style = styles.elements.get(id).ok_or_else(limit)?;
        canvas.spend(area(geo.abs))?;
        let shape = match e.element.body {
            Body::Box { shape, .. } => Some(shape),
            Body::Container(_) | Body::Table(_) | Body::Entity(_) => Some(Shape::Rectangle),
            Body::Text { .. } | Body::Icon { .. } | Body::Svg(_) | Body::Sequence(_) => None,
        };
        if let Some(shape) = shape {
            canvas.shape(geo.abs, shape, style)?;
        }
        canvas.element_art(l, &e.element.body, geo.abs, style)?;
        canvas.element_sequence(e.id, geo, styles)?;
        canvas.element_text(&e.element.body, id, geo, styles, style)?;
        if let (Some(t), Some(paint)) = (&geo.table, styles.tables.get(id)) {
            canvas.table(geo.abs, t, paint, style)?;
        }
        if let Some(icon) = &geo.icon {
            let title = styles.tables.get(id).and_then(|p| p.title.as_ref());
            canvas.icon(icon, title.unwrap_or(style))?;
        }
    }
    canvas.clip_to(None)?;
    // Lead-lines go under the connectors so they never compete with them.
    for id in doc.callouts.keys() {
        if let (Some(c), Some(s)) = (g.callouts.get(id.as_str()), styles.notes.callouts.get(id)) {
            canvas.lead_line(c, s)?;
        }
    }
    for id in doc.connectors.keys() {
        if let (Some(c), Some(s)) = (g.connectors.get(id.as_str()), styles.connectors.get(id)) {
            canvas.connector(c, g, s)?;
        }
    }
    canvas.gaps = None;
    canvas.annotations(doc, g, &styles.notes)?;
    // Paint badges above all routes in the same reading order used in layout.
    for (id, geo, clip) in badged {
        canvas.clip_to(clip)?;
        for (position, style) in styles.badges.get(id).into_iter().flatten() {
            if let Some(b) = geo.badges.get(position.as_str()) {
                canvas.spend(area(b.r#box))?;
                canvas.shape(b.r#box, Shape::Rounded, style)?;
                canvas.text(&b.text, style)?;
            }
        }
    }
    Ok(canvas.image)
}

impl Canvas {
    /// The custom art of an `svg` element; other elements have none.
    fn element_art(
        &mut self,
        l: &Loaded,
        body: &Body,
        r: Rect,
        style: &Style,
    ) -> Result<(), Diagnostic> {
        let Body::Svg(svg) = body else {
            return Ok(());
        };
        match l.art(&svg.source) {
            Some(text) => self.art(svg, text, r, style),
            None => Ok(()),
        }
    }

    fn element_text(
        &mut self,
        body: &Body,
        id: &crate::model::Id,
        geo: &geom::result::ElementGeometry,
        styles: &PaintStyles,
        style: &Style,
    ) -> Result<(), Diagnostic> {
        if let Some(t) = geo.text.as_ref().filter(|_| geo.texts.is_empty()) {
            self.text(t, style)?;
        }
        if let Body::Box {
            text: Some(parts), ..
        } = body
        {
            for position in parts.0.keys() {
                if let Some(t) = geo.texts.get(position.as_str()) {
                    let zone = styles
                        .zones
                        .get(id)
                        .and_then(|zs| zs.iter().find(|(p, _)| p == position))
                        .map_or(style, |(_, s)| s);
                    self.text(t, zone)?;
                }
            }
        }
        for (name, slot) in &geo.slots {
            if let Some(icon) = &slot.icon {
                let slot_style = styles
                    .slots
                    .get(id)
                    .and_then(|s| s.iter().find(|(n, _)| n.as_str() == name.as_str()))
                    .map_or(style, |(_, s)| s);
                self.icon(icon, slot_style)?;
            }
            if let Some(t) = &slot.text {
                let slot_style = styles
                    .slots
                    .get(id)
                    .and_then(|slots| slots.get(name))
                    .ok_or_else(limit)?;
                self.text(t, slot_style)?;
            }
        }
        Ok(())
    }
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

    fn assert_png_pixels_eq(actual: &[u8], expected: &[u8]) {
        let actual = Pixmap::decode_png(actual).unwrap();
        let expected = Pixmap::decode_png(expected).unwrap();
        assert_eq!(actual.width(), expected.width());
        assert_eq!(actual.height(), expected.height());
        assert_eq!(actual.data(), expected.data());
    }

    #[test]
    fn owned_png_encoding_preserves_the_bytes_for_all_alpha_values() {
        let mut pixels = Vec::new();
        for alpha in 0..=255 {
            pixels.extend_from_slice(&[alpha / 3, alpha, alpha / 2, alpha]);
        }
        let size = tiny_skia::IntSize::from_wh(16, 16).unwrap();
        let pixmap = Pixmap::from_vec(pixels, size).unwrap();
        let expected = pixmap.encode_png().unwrap();
        assert_png_pixels_eq(&encode_png(pixmap).unwrap(), &expected);
    }

    #[test]
    fn inv_d1_png_encoding_preserves_out_of_range_channels() {
        let size = tiny_skia::IntSize::from_wh(2, 2).unwrap();
        let pixels = [10, 20, 30, 0, 10, 5, 0, 9, 255, 255, 255, 1, 0, 0, 0, 0];
        let pixmap = Pixmap::from_vec(pixels.to_vec(), size).unwrap();
        let expected = pixmap.encode_png().unwrap();
        assert_png_pixels_eq(&encode_png(pixmap).unwrap(), &expected);
    }

    #[test]
    fn inv_d1_png_encoding_preserves_nonzero_transparent_channels() {
        let size = tiny_skia::IntSize::from_wh(2, 1).unwrap();
        let pixmap = Pixmap::from_vec(vec![10, 20, 30, 0, 0, 0, 0, 0], size).unwrap();
        let expected = pixmap.encode_png().unwrap();
        assert_png_pixels_eq(&encode_png(pixmap).unwrap(), &expected);
    }

    #[test]
    fn inv_c5_png_encoding_error_preserves_earlier_diagnostics_in_json() {
        let doc = b"boxscape: \"0.1\"\nelements:\n  label:\n    type: text\n    text: Hello\n    style:\n      font.family: Comic Sans\n";
        let limits = Limits::default();
        let resolver = crate::resolver::InMemoryResolver::new();
        let success = png(doc, &limits, &resolver, false).unwrap();
        assert!(
            success
                .diagnostics
                .iter()
                .any(|d| d.code == code::META_NO_TITLE)
        );
        assert!(
            success
                .diagnostics
                .iter()
                .any(|d| d.code == code::TEXT_FONT_SUBSTITUTED)
        );

        let report = png_with_encoder(doc, &limits, &resolver, false, |_| {
            png::Encoder::new(Vec::new(), 1, 0)
                .write_header()
                .map(|_| Vec::new())
        })
        .unwrap_err();
        let example = include_str!("../../../examples/errors/render.png_encode.report.json");
        let mut expected: ValidationReport = serde_json::from_str(example).unwrap();
        expected.diagnostics.extend(success.diagnostics);
        crate::diag::sort_diagnostics(&mut expected.diagnostics);
        assert_eq!(
            serde_json::to_value(&report).unwrap(),
            serde_json::to_value(expected).unwrap()
        );
        assert_eq!(code::exit_code(&report.diagnostics), 3);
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

    fn alpha_at(mask: &Mask, x: u32, y: u32) -> u8 {
        mask.data()
            .get((y * mask.width() + x) as usize)
            .copied()
            .unwrap_or(0)
    }

    #[test]
    fn a_gap_clears_the_label_rects_and_keeps_the_rest() {
        let gaps = [padded(rect_at(20, 20, 20, 10), 4.).unwrap()];
        let mask = GapMask::prepare(
            &mut None,
            100,
            60,
            None,
            &gaps,
            Transform::identity(),
            &mut Budget::new(50000),
        )
        .unwrap()
        .unwrap()
        .mask;
        // inside the padded rect (16..44, 16..34): cut
        assert_eq!(alpha_at(&mask, 30, 25), 0);
        assert_eq!(alpha_at(&mask, 17, 17), 0);
        // outside: kept
        assert_eq!(alpha_at(&mask, 5, 25), 255);
        assert_eq!(alpha_at(&mask, 30, 50), 255);
        assert_eq!(alpha_at(&mask, 47, 25), 255);
    }

    #[test]
    fn overlapping_gaps_stay_cut() {
        let gaps = [
            padded(rect_at(10, 10, 20, 10), 0.).unwrap(),
            padded(rect_at(20, 10, 20, 10), 0.).unwrap(),
        ];
        let mask = GapMask::prepare(
            &mut None,
            60,
            40,
            None,
            &gaps,
            Transform::identity(),
            &mut Budget::new(50000),
        )
        .unwrap()
        .unwrap()
        .mask;
        for x in [12, 25, 38] {
            assert_eq!(alpha_at(&mask, x, 15), 0, "x={x}");
        }
    }

    #[test]
    fn a_gap_keeps_an_existing_clip() {
        let mut clip = Mask::new(60, 40).unwrap();
        clip.fill_path(
            &PathBuilder::from_rect(tiny_skia::Rect::from_xywh(0., 0., 30., 40.).unwrap()),
            FillRule::Winding,
            false,
            Transform::identity(),
        );
        let gaps = [padded(rect_at(5, 5, 4, 4), 0.).unwrap()];
        let mask = GapMask::prepare(
            &mut None,
            60,
            40,
            Some(&clip),
            &gaps,
            Transform::identity(),
            &mut Budget::new(50000),
        )
        .unwrap()
        .unwrap()
        .mask;
        assert_eq!(alpha_at(&mask, 20, 30), 255);
        assert_eq!(alpha_at(&mask, 45, 30), 0, "outside the clip stays clipped");
        assert_eq!(alpha_at(&mask, 6, 6), 0);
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
