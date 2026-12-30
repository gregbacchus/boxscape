//! Table and entity layout (feature 008): one grid for both.
//!
//! A column is fixed, fit (widest cell) or fill (an equal share of the rest); a row is as tall as its
//! tallest cell; the title and header rows stack above the body rows.

use std::collections::BTreeMap;
use std::rc::Rc;

use crate::geom::result::{
    BadgeGeometry, CellGeometry, Point, RowGeometry, TableGeometry, TextBox,
};
use crate::geom::text;
use crate::model::element::{Body, Element};
use crate::model::table::{ColumnAlign, ColumnWidth, ENTITY_CELLS};
use crate::model::theme::Style;
use crate::value::Num;

use super::{Axis, Engine, Rule, TextSpec, rdiv};

/// The resolved paint styles of a table, for the renderer.
#[derive(Default, Clone)]
pub(crate) struct TablePaint {
    pub title: Option<Style>,
    pub header: Option<Style>,
    pub header_cells: BTreeMap<String, Style>,
    pub rows: BTreeMap<String, Style>,
    pub cells: BTreeMap<(String, String), Style>,
    pub badges: BTreeMap<(String, String), Style>,
}

struct Cell {
    text: Option<TextSpec>,
    badge: Option<TextSpec>,
    /// Padding: top, right, bottom, left.
    pad: [i64; 4],
    badge_pad: [i64; 4],
}

struct Row {
    id: String,
    cells: Vec<Cell>,
}

struct Col {
    id: String,
    width: ColumnWidth,
}

/// The measured parts of one table node.
pub(super) struct TableSpec {
    title: Option<Cell>,
    header: Option<Row>,
    cols: Vec<Col>,
    rows: Vec<Row>,
    pub(super) paint: TablePaint,
}

/// A laid-out table: column widths and row heights.
struct Grid {
    widths: Vec<i64>,
    title: i64,
    header: i64,
    rows: Vec<i64>,
}

impl Grid {
    fn width(&self) -> i64 {
        self.widths.iter().sum()
    }

    fn height(&self) -> i64 {
        self.title + self.header + self.rows.iter().sum::<i64>()
    }
}

/// One cell before styling: column index, text, badge, classes, inline style.
struct Source<'a> {
    text: String,
    badge: Option<&'a str>,
    /// Classes of the badge: the cell's own, so a highlighted row does not hide its badges.
    badge_class: Vec<String>,
    class: Vec<String>,
    style: Option<Style>,
    /// The part name the cell's style is selected by.
    part: &'static str,
    align: ColumnAlign,
}

impl Engine<'_> {
    /// Styles and measures the cells of the table or entity `el`, the node being built.
    pub(super) fn table_spec(
        &mut self,
        el: &Element,
        id: &str,
        chain: &[&Element],
        path: &str,
    ) -> Option<TableSpec> {
        // The element's own classes color its title and header (`.green::header`).
        let classes = el.class.clone();
        let mut chain: Vec<&Element> = chain.to_vec();
        chain.push(el);
        let mut spec = TableSpec {
            title: None,
            header: None,
            cols: Vec::new(),
            rows: Vec::new(),
            paint: TablePaint::default(),
        };
        match &el.body {
            Body::Table(t) => {
                if let Some(title) = &t.title {
                    let (cell, style) = self.cell(&chain, &heading(title, &classes), path);
                    spec.title = Some(cell);
                    spec.paint.title = Some(style);
                }
                for (cid, c) in &t.columns {
                    spec.cols.push(Col {
                        id: cid.to_string(),
                        width: c.width.clone(),
                    });
                }
                if t.columns.values().any(|c| !c.header.is_empty()) {
                    let mut cells = Vec::new();
                    for (cid, c) in &t.columns {
                        let mut src = heading(&c.header, &classes);
                        src.align = c.align;
                        let (cell, style) = self.cell(&chain, &src, path);
                        spec.paint.header_cells.insert(cid.to_string(), style);
                        cells.push(cell);
                    }
                    spec.paint.header =
                        Some(
                            self.cascade
                                .part(self.loaded, &chain, "header", &classes, None),
                        );
                    spec.header = Some(Row {
                        id: String::new(),
                        cells,
                    });
                }
                for (rid, cells) in &t.rows {
                    let rs = t.row_styles.get(rid);
                    let class = rs.map(|r| r.class.clone()).unwrap_or_default();
                    let inline = rs.and_then(|r| r.style.as_ref());
                    let row_style = self
                        .cascade
                        .part(self.loaded, &chain, "row", &class, inline);
                    spec.paint.rows.insert(rid.to_string(), row_style);
                    let mut out = Vec::new();
                    for (cid, c) in &t.columns {
                        let value = cells.get(cid);
                        let mut classes = class.clone();
                        let mut style = inline.map(text_props);
                        if let Some(v) = value {
                            classes.extend(v.part.class.iter().cloned());
                            if let Some(s) = &v.part.style {
                                style
                                    .get_or_insert_with(Style::default)
                                    .0
                                    .extend(s.0.clone());
                            }
                        }
                        let src = Source {
                            text: value.map(|v| v.part.text.clone()).unwrap_or_default(),
                            badge: value.and_then(|v| v.badge.as_deref()),
                            class: classes,
                            badge_class: value.map(|v| v.part.class.clone()).unwrap_or_default(),
                            style,
                            part: "cell",
                            align: c.align,
                        };
                        let (cell, style) = self.cell(&chain, &src, path);
                        let key = (rid.to_string(), cid.to_string());
                        if cell.badge.is_some() {
                            let badge = self.cascade.part(
                                self.loaded,
                                &chain,
                                "badge",
                                &src.badge_class,
                                None,
                            );
                            spec.paint.badges.insert(key.clone(), badge);
                        }
                        spec.paint.cells.insert(key, style);
                        out.push(cell);
                    }
                    spec.rows.push(Row {
                        id: rid.to_string(),
                        cells: out,
                    });
                }
            }
            Body::Entity(e) => {
                let title = e.title.as_deref().unwrap_or(id);
                let (cell, style) = self.cell(&chain, &heading(title, &classes), path);
                spec.title = Some(cell);
                spec.paint.title = Some(style);
                let keyed = e.columns.values().any(|a| !a.key.is_empty());
                let shown = ENTITY_CELLS.iter().skip(usize::from(!keyed));
                for name in shown.clone() {
                    spec.cols.push(Col {
                        id: (*name).to_string(),
                        width: ColumnWidth::Fit,
                    });
                }
                for (rid, a) in &e.columns {
                    let row_style =
                        self.cascade
                            .part(self.loaded, &chain, "row", &a.class, a.style.as_ref());
                    spec.paint.rows.insert(rid.to_string(), row_style);
                    let mut out = Vec::new();
                    for name in shown.clone() {
                        let (text, part) = match *name {
                            "key" => (
                                a.key
                                    .iter()
                                    .map(|k| k.label())
                                    .collect::<Vec<_>>()
                                    .join(", "),
                                "key",
                            ),
                            "name" => (rid.to_string(), "cell"),
                            _ => {
                                let mark = if a.nullable { "?" } else { "" };
                                (format!("{}{mark}", a.data_type), "cell")
                            }
                        };
                        let src = Source {
                            text,
                            badge: None,
                            badge_class: Vec::new(),
                            class: a.class.clone(),
                            style: a.style.as_ref().map(text_props),
                            part,
                            align: ColumnAlign::Start,
                        };
                        let (cell, style) = self.cell(&chain, &src, path);
                        spec.paint
                            .cells
                            .insert((rid.to_string(), (*name).to_string()), style);
                        out.push(cell);
                    }
                    spec.rows.push(Row {
                        id: rid.to_string(),
                        cells: out,
                    });
                }
            }
            _ => return None,
        }
        Some(spec)
    }

    /// Styles one cell and prepares its text for measurement.
    fn cell(&mut self, chain: &[&Element], src: &Source<'_>, path: &str) -> (Cell, Style) {
        let style = self
            .cascade
            .part(self.loaded, chain, src.part, &src.class, src.style.as_ref());
        let align = match src.align {
            ColumnAlign::Start => text::Align::Start,
            ColumnAlign::Center => text::Align::Center,
            ColumnAlign::End => text::Align::End,
        };
        let text = (!src.text.is_empty()).then(|| {
            let mut spec = self.text_spec(&style, &src.text, false, path);
            spec.align = align;
            spec
        });
        let (badge, badge_pad) = match src.badge {
            Some(b) => {
                let badge_style =
                    self.cascade
                        .part(self.loaded, chain, "badge", &src.badge_class, None);
                let spec = self.text_spec(&badge_style, b, false, path);
                (Some(spec), Self::style_edges(&badge_style, "padding"))
            }
            None => (None, [0; 4]),
        };
        let cell = Cell {
            text,
            badge,
            pad: Self::style_edges(&style, "padding"),
            badge_pad,
        };
        (cell, style)
    }

    fn measure(&mut self, t: &TextSpec, avail: Option<i64>) -> text::TextLayout {
        let _ = self.spend(t.text.chars().count() as u64);
        text::layout(
            &t.text,
            t.font,
            Num::from_thousandths(t.size),
            Num::from_thousandths(t.line_height),
            avail.map(|a| Num::from_thousandths(a.max(0))),
            t.align,
        )
    }

    /// The badge pill `[w, h]` of a cell, zero when it has none.
    fn pill(&mut self, cell: &Cell) -> [i64; 2] {
        let Some(b) = &cell.badge else { return [0, 0] };
        let l = self.measure(b, None);
        let p = cell.badge_pad;
        let h = l.height.thousandths() + p[0] + p[2];
        [(l.width.thousandths() + p[1] + p[3]).max(h), h]
    }

    /// `[w, h]` of a cell wrapped to `column` wide (`None` leaves the text unwrapped).
    fn cell_size(&mut self, cell: &Cell, column: Option<i64>) -> [i64; 2] {
        let p = cell.pad;
        let pill = self.pill(cell);
        let gap = if pill[0] > 0 && cell.text.is_some() {
            p[3]
        } else {
            0
        };
        let avail = column.map(|c| c - p[1] - p[3] - pill[0] - gap);
        let (tw, th) = cell.text.as_ref().map_or((0, 0), |t| {
            let l = self.measure(t, avail);
            (l.width.thousandths(), l.height.thousandths())
        });
        [
            tw + gap + pill[0] + p[1] + p[3],
            th.max(pill[1]) + p[0] + p[2],
        ]
    }

    /// Column widths and row heights of `spec` in a table `total` wide, or at its natural width.
    fn grid(&mut self, spec: &TableSpec, total: Option<i64>) -> Grid {
        let mut widths = Vec::with_capacity(spec.cols.len());
        for (i, col) in spec.cols.iter().enumerate() {
            let w = if let ColumnWidth::Fixed(l) = &col.width {
                self.length(l)
            } else {
                let mut w = 0;
                for row in spec.header.iter().chain(&spec.rows) {
                    if let Some(c) = row.cells.get(i) {
                        w = w.max(self.cell_size(c, None)[0]);
                    }
                }
                w
            };
            widths.push(w);
        }
        let title_w = spec
            .title
            .as_ref()
            .map_or(0, |c| self.cell_size(c, None)[0]);
        let target = total.unwrap_or(title_w);
        let fills: Vec<usize> = spec
            .cols
            .iter()
            .enumerate()
            .filter(|(_, c)| c.width == ColumnWidth::Fill)
            .map(|(i, _)| i)
            .collect();
        let sum: i64 = widths.iter().sum();
        if total.is_some() && !fills.is_empty() {
            let fixed: i64 = sum - fills.iter().map(|&i| widths[i]).sum::<i64>();
            let count = i64::try_from(fills.len()).unwrap_or(1);
            let left = (target - fixed).max(0);
            for (k, &i) in fills.iter().enumerate() {
                let k = i64::try_from(k).unwrap_or(0);
                widths[i] = left / count + i64::from(k < left % count);
            }
        } else if target > sum {
            if let Some(last) = widths.last_mut() {
                *last += target - sum;
            }
        }
        let width: i64 = widths.iter().sum();
        let wrap = |col: &Col, w: i64| {
            matches!(col.width, ColumnWidth::Fixed(_))
                || (total.is_some() && col.width == ColumnWidth::Fill && w > 0)
        };
        let heights = |e: &mut Self, row: &Row| {
            let mut h = 0;
            for (i, c) in row.cells.iter().enumerate() {
                let w = widths[i];
                let avail = wrap(&spec.cols[i], w).then_some(w);
                h = h.max(e.cell_size(c, avail)[1]);
            }
            h
        };
        let header = spec.header.as_ref().map_or(0, |r| heights(self, r));
        let rows = spec.rows.iter().map(|r| heights(self, r)).collect();
        let title = spec
            .title
            .as_ref()
            .map_or(0, |c| self.cell_size(c, Some(width))[1]);
        Grid {
            widths,
            title,
            header,
            rows,
        }
    }

    /// The natural size of table node `n` along `axis`.
    pub(super) fn table_natural(&mut self, n: usize, axis: Axis) -> i64 {
        let Some(spec) = self.nodes[n].table.clone() else {
            return 0;
        };
        let fixed = match self.rule(n, Axis::X) {
            Rule::Fixed(w) => Some(w),
            _ => None,
        };
        let g = self.grid(&spec, fixed);
        match axis {
            Axis::X => g.width(),
            Axis::Y => g.height(),
        }
    }

    /// The table geometry of node `n` at its resolved rectangle, in diagram space.
    pub(super) fn table_geometry(&mut self, n: usize) -> Option<Rc<TableGeometry>> {
        if let Some(t) = self.tables.get(&n) {
            return Some(Rc::clone(t));
        }
        let spec = self.nodes[n].table.clone()?;
        let (x, y) = (self.abs(n, Axis::X), self.abs(n, Axis::Y));
        let (w, h) = (self.size(n, Axis::X), self.size(n, Axis::Y));
        let fixed = matches!(self.rule(n, Axis::X), Rule::Fixed(_)).then_some(w);
        let mut g = self.grid(&spec, fixed);
        // A table made larger than its content gives the extra to its last column and row.
        let spare = (w - g.width()).max(0);
        if let Some(last) = g.widths.last_mut() {
            *last += spare;
        }
        let extra = (h - g.height()).max(0);
        if let Some(last) = g.rows.last_mut() {
            *last += extra;
        }
        let width = g.width();
        let mut top = y;
        let title = spec.title.as_ref().map(|c| {
            let cell = self.place(c, [x, top, width, g.title]);
            top += g.title;
            cell
        });
        let row = |e: &mut Self, r: &Row, height: i64, top: i64| {
            let mut left = x;
            let mut cells = BTreeMap::new();
            for (i, c) in r.cells.iter().enumerate() {
                let cw = g.widths[i];
                cells.insert(spec.cols[i].id.clone(), e.place(c, [left, top, cw, height]));
                left += cw;
            }
            RowGeometry {
                r#box: Self::rect(x, top, width, height),
                cells,
            }
        };
        let header = spec.header.as_ref().map(|r| {
            let out = row(self, r, g.header, top);
            top += g.header;
            out
        });
        let mut rows = BTreeMap::new();
        for (r, &height) in spec.rows.iter().zip(&g.rows) {
            rows.insert(r.id.clone(), row(self, r, height, top));
            top += height;
        }
        let out = Rc::new(TableGeometry {
            title,
            header,
            rows,
        });
        self.tables.insert(n, Rc::clone(&out));
        Some(out)
    }

    /// The text and badge of `cell` inside `[x, y, w, h]`, both vertically centered.
    fn place(&mut self, cell: &Cell, r: [i64; 4]) -> CellGeometry {
        let [x, y, w, h] = r;
        let p = cell.pad;
        let pill = self.pill(cell);
        let gap = if pill[0] > 0 && cell.text.is_some() {
            p[3]
        } else {
            0
        };
        let inner = [x + p[3], y + p[0], w - p[1] - p[3], h - p[0] - p[2]];
        let mut used = 0;
        let text = cell.text.as_ref().map(|t| -> TextBox {
            let l = self.measure(t, Some(inner[2] - pill[0] - gap));
            let (tw, th) = (l.width.thousandths(), l.height.thousandths());
            let free = inner[2] - pill[0] - gap - tw;
            let left = inner[0]
                + match t.align {
                    text::Align::Start => 0,
                    text::Align::Center => rdiv(i128::from(free), 2),
                    text::Align::End => free,
                };
            used = left + tw - inner[0];
            let at = Point {
                x: Num::from_thousandths(left),
                y: Num::from_thousandths(inner[1] + rdiv(i128::from(inner[3] - th), 2)),
            };
            l.into_box(at, t.font, t.substituted)
        });
        let badge = cell.badge.as_ref().map(|b| {
            let l = self.measure(b, None);
            let bx = inner[0] + used + gap;
            let by = inner[1] + rdiv(i128::from(inner[3] - pill[1]), 2);
            let at = Point {
                x: Num::from_thousandths(bx + rdiv(i128::from(pill[0] - l.width.thousandths()), 2)),
                y: Num::from_thousandths(
                    by + rdiv(i128::from(pill[1] - l.height.thousandths()), 2),
                ),
            };
            BadgeGeometry {
                r#box: Self::rect(bx, by, pill[0], pill[1]),
                text: l.into_box(at, b.font, b.substituted),
            }
        });
        CellGeometry {
            r#box: Self::rect(x, y, w, h),
            text,
            badge,
        }
    }
}

fn heading<'a>(text: &str, class: &[String]) -> Source<'a> {
    Source {
        text: text.to_string(),
        badge: None,
        badge_class: Vec::new(),
        class: class.to_vec(),
        style: None,
        part: "header",
        align: ColumnAlign::Start,
    }
}

/// The inline properties of a row that also apply to its cells' text.
fn text_props(s: &Style) -> Style {
    Style(
        s.0.iter()
            .filter(|(k, _)| crate::theme::style::INHERITED.contains(&k.as_str()))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
    )
}
