//! Checks custom SVG and finds its bounds (feature 010, INV-S3).
//!
//! Only shapes, gradients, clip paths and styles are accepted: nothing that runs, loads something
//! else, or multiplies the work of drawing. Text is refused because no fonts are loaded for art.

use resvg::usvg;

use crate::diag::code;
use crate::value::Num;

const SVG_NS: &str = "http://www.w3.org/2000/svg";
const ELEMENTS: [&str; 18] = [
    "svg",
    "g",
    "path",
    "rect",
    "circle",
    "ellipse",
    "line",
    "polyline",
    "polygon",
    "defs",
    "linearGradient",
    "radialGradient",
    "stop",
    "clipPath",
    "use",
    "symbol",
    "title",
    "desc",
];
/// Described by the art's tool, never drawn.
const IGNORED: [&str; 1] = ["metadata"];
const MAX_NODES: usize = 4_000;
const MAX_DEPTH: usize = 32;
const MAX_USES: usize = 64;
/// The most dashes one drawing may have, after `<use>` is expanded.
const MAX_DASHES: u64 = 10_000;
/// The largest side of a `viewBox`, in thousandths.
const MAX_SIDE: i64 = 100_000_000;

/// Why art is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    /// The diagnostic code.
    pub code: &'static str,
    /// What is wrong.
    pub message: String,
}

fn refuse(code: &'static str, message: impl Into<String>) -> Refused {
    Refused {
        code,
        message: message.into(),
    }
}

fn unsafe_art(message: impl Into<String>) -> Refused {
    refuse(code::SVG_UNSAFE, message)
}

/// Accepted art.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Art {
    /// `viewBox`: min x, min y, width, height, in thousandths.
    pub view: [i64; 4],
    /// The document with the root's `width`, `height` and `preserveAspectRatio` taken out, so
    /// that it is drawn exactly in `viewBox` units.
    pub normalized: String,
    /// How many dashes drawing it makes.
    pub dashes: u64,
}

/// Whether a `url(...)` anywhere in `value` points outside the document.
fn external_url(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.split("url(").skip(1).any(|rest| {
        !rest
            .trim_start_matches([' ', '\t', '\n', '\r', '"', '\''])
            .starts_with('#')
    })
}

/// A number such as `24`, `24.5` or `24px`.
fn length(text: &str) -> Option<i64> {
    let text = text.trim();
    let number = text.strip_suffix("px").unwrap_or(text);
    Num::parse(number).ok().map(Num::thousandths)
}

/// How deep the elements nest, or `None` past [`MAX_DEPTH`]. The XML parser recurses, so this has
/// to be known before it runs. Comments, CDATA, instructions and quoted values are skipped as the
/// parser skips them; anything it would not accept either may be miscounted, since it fails there.
fn shallow_enough(source: &str) -> bool {
    let mut rest = source;
    let mut depth = 0usize;
    while let Some(at) = rest.find('<') {
        rest = &rest[at..];
        let skip = [("<!--", "-->"), ("<![CDATA[", "]]>"), ("<?", "?>")]
            .into_iter()
            .find(|(open, _)| rest.starts_with(open));
        if let Some((open, close)) = skip {
            let Some(end) = rest.get(open.len()..).and_then(|r| r.find(close)) else {
                return true;
            };
            rest = &rest[open.len() + end + close.len()..];
            continue;
        }
        let closing = rest.starts_with("</");
        let mut quote = None;
        let mut previous = ' ';
        let Some(end) = rest.char_indices().find_map(|(i, c)| {
            match quote {
                Some(q) if c == q => quote = None,
                Some(_) => {}
                None if c == '"' || c == '\'' => quote = Some(c),
                None if c == '>' => return Some(i),
                None => previous = c,
            }
            None
        }) else {
            return true;
        };
        if closing {
            depth = depth.saturating_sub(1);
        } else if previous != '/' {
            depth += 1;
            if depth > MAX_DEPTH {
                return false;
            }
        }
        rest = &rest[end + 1..];
    }
    true
}

/// Whether CSS asks for a filter, whose cost has no bound in the size of the art.
fn costly_css(css: &str) -> bool {
    css.to_ascii_lowercase().contains("filter")
}

/// Parses SVG that may not pull in anything from outside itself.
pub(crate) fn parse(text: &str) -> Option<usvg::Tree> {
    let options = usvg::Options {
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _| None),
            resolve_string: Box::new(|_, _| None),
        },
        ..usvg::Options::default()
    };
    usvg::Tree::from_str(text, &options).ok()
}

/// How many dashes drawing `group` makes: the length of each dashed outline over the length of
/// its pattern. Both are in the path's own units, so no transform changes the ratio. A curve's
/// control polygon is at least as long as the curve.
fn dashes(group: &usvg::Group) -> f64 {
    use usvg::tiny_skia_path::{PathSegment, Point};
    let mut total = 0.0;
    for node in group.children() {
        let path = match node {
            usvg::Node::Group(inner) => {
                total += dashes(inner);
                continue;
            }
            usvg::Node::Path(path) => path,
            _ => continue,
        };
        let Some(pattern) = path.stroke().and_then(usvg::Stroke::dasharray) else {
            continue;
        };
        let period: f64 = pattern.iter().map(|v| f64::from(*v)).sum();
        let mut length = 0.0;
        let mut at = Point::zero();
        let mut start = Point::zero();
        let mut to = |from: &mut Point, next: Point| {
            length += f64::from((next.x - from.x).hypot(next.y - from.y));
            *from = next;
        };
        for segment in path.data().segments() {
            match segment {
                PathSegment::MoveTo(p) => (at, start) = (p, p),
                PathSegment::LineTo(p) => to(&mut at, p),
                PathSegment::QuadTo(a, p) => {
                    to(&mut at, a);
                    to(&mut at, p);
                }
                PathSegment::CubicTo(a, b, p) => {
                    to(&mut at, a);
                    to(&mut at, b);
                    to(&mut at, p);
                }
                PathSegment::Close => to(&mut at, start),
            }
        }
        #[allow(clippy::cast_precision_loss)]
        let marks = (pattern.len() / 2).max(1) as f64;
        total += length / period.max(f64::MIN_POSITIVE) * marks;
    }
    total
}

/// Refuses anything that is not a plain drawing.
fn check_elements(document: &roxmltree::Document<'_>) -> Result<(), Refused> {
    let too_large = |what: &str| refuse(code::SVG_TOO_LARGE, format!("The SVG has {what}."));
    let mut nodes = 0;
    let mut uses = Vec::new();
    for node in document.descendants() {
        if node.is_pi() {
            return Err(unsafe_art("Processing instructions are not allowed."));
        }
        if !node.is_element() {
            continue;
        }
        nodes += 1;
        if nodes > MAX_NODES {
            return Err(too_large("more than 4000 elements"));
        }
        // Editor data in other namespaces is never drawn.
        if node.tag_name().namespace() != Some(SVG_NS) {
            continue;
        }
        let name = node.tag_name().name();
        if name == "style" {
            let css: String = node.descendants().filter_map(|n| n.text()).collect();
            if css.contains('\\') || css.contains('@') || external_url(&css) || costly_css(&css) {
                return Err(unsafe_art(
                    "<style> may not import, escape, load or filter anything.",
                ));
            }
        } else if !ELEMENTS.contains(&name) && !IGNORED.contains(&name) {
            return Err(unsafe_art(format!("<{name}> is not allowed.")));
        }
        // With two, which one the renderer follows is not ours to say.
        if node.attributes().filter(|a| a.name() == "href").count() > 1 {
            return Err(unsafe_art("An element may have only one href."));
        }
        for a in node.attributes() {
            let (key, value) = (a.name(), a.value());
            if key.starts_with("on") {
                return Err(unsafe_art(format!(
                    "The event handler '{key}' is not allowed."
                )));
            }
            if key == "href" && !value.starts_with('#') {
                return Err(unsafe_art("A link may only point inside the document."));
            }
            if external_url(value) || value.contains('\\') && key == "style" {
                return Err(unsafe_art("url() may only point inside the document."));
            }
            if key == "filter" || key == "style" && costly_css(value) {
                return Err(unsafe_art("Filters are not allowed."));
            }
        }
        if name == "use" {
            uses.push(node);
        }
    }
    // A `use` of something that holds a `use` could multiply without end.
    if uses.len() > MAX_USES {
        return Err(too_large("more than 64 <use> elements"));
    }
    for one in &uses {
        let target = one
            .attributes()
            .find(|a| a.name() == "href")
            .and_then(|a| a.value().strip_prefix('#'));
        let holds_use = document
            .descendants()
            .filter(|n| {
                // `id` and `xml:id` alike.
                target.is_some()
                    && n.attributes()
                        .any(|a| a.name() == "id" && Some(a.value()) == target)
            })
            .any(|n| n.descendants().any(|d| d.tag_name().name() == "use"));
        if holds_use {
            return Err(unsafe_art("A <use> may not repeat another <use>."));
        }
    }
    Ok(())
}

/// The `viewBox`, or else the size of the root.
fn bounds(root: roxmltree::Node<'_, '_>) -> Result<[i64; 4], Refused> {
    let too_large = |what: &str| refuse(code::SVG_TOO_LARGE, format!("The SVG has {what}."));
    let view = match root.attribute("viewBox") {
        Some(text) => {
            let parts: Vec<Option<i64>> = text
                .split([' ', ','])
                .filter(|p| !p.is_empty())
                .map(length)
                .collect();
            match parts.as_slice() {
                [Some(left), Some(top), Some(wide), Some(high)] => {
                    Some([*left, *top, *wide, *high])
                }
                _ => None,
            }
        }
        None => root
            .attribute("width")
            .and_then(length)
            .zip(root.attribute("height").and_then(length))
            .map(|(w, h)| [0, 0, w, h]),
    };
    let view = view.filter(|v| v[2] > 0 && v[3] > 0).ok_or_else(|| {
        refuse(
            code::SVG_NO_BOUNDS,
            "The SVG has no viewBox, and no width and height in pixels.",
        )
    })?;
    if view[2] > MAX_SIDE || view[3] > MAX_SIDE {
        return Err(too_large("a side longer than 100000"));
    }
    Ok(view)
}

/// Checks `source` and reads its bounds.
///
/// # Errors
/// [`Refused`]: `value.bad_form`, `svg.unsafe`, `svg.no_bounds` or `svg.too_large`.
pub fn inspect(source: &str) -> Result<Art, Refused> {
    let too_large = |what: &str| refuse(code::SVG_TOO_LARGE, format!("The SVG has {what}."));
    // Bounds the parser's own work and nesting before it starts.
    if source.matches('<').count() > 2 * MAX_NODES {
        return Err(too_large("more than 4000 elements"));
    }
    // A document type can declare entities that expand into anything.
    if source.contains("<!DOCTYPE") {
        return Err(refuse(
            code::VALUE_BAD_FORM,
            "The SVG may not declare a document type.",
        ));
    }
    if !shallow_enough(source) {
        return Err(too_large("elements nested more than 32 deep"));
    }
    let document = roxmltree::Document::parse(source).map_err(|e| {
        refuse(
            code::VALUE_BAD_FORM,
            format!("The SVG cannot be read: {e}."),
        )
    })?;
    let root = document.root_element();
    if root.tag_name().name() != "svg" || root.tag_name().namespace() != Some(SVG_NS) {
        return Err(refuse(
            code::VALUE_BAD_FORM,
            format!("The root must be <svg xmlns=\"{SVG_NS}\">."),
        ));
    }
    check_elements(&document)?;
    let view = bounds(root)?;
    let normalized = normalize(source, root, view);
    // The renderer's own parser resolves CSS, inheritance and `<use>`. A drawing it cannot read
    // is reported when it is drawn.
    let count = if source.contains("stroke-dasharray") {
        parse(&normalized).map_or(0.0, |tree| dashes(tree.root()))
    } else {
        0.0
    };
    #[allow(clippy::cast_precision_loss)]
    if count > MAX_DASHES as f64 {
        return Err(too_large("more than 10000 dashes"));
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let dashes = count.ceil() as u64;
    Ok(Art {
        view,
        normalized,
        dashes,
    })
}

fn normalize(source: &str, root: roxmltree::Node<'_, '_>, view: [i64; 4]) -> String {
    let mut cuts: Vec<std::ops::Range<usize>> = root
        .attributes()
        .filter(|a| {
            a.namespace().is_none()
                && matches!(
                    a.name(),
                    "width" | "height" | "preserveAspectRatio" | "viewBox"
                )
        })
        .map(|a| a.range())
        .collect();
    cuts.sort_by_key(|r| r.start);
    let mut out = String::new();
    let mut at = 0;
    // The new viewBox goes straight after the root's name.
    let name_end = source
        .get(root.range().start + 1..)
        .and_then(|s| s.find(|c: char| c.is_whitespace() || c == '>' || c == '/'))
        .map_or(source.len(), |i| root.range().start + 1 + i);
    let [x, y, w, h] = view.map(Num::from_thousandths);
    let view_box = format!(" viewBox=\"{x} {y} {w} {h}\"");
    out.push_str(source.get(..name_end).unwrap_or_default());
    out.push_str(&view_box);
    at = at.max(name_end);
    for cut in cuts {
        out.push_str(source.get(at..cut.start).unwrap_or_default());
        at = cut.end;
    }
    out.push_str(source.get(at..).unwrap_or_default());
    out
}

/// Where the point `p` of the art (in `viewBox` thousandths) lands in the box `r`, and the scale
/// and offset that put it there: the art is contained and centered, or stretched.
#[must_use]
pub fn place(view: [i64; 4], r: [i64; 4], stretch: bool) -> Placement {
    let ratio = |to: i64, from: i64| i128::from(to) * 1_000_000 / i128::from(from.max(1));
    let (mut sx, mut sy) = (ratio(r[2], view[2]), ratio(r[3], view[3]));
    if !stretch {
        sx = sx.min(sy);
        sy = sx;
    }
    let scaled = |v: i64, s: i128| i64::try_from(i128::from(v) * s / 1_000_000).unwrap_or(0);
    let left = r[0] + (r[2] - scaled(view[2], sx)) / 2;
    let top = r[1] + (r[3] - scaled(view[3], sy)) / 2;
    Placement {
        area: [left, top, scaled(view[2], sx), scaled(view[3], sy)],
        view,
    }
}

/// Art placed in a box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    /// The rectangle the `viewBox` covers.
    pub area: [i64; 4],
    view: [i64; 4],
}

impl Placement {
    /// The diagram point of a point given in `viewBox` thousandths.
    #[must_use]
    pub fn point(&self, p: [i64; 2]) -> [i64; 2] {
        let [min_x, min_y, width, height] = self.view;
        let [left, top, wide, high] = self.area;
        let axis = |v: i64, min: i64, from: i64, to: i64, start: i64| {
            let along = i128::from(v - min) * i128::from(to) / i128::from(from.max(1));
            start + i64::try_from(along).unwrap_or(0)
        };
        let [x, y] = p;
        [
            axis(x, min_x, width, wide, left),
            axis(y, min_y, height, high, top),
        ]
    }
}
