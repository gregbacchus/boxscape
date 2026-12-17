//! Test-only vector previews. SVG user coordinates are integer thousandths (INV-D1).
use boxscape_core::{
    Loaded,
    geom::result::*,
    model::{Body, Scalar, Shape, Style},
    theme::{effective_connector_style, effective_style},
    value::Num,
};
use std::fmt::Write;

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn paint(s: &str) -> &str {
    assert!(
        matches!(s, "none" | "transparent")
            || s.strip_prefix('#')
                .is_some_and(|s| s.bytes().all(|b| b.is_ascii_hexdigit()))
    );
    s
}

fn word<'a>(style: &'a Style, key: &str, default: &'a str) -> &'a str {
    match style.0.get(key) {
        Some(Scalar::Text(s)) => s,
        _ => default,
    }
}

fn number(style: &Style, key: &str, default: i64) -> i64 {
    match style.0.get(key) {
        Some(Scalar::Number(n)) => n.thousandths(),
        _ => default,
    }
}

fn rect(r: Rect) -> String {
    let [x, y, w, h] = [r.x, r.y, r.w, r.h].map(Num::thousandths);
    format!(r#"x="{x}" y="{y}" width="{w}" height="{h}""#)
}

fn shape(out: &mut String, r: Rect, shape: Shape, style: &Style) {
    let [x, y, w, h] = [r.x, r.y, r.w, r.h].map(Num::thousandths);
    let (cx, cy) = (x + w / 2, y + h / 2);
    let radius = number(style, "radius", 0);
    let fill = paint(word(style, "fill", "none"));
    writeln!(out, r#"<g fill="{fill}" {}>"#, stroke(style)).unwrap();
    let right = x + w;
    let bottom = y + h;
    let rx = w / 2;
    let ry = h / 2;
    match shape {
        Shape::Rectangle | Shape::Rounded => writeln!(out, r#"<rect {} rx="{radius}"/>"#, rect(r)),
        Shape::Diamond => writeln!(out, r#"<polygon points="{cx},{y} {right},{cy} {cx},{bottom} {x},{cy}"/>"#),
        Shape::Ellipse => writeln!(out, r#"<ellipse cx="{cx}" cy="{cy}" rx="{rx}" ry="{ry}"/>"#),
        Shape::Cylinder => {
            let cap = w.min(h) / boxscape_core::geom::num::CYLINDER_CAP_DIV;
            let top = y + cap;
            let bottom = bottom - cap;

            writeln!(out, r#"<path d="M{x} {top} A{rx} {cap} 0 0 1 {right} {top} V{bottom} A{rx} {cap} 0 0 1 {x} {bottom} Z M{x} {top} A{rx} {cap} 0 0 0 {right} {top}"/>"#)
        }
    }.unwrap();
    out.push_str("</g>\n");
}

fn stroke(style: &Style) -> String {
    let colour = paint(word(style, "stroke", "none"));
    let width = number(style, "stroke.width", 1000);
    let dash = match word(style, "stroke.style", "") {
        "dashed" => " stroke-dasharray=\"6000 4000\"",
        "dotted" => " stroke-dasharray=\"1000 3000\"",
        _ => "",
    };
    format!(r#"stroke="{colour}" stroke-width="{width}"{dash}"#)
}

fn text(out: &mut String, t: &TextBox, style: &Style) {
    let size = number(style, "font.size", 14000);
    let family = if t.font.starts_with("mono") {
        "monospace"
    } else {
        "sans-serif"
    };
    let weight = if word(style, "font.weight", "") == "bold" {
        700
    } else {
        number(style, "font.weight", 400000) / 1000
    };
    let ink = paint(word(style, "text.colour", "#111111"));
    for line in &t.lines {
        let x = t.at.x.thousandths() + line.x.thousandths();
        let y = t.at.y.thousandths() + line.y.thousandths() + size;
        writeln!(out, r#"<text x="{x}" y="{y}" font-family="{family}" font-size="{size}" font-weight="{weight}" fill="{ink}" textLength="{}" lengthAdjust="spacingAndGlyphs">{}</text>"#,
            line.width.thousandths(), escape(&line.text)
        ).unwrap();
    }
}

fn point(p: Point) -> String {
    format!("{} {}", p.x.thousandths(), p.y.thousandths())
}

fn marker(out: &mut String, m: &MarkerOutline, ink: &str) {
    let colour = |f: &MarkerFill| if *f == MarkerFill::Line { ink } else { "none" };
    let vertices = |pts: &[Point]| pts.iter().copied().map(point).collect::<Vec<_>>().join(" ");
    for part in &m.parts {
        match part {
            MarkerPart::Circle {
                centre,
                radius,
                fill,
            } => writeln!(
                out,
                r#"<circle cx="{}" cy="{}" r="{}" fill="{}"/>"#,
                centre.x.thousandths(),
                centre.y.thousandths(),
                radius.thousandths(),
                colour(fill)
            ),
            MarkerPart::Polygon { points, fill, join } => writeln!(
                out,
                r#"<polygon points="{}" fill="{}" stroke-linejoin="{}"/>"#,
                vertices(points),
                colour(fill),
                if join.is_some() { "round" } else { "miter" }
            ),
            MarkerPart::Polyline { points } => {
                writeln!(out, r#"<polyline points="{}"/>"#, vertices(points))
            }
        }
        .unwrap();
    }
}

fn jumps(path: &mut String, hops: &[Hop], s: Segment) {
    let horizontal = s.from.y == s.to.y;
    let reversed = if horizontal {
        s.from.x > s.to.x
    } else {
        s.from.y > s.to.y
    };
    for index in 0..hops.len() {
        let h = &hops[if reversed {
            hops.len() - 1 - index
        } else {
            index
        }];
        let (a, b) = if reversed {
            (h.to, h.from)
        } else {
            (h.from, h.to)
        };
        let (a, b) = (a.thousandths(), b.thousandths());
        let p = |v, offset: i64| {
            if horizontal {
                format!("{v} {}", s.from.y.thousandths() - offset)
            } else {
                format!("{} {v}", s.from.x.thousandths() + offset)
            }
        };
        let height = h.size.thousandths() / 2;
        write!(path, " L{}", p(a, 0)).unwrap();
        match h.shape.as_str() {
            "gap" => write!(path, " M{}", p(b, 0)),
            "square" => write!(path, " L{} L{} L{}", p(a, height), p(b, height), p(b, 0)),
            _ => write!(path, " Q{} {}", p((a + b) / 2, height * 2), p(b, 0)),
        }
        .unwrap();
    }
}

fn connector(
    out: &mut String,
    c: &ConnectorGeometry,
    g: &ResolvedGeometry,
    style: &Style,
    bg: &str,
) {
    // Only paths and their derived bends/hops are owner-local. Markers and labels are absolute.
    let (x, y) = if c.owner == "root" {
        (0, 0)
    } else {
        let r = g.elements[&c.owner].content;
        (r.x.thousandths(), r.y.thousandths())
    };
    let local = |p: Point| format!("{} {}", p.x.thousandths() - x, p.y.thousandths() - y);
    let start = |p| {
        c.markers
            .start
            .as_ref()
            .map_or_else(|| point(p), |m| local(m.base))
    };
    let end = |p| {
        c.markers
            .end
            .as_ref()
            .map_or_else(|| point(p), |m| local(m.base))
    };
    let mut path = String::new();
    if let Some(cv) = c.curve {
        write!(
            path,
            "M{} C{} {} {}",
            start(cv.p0),
            point(cv.p1),
            point(cv.p2),
            end(cv.p3)
        )
        .unwrap();
    } else if let Some(first) = c.path.first() {
        write!(path, "M{}", start(first.from)).unwrap();
        // Both lists are ordered by path index.
        let mut remaining = c.hops.as_slice();
        let mut corners = c.corners.iter().peekable();
        for (i, s) in c.path.iter().enumerate() {
            let count = remaining.iter().take_while(|h| h.segment == i).count();
            let (here, rest) = remaining.split_at(count);
            remaining = rest;
            jumps(&mut path, here, *s);
            if let Some(b) = corners.next_if(|b| b.bend == i + 1) {
                write!(
                    path,
                    " L{} Q{} {}",
                    point(b.from),
                    point(b.control),
                    point(b.to)
                )
                .unwrap();
            } else {
                write!(
                    path,
                    " L{}",
                    if i + 1 == c.path.len() {
                        end(s.to)
                    } else {
                        point(s.to)
                    }
                )
                .unwrap();
            }
        }
    }
    writeln!(
        out,
        r#"<g fill="none" {}><path transform="translate({x} {y})" d="{path}"/>"#,
        stroke(style)
    )
    .unwrap();
    for m in c.markers.start.iter().chain(&c.markers.end) {
        marker(out, m, paint(word(style, "stroke", "none")));
    }
    out.push_str("</g>\n");
    for label in &c.labels {
        let r = label.r#box;
        let ink = paint(word(style, "text.colour", "#111111"));
        let size = number(style, "font.size", 14000);
        writeln!(out, r#"<rect {} fill="{bg}"/><text x="{}" y="{}" fill="{ink}" font-size="{size}" font-family="sans-serif">{}</text>"#,
            rect(r), r.x.thousandths(), r.y.thousandths() + size, escape(&label.text)
        ).unwrap();
    }
}

pub fn render(l: &Loaded, g: &ResolvedGeometry) -> String {
    let doc = l.diagram.as_ref().unwrap();
    let r = g.canvas;
    let [x, y, w, h] = [r.x, r.y, r.w, r.h].map(Num::thousandths);
    let bg = doc
        .canvas
        .as_ref()
        .and_then(|c| c.background.as_deref())
        .unwrap_or("$colour.canvas");
    let bg = paint(
        match bg
            .strip_prefix('$')
            .and_then(|key| l.themes.tokens.get(key))
        {
            Some(Scalar::Text(v)) => v,
            _ => bg,
        },
    );
    let mut out = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="{x} {y} {w} {h}">
<title>{}</title>
<rect {} fill="{bg}"/>
"#,
        r.w,
        r.h,
        escape(doc.title.as_deref().unwrap_or("")),
        rect(r)
    );
    let mut elements = doc.walk_elements();
    elements.sort_by_key(|e| (e.ancestors.len(), e.element.z));
    for e in &elements {
        let Some(id) = e.id else { continue };
        let geo = &g.elements[id.as_str()];
        let style = effective_style(l, id);
        let opacity = Num::from_thousandths(number(&style, "opacity", 1000));
        writeln!(out, r#"<g opacity="{opacity}">"#).unwrap();
        let mut clips = 0;
        for ancestor in &e.ancestors {
            if let Body::Container(container) = &ancestor.body
                && container.clip
            {
                let parent = elements
                    .iter()
                    .find(|f| std::ptr::eq(f.element, *ancestor))
                    .unwrap()
                    .id
                    .unwrap();
                writeln!(out, r#"<g clip-path="url(#clip-{parent})">"#).unwrap();
                clips += 1;
            }
        }
        if geo.clipped {
            writeln!(
                out,
                r#"<clipPath id="clip-{id}"><rect {}/></clipPath>"#,
                rect(geo.content)
            )
            .unwrap();
        }
        match e.element.body {
            Body::Box { shape: s, .. } => shape(&mut out, geo.abs, s, &style),
            Body::Container(_) => shape(&mut out, geo.abs, Shape::Rectangle, &style),
            Body::Text { .. } => {}
        }
        for t in geo
            .text
            .iter()
            .chain(geo.slots.values().filter_map(|s| s.text.as_ref()))
        {
            text(&mut out, t, &style);
        }
        out.push_str(&"</g>".repeat(clips + 1));
        out.push('\n');
    }
    for id in doc.connectors.keys() {
        connector(
            &mut out,
            &g.connectors[id.as_str()],
            g,
            &effective_connector_style(l, id).unwrap(),
            bg,
        );
    }
    out.push_str("</svg>\n");
    out
}
#[test]
fn hostile_text_is_inert() {
    let doc = r#"boxscape: "0.1"
elements:
  x:
    type: text
    text: "</text><script>alert(1)</script>&"
"#;
    let l = boxscape_core::load(
        doc.as_bytes(),
        &Default::default(),
        &boxscape_core::resolver::InMemoryResolver::new(),
    );
    let g = boxscape_core::geom::resolve(&l, &Default::default())
        .geometry
        .unwrap();
    let svg = render(&l, &g);
    assert!(svg.contains("&lt;/text&gt;&lt;script&gt;alert(1)&lt;/script&gt;&amp;"));
    assert!(!svg.contains("<script"));
}
