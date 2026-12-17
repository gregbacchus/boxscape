//! Draw the exact font releases behind `geom::metrics`, with its advance rules.
use super::{Canvas, Diagnostic, Num, PathBuilder, Style, color, geom, limit, number, px, word};
use geom::{
    result::TextBox,
    text::{Family, Font, advance},
};
use skrifa::{
    FontRef, MetadataProvider,
    instance::{LocationRef, Size},
    outline::OutlinePen,
};

struct Pen {
    path: PathBuilder,
    x: f32,
    baseline: f32,
}
impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.path.move_to(self.x + x, self.baseline - y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.path.line_to(self.x + x, self.baseline - y);
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.path
            .quad_to(self.x + a, self.baseline - b, self.x + x, self.baseline - y);
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.path.cubic_to(
            self.x + a,
            self.baseline - b,
            self.x + c,
            self.baseline - d,
            self.x + x,
            self.baseline - y,
        );
    }
    fn close(&mut self) {
        self.path.close();
    }
}

impl Canvas {
    pub(super) fn text(&mut self, t: &TextBox, s: &Style) -> Result<(), Diagnostic> {
        if t.rotate == 270 {
            // Draw the unturned block at the origin, then map text-space (u, v) to
            // (at.x + v, at.y + width - u): a quarter turn counterclockwise (contracts/swim-lanes.md S1).
            let mut flat = t.clone();
            flat.at = geom::result::Point {
                x: Num::from_thousandths(0),
                y: Num::from_thousandths(0),
            };
            flat.rotate = 0;
            let original = self.transform;
            self.transform = original.pre_concat(tiny_skia::Transform::from_row(
                0.,
                -1.,
                1.,
                0.,
                px(t.at.x),
                px(t.at.y) + px(t.width),
            ));
            let drawn = self.text(&flat, s);
            self.transform = original;
            return drawn;
        }
        let Some(ink) = color(word(s, "text.color", "#1f2937"), number(s, "opacity", 1.)) else {
            return Ok(());
        };
        let font = Font {
            family: if t.font.starts_with("mono") {
                Family::Mono
            } else {
                Family::Sans
            },
            bold: t.font.ends_with("-bold"),
        };
        let data: &[u8] = match (font.family, font.bold) {
            (Family::Sans, false) => include_bytes!("../../fonts/Inter-Regular.ttf"),
            (Family::Sans, true) => include_bytes!("../../fonts/Inter-Bold.ttf"),
            (Family::Mono, false) => include_bytes!("../../fonts/JetBrainsMono-Regular.ttf"),
            (Family::Mono, true) => include_bytes!("../../fonts/JetBrainsMono-Bold.ttf"),
        };
        let face = FontRef::new(data).map_err(|_| limit())?;
        let map = face.charmap();
        let outlines = face.outline_glyphs();
        let size = number(s, "font.size", 14.);
        if size > 4096. {
            return Err(limit());
        }
        let scale = Size::new(size);
        let metrics = face.metrics(scale, LocationRef::default());
        let line_height = px(t.height) / t.lines.len().max(1) as f32;
        let baseline = px(t.at.y) + (line_height + metrics.ascent + metrics.descent) / 2.;
        for line in &t.lines {
            self.spend(line.text.len() as u64 * 512)?;
            let mut pen = Pen {
                path: PathBuilder::new(),
                x: 0.,
                baseline: baseline + px(line.y),
            };
            let mut units = 0u64;
            for ch in line.text.chars() {
                pen.x = px(t.at.x) + px(line.x) + units as f32 * size / 1000.;
                if let Some(glyph) = outlines.get(map.map(ch).unwrap_or_default()) {
                    glyph.draw(scale, &mut pen).map_err(|_| limit())?;
                }
                units += u64::from(advance(font, ch));
            }
            if let Some(path) = pen.path.finish() {
                self.fill(&path, ink);
            }
        }
        Ok(())
    }
}
