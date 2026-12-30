//! Tables and entities: row bands, separators, cell text and badges, over the element's outline.

use crate::diag::Diagnostic;
use crate::geom::layout::TablePaint;
use crate::geom::result::{CellGeometry, Rect, RowGeometry, TableGeometry};
use crate::model::{Scalar, Shape, Style};

use super::{Canvas, color, number, px, word};
use tiny_skia::{Path, PathBuilder};

/// A band of the table: a rectangle whose top or bottom corners follow the table's rounding.
fn band(r: Rect, radius: f32, top: bool, bottom: bool) -> Option<Path> {
    let (x, y, w, h) = (px(r.x), px(r.y), px(r.w), px(r.h));
    if w <= 0. || h <= 0. {
        return None;
    }
    let (right, base) = (x + w, y + h);
    let max = w.min(h) / 2.;
    let t = if top { radius.min(max) } else { 0. };
    let b = if bottom { radius.min(max) } else { 0. };
    let k = 0.447_715_25;
    let mut p = PathBuilder::new();
    p.move_to(x + t, y);
    p.line_to(right - t, y);
    p.cubic_to(right - t * k, y, right, y + t * k, right, y + t);
    p.line_to(right, base - b);
    p.cubic_to(right, base - b * k, right - b * k, base, right - b, base);
    p.line_to(x + b, base);
    p.cubic_to(x + b * k, base, x, base - b * k, x, base - b);
    p.line_to(x, y + t);
    p.cubic_to(x, y + t * k, x + t * k, y, x + t, y);
    p.close();
    p.finish()
}

impl Canvas {
    pub(super) fn table(
        &mut self,
        outline: Rect,
        t: &TableGeometry,
        paint: &TablePaint,
        element: &Style,
    ) -> Result<(), Diagnostic> {
        let radius = number(element, "radius", 0.);
        let mut bands: Vec<(Rect, Option<&Style>)> = Vec::new();
        if let Some(title) = &t.title {
            bands.push((title.r#box, paint.title.as_ref()));
        }
        if let Some(header) = &t.header {
            bands.push((header.r#box, paint.header.as_ref()));
        }
        // Body rows are keyed by id; draw them top to bottom.
        let mut rows: Vec<(&String, &RowGeometry)> = t.rows.iter().collect();
        rows.sort_by_key(|(_, r)| r.r#box.y);
        for (id, row) in &rows {
            bands.push((row.r#box, paint.rows.get(*id)));
        }
        let count = bands.len();
        for (i, (r, style)) in bands.iter().enumerate() {
            let Some(style) = style else { continue };
            self.fill_band(*r, style, radius, i == 0, i + 1 == count)?;
        }
        for (id, row) in &rows {
            for (column, cell) in &row.cells {
                let key = ((*id).clone(), column.clone());
                if let Some(style) = paint.cells.get(&key) {
                    if style.0.contains_key("fill") {
                        self.fill_band(cell.r#box, style, 0., false, false)?;
                    }
                    self.cell(cell, style, paint.badges.get(&key))?;
                }
            }
        }
        for (i, (r, style)) in bands.iter().enumerate().skip(1) {
            let Some(line) = style.filter(|s| s.0.contains_key("stroke")).or_else(|| {
                // A header's separator comes from the row below it.
                bands.get(i + 1).and_then(|(_, s)| *s)
            }) else {
                continue;
            };
            let mut p = PathBuilder::new();
            p.move_to(px(r.x), px(r.y));
            p.line_to(px(r.x) + px(r.w), px(r.y));
            if let Some(p) = p.finish() {
                self.stroke(&p, line, false)?;
            }
        }
        if let (Some(title), Some(style)) = (&t.title, &paint.title) {
            self.cell(title, style, None)?;
        }
        if let Some(header) = &t.header {
            for (column, cell) in &header.cells {
                if let Some(style) = paint.header_cells.get(column) {
                    self.cell(cell, style, None)?;
                }
            }
        }
        // The outline goes on top so bands never cover it.
        if let Some(path) = super::outline(outline, Shape::Rounded, radius) {
            self.stroke(&path, element, false)?;
        }
        Ok(())
    }

    fn fill_band(
        &mut self,
        r: Rect,
        style: &Style,
        radius: f32,
        top: bool,
        bottom: bool,
    ) -> Result<(), Diagnostic> {
        let Some(c) = color(word(style, "fill", "none"), number(style, "opacity", 1.)) else {
            return Ok(());
        };
        if let Some(path) = band(r, radius, top, bottom) {
            self.spend(super::area(r))?;
            self.fill(&path, c);
        }
        Ok(())
    }

    fn cell(
        &mut self,
        cell: &CellGeometry,
        style: &Style,
        badge: Option<&Style>,
    ) -> Result<(), Diagnostic> {
        if let Some(t) = &cell.text {
            self.text(t, style)?;
        }
        if let (Some(b), Some(s)) = (&cell.badge, badge) {
            let mut s = s.clone();
            s.0.entry("radius".to_string())
                .or_insert(Scalar::Number(crate::value::Num::from_thousandths(999_000)));
            self.shape(b.r#box, Shape::Rounded, &s)?;
            self.text(&b.text, &s)?;
        }
        Ok(())
    }
}
