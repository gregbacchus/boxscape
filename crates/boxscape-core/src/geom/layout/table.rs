//! Table and entity layout (feature 008): one grid for both.
//!
//! A column is fixed, fit (widest cell) or fill (an equal share of the rest); a row is as tall as its
//! tallest cell; the title and header rows stack above the body rows. Elements with no `size` share one
//! width per `width.share` group, and the entities of a group share their columns.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use crate::geom::result::{
    BadgeGeometry, CellGeometry, IconGeometry, Point, RowGeometry, TableGeometry, TextBox,
};
use crate::geom::text;
use crate::model::element::{Body, Element};
use crate::model::table::{ColumnAlign, ColumnWidth, ENTITY_CELLS};
use crate::model::theme::{Scalar, Style};
use crate::value::Num;

use super::{Axis, Engine, LEAD_GAP, Rule, TextSpec, line_side, rdiv};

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

#[derive(Clone)]
struct Cell {
    text: Option<TextSpec>,
    badge: Option<TextSpec>,
    /// Padding: top, right, bottom, left.
    pad: [i64; 4],
    badge_pad: [i64; 4],
}

#[derive(Clone)]
struct Row {
    id: String,
    cells: Vec<Cell>,
}

#[derive(Clone)]
struct Col {
    id: String,
    width: Width,
    min: Option<i64>,
    max: Option<i64>,
    /// When the column gives way to wrapping, lower first; `None` never.
    wrap: Option<i64>,
}

/// A column's width rule with its length resolved.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Width {
    Fit,
    Fill,
    Fixed(i64),
}

/// The column widths shared by the tables and entities of one `width.share` group.
#[derive(Clone, Default)]
pub(super) struct Shared {
    /// Natural and minimum width of the `key`, `name` and `type` columns of entities.
    entity: [[i64; 2]; 3],
    /// The widest natural width of any of them.
    total: i64,
}

/// The measured parts of one table node.
#[derive(Clone)]
pub(super) struct TableSpec {
    title: Option<Cell>,
    /// The icon before the title.
    icon: Option<String>,
    header: Option<Row>,
    cols: Vec<Col>,
    rows: Vec<Row>,
    pub(super) paint: TablePaint,
    entity: bool,
    /// The `width.share` group whose widths it takes; `None` with a `size` or `width.share: none`.
    group: Option<String>,
    /// The width above which columns wrap: `max-width`, else the style's.
    max: Option<i64>,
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

/// What a column gives the text of its cells.
#[derive(Clone, Default)]
struct Look {
    align: Option<ColumnAlign>,
    breaks: String,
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
    align: Option<ColumnAlign>,
    breaks: String,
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
        let style = self.cascade.element(self.loaded, &chain);
        // Entities and tables each match their own kind unless `width.share` says otherwise.
        let group = match style.0.get("width.share") {
            Some(Scalar::Text(t)) => t.clone(),
            _ if matches!(el.body, Body::Entity(_)) => "entities".to_string(),
            _ => "tables".to_string(),
        };
        let max = match (&el.max_width, style.0.get("max-width")) {
            (Some(m), _) => Some(self.length(m).max(0)),
            (None, Some(Scalar::Number(v))) => Some(v.thousandths()),
            _ => None,
        };
        let mut spec = TableSpec {
            title: None,
            icon: el.body.icon().map(str::to_string),
            header: None,
            cols: Vec::new(),
            rows: Vec::new(),
            paint: TablePaint::default(),
            entity: matches!(el.body, Body::Entity(_)),
            group: (el.size.is_none() && group != "none").then_some(group),
            max,
        };
        match &el.body {
            Body::Table(t) => {
                if let Some(title) = &t.title {
                    let (cell, style) = self.cell(&chain, &heading(title, &classes), path);
                    spec.title = Some(cell);
                    spec.paint.title = Some(style);
                }
                let mut aligns = Vec::new();
                for (cid, c) in &t.columns {
                    let (col, align) = self.column(&chain, cid.as_str(), c.width.as_ref(), false);
                    spec.cols.push(col);
                    aligns.push(Look {
                        align: c.align.or(align.align),
                        ..align
                    });
                }
                if t.columns.values().any(|c| !c.header.is_empty()) {
                    let mut cells = Vec::new();
                    for ((cid, c), align) in t.columns.iter().zip(&aligns) {
                        let mut src = heading(&c.header, &classes);
                        src.align = align.align;
                        src.breaks.clone_from(&align.breaks);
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
                    for (cid, align) in t.columns.keys().zip(&aligns) {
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
                            align: align.align,
                            breaks: align.breaks.clone(),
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
                let mut aligns = Vec::new();
                for name in shown.clone() {
                    let (col, align) = self.column(&chain, name, None, true);
                    spec.cols.push(col);
                    aligns.push(align);
                }
                for (rid, a) in &e.columns {
                    let row_style =
                        self.cascade
                            .part(self.loaded, &chain, "row", &a.class, a.style.as_ref());
                    spec.paint.rows.insert(rid.to_string(), row_style);
                    let mut out = Vec::new();
                    for (name, align) in shown.clone().zip(&aligns) {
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
                        // Cells are classed by role and by what the column is, so themes can tell
                        // an entity's types and keys apart.
                        let mut class = a.class.clone();
                        class.push((*name).to_string());
                        class.extend(
                            a.key
                                .iter()
                                .map(|k| k.label().to_ascii_lowercase())
                                .map(|k| if k == "uk" { "unique".to_string() } else { k }),
                        );
                        if a.nullable {
                            class.push("nullable".to_string());
                        }
                        let src = Source {
                            text,
                            badge: None,
                            badge_class: Vec::new(),
                            class,
                            style: a.style.as_ref().map(text_props),
                            part,
                            align: align.align,
                            breaks: align.breaks.clone(),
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

    /// The column `id` with its `::column` style applied, and the alignment that style gives.
    /// `width` is the column's own, which wins over `column.width`.
    fn column(
        &mut self,
        chain: &[&Element],
        id: &str,
        width: Option<&ColumnWidth>,
        entity: bool,
    ) -> (Col, Look) {
        let classes = [id.to_string()];
        let style = self
            .cascade
            .part(self.loaded, chain, "column", &classes, None);
        let number = |key: &str| match style.0.get(key) {
            Some(Scalar::Number(v)) => Some(v.thousandths()),
            _ => None,
        };
        let width = match width {
            Some(ColumnWidth::Fit) => Width::Fit,
            Some(ColumnWidth::Fill) => Width::Fill,
            Some(ColumnWidth::Fixed(l)) => Width::Fixed(self.length(l)),
            None => match style.0.get("column.width") {
                Some(Scalar::Text(t)) if t == "fill" => Width::Fill,
                Some(Scalar::Number(v)) => Width::Fixed(v.thousandths()),
                _ => Width::Fit,
            },
        };
        let wrap = match style.0.get("wrap.priority") {
            Some(Scalar::Number(v)) => Some(v.thousandths()),
            Some(Scalar::Text(t)) if t == "none" => None,
            _ if entity || width == Width::Fill => Some(1000),
            _ => Some(2000),
        };
        let col = Col {
            id: id.to_string(),
            width,
            min: number("min-width"),
            max: number("max-width"),
            wrap,
        };
        let breaks = match style.0.get("wrap.chars") {
            Some(Scalar::Text(t)) => t.clone(),
            _ => String::new(),
        };
        (
            col,
            Look {
                align: align_of(&style),
                breaks,
            },
        )
    }

    /// Styles one cell and prepares its text for measurement.
    fn cell(&mut self, chain: &[&Element], src: &Source<'_>, path: &str) -> (Cell, Style) {
        let style = self
            .cascade
            .part(self.loaded, chain, src.part, &src.class, src.style.as_ref());
        let align = match src.align.or_else(|| align_of(&style)).unwrap_or_default() {
            ColumnAlign::Start => text::Align::Start,
            ColumnAlign::Center => text::Align::Center,
            ColumnAlign::End => text::Align::End,
        };
        let text = (!src.text.is_empty()).then(|| {
            let mut spec = self.text_spec(&style, &src.text, false, path);
            spec.align = align;
            spec.breaks.clone_from(&src.breaks);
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
        text::layout_breaking(
            &t.text,
            t.font,
            Num::from_thousandths(t.size),
            Num::from_thousandths(t.line_height),
            avail.map(|a| Num::from_thousandths(a.max(0))),
            t.align,
            &t.breaks,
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

    /// Gives the entities of a group the same columns: a `key` column when any of them has one.
    pub(super) fn share_columns(&mut self) {
        let keyed: BTreeSet<String> = self
            .nodes
            .iter()
            .filter_map(|n| n.table.as_ref())
            .filter(|t| t.entity && t.cols.iter().any(|c| c.id == ENTITY_CELLS[0]))
            .filter_map(|t| t.group.clone())
            .collect();
        for node in &mut self.nodes {
            let Some(table) = &mut node.table else {
                continue;
            };
            let wanted = table.group.as_ref().is_some_and(|g| keyed.contains(g));
            if !(table.entity && wanted) || table.cols.iter().any(|c| c.id == ENTITY_CELLS[0]) {
                continue;
            }
            let t = Rc::make_mut(table);
            t.cols.insert(
                0,
                Col {
                    id: ENTITY_CELLS[0].to_string(),
                    width: Width::Fit,
                    min: None,
                    max: None,
                    wrap: None,
                },
            );
            for row in &mut t.rows {
                let Some(first) = row.cells.first() else {
                    continue;
                };
                let empty = Cell {
                    text: None,
                    badge: None,
                    pad: first.pad,
                    badge_pad: [0; 4],
                };
                row.cells.insert(0, empty);
                if let Some(style) = t
                    .paint
                    .cells
                    .get(&(row.id.clone(), ENTITY_CELLS[1].to_string()))
                    .cloned()
                {
                    t.paint
                        .cells
                        .insert((row.id.clone(), ENTITY_CELLS[0].to_string()), style);
                }
            }
        }
    }

    /// `[natural, minimum]` width of each column: the widest cell, unwrapped and fully wrapped.
    fn column_widths(&mut self, spec: &TableSpec) -> Vec<[i64; 2]> {
        let mut out = Vec::with_capacity(spec.cols.len());
        for (i, col) in spec.cols.iter().enumerate() {
            if let Width::Fixed(w) = col.width {
                out.push([w, w]);
                continue;
            }
            let mut w = [0, 0];
            for row in spec.header.iter().chain(&spec.rows) {
                if let Some(c) = row.cells.get(i) {
                    w[0] = w[0].max(self.cell_size(c, None)[0]);
                    w[1] = w[1].max(self.cell_size(c, Some(0))[0]);
                }
            }
            if let Some(min) = col.min {
                w[1] = w[1].max(min);
            }
            if let Some(max) = col.max {
                w[0] = w[0].min(max);
            }
            w[0] = w[0].max(w[1]);
            out.push(w);
        }
        out
    }

    fn title_width(&mut self, spec: &TableSpec) -> i64 {
        let lead = Self::title_lead(spec);
        spec.title
            .as_ref()
            .map_or(0, |c| self.cell_size(c, None)[0] + lead)
    }

    /// The room the title's icon takes: a line-high icon and the gap after it.
    fn title_lead(spec: &TableSpec) -> i64 {
        match (&spec.icon, &spec.title) {
            (Some(_), Some(Cell { text: Some(t), .. })) => {
                line_side(t.size, t.line_height) + LEAD_GAP
            }
            _ => 0,
        }
    }

    /// The icon before the title of the table at node `n`.
    pub(super) fn title_icon(&mut self, n: usize) -> Option<IconGeometry> {
        let spec = self.nodes.get(n)?.table.clone()?;
        let lead = Self::title_lead(&spec);
        if lead == 0 {
            return None;
        }
        let at = self.table_geometry(n)?.title.as_ref()?.text.as_ref()?.at;
        let side = lead - LEAD_GAP;
        Some(IconGeometry {
            name: spec.icon.clone()?,
            r#box: Self::rect(at.x.thousandths() - lead, at.y.thousandths(), side, side),
        })
    }

    /// The widths shared by `group`, computed once from its tables and entities.
    fn shared_widths(&mut self, group: &str) -> Rc<Shared> {
        if let Some(s) = self.shared_tables.get(group) {
            return Rc::clone(s);
        }
        let specs: Vec<Rc<TableSpec>> = self
            .nodes
            .iter()
            .filter_map(|n| n.table.clone())
            .filter(|t| t.group.as_deref() == Some(group))
            .collect();
        let mut shared = Shared::default();
        let measured: Vec<_> = specs
            .iter()
            .map(|spec| (spec, self.column_widths(spec)))
            .collect();
        for (spec, widths) in &measured {
            for (col, w) in spec.cols.iter().zip(widths) {
                if let Some(k) = ENTITY_CELLS
                    .iter()
                    .position(|c| spec.entity && *c == col.id)
                {
                    shared.entity[k][0] = shared.entity[k][0].max(w[0]);
                    shared.entity[k][1] = shared.entity[k][1].max(w[1]);
                }
            }
        }
        for (spec, mut widths) in measured {
            share(spec, &mut widths, &shared);
            let sum: i64 = widths.iter().map(|w| w[0]).sum();
            shared.total = shared.total.max(sum).max(self.title_width(spec));
        }
        let shared = Rc::new(shared);
        self.shared_tables
            .insert(group.to_string(), Rc::clone(&shared));
        shared
    }

    /// Column widths and row heights of `spec` in a table `total` wide, or at its natural width.
    fn grid(&mut self, spec: &TableSpec, total: Option<i64>) -> Grid {
        let mut both = self.column_widths(spec);
        let mut natural = self.title_width(spec);
        if let Some(group) = &spec.group {
            let shared = self.shared_widths(group);
            share(spec, &mut both, &shared);
            natural = natural.max(shared.total);
        }
        let mins: Vec<i64> = both.iter().map(|w| w[1]).collect();
        let mut widths: Vec<i64> = both.iter().map(|w| w[0]).collect();
        let sum: i64 = widths.iter().sum();
        let target = total.unwrap_or_else(|| {
            let wide = natural.max(sum);
            spec.max.map_or(wide, |m| wide.min(m))
        });
        let fills: Vec<usize> = (0..spec.cols.len())
            .filter(|&i| spec.cols[i].width == Width::Fill)
            .collect();
        if sum > target {
            squeeze(&mut widths, &mins, &pressure(spec), sum - target);
        } else if total.is_some() && !fills.is_empty() {
            let fixed: i64 = sum - fills.iter().map(|&i| widths[i]).sum::<i64>();
            let count = i64::try_from(fills.len()).unwrap_or(1);
            let left = (target - fixed).max(0);
            for (k, &i) in fills.iter().enumerate() {
                let k = i64::try_from(k).unwrap_or(0);
                widths[i] = left / count + i64::from(k < left % count);
            }
        } else if let Some(last) = widths.last_mut() {
            *last += target - sum;
        }
        let width: i64 = widths.iter().sum();
        let heights = |e: &mut Self, row: &Row| {
            let mut h = 0;
            for (i, c) in row.cells.iter().enumerate() {
                h = h.max(e.cell_size(c, Some(widths[i]))[1]);
            }
            h
        };
        let header = spec.header.as_ref().map_or(0, |r| heights(self, r));
        let rows = spec.rows.iter().map(|r| heights(self, r)).collect();
        let lead = Self::title_lead(spec);
        let title = spec
            .title
            .as_ref()
            .map_or(0, |c| self.cell_size(c, Some(width - lead))[1]);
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
        let lead = Self::title_lead(&spec);
        let title = spec.title.as_ref().map(|c| {
            let mut cell = self.place(c, [x + lead, top, width - lead, g.title]);
            cell.r#box = Self::rect(x, top, width, g.title);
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
        align: None,
        breaks: String::new(),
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

/// Widens the columns of an entity to the shared ones.
fn share(spec: &TableSpec, widths: &mut [[i64; 2]], shared: &Shared) {
    if !spec.entity {
        return;
    }
    for (col, w) in spec.cols.iter().zip(widths) {
        if let Some(k) = ENTITY_CELLS.iter().position(|c| *c == col.id) {
            *w = shared.entity[k];
        }
    }
}

/// The columns that wrap, in tiers that give way in turn: ascending `wrap.priority`. Fixed columns and
/// those with priority `none` never do.
fn pressure(spec: &TableSpec) -> Vec<Vec<usize>> {
    let mut tiers: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for (i, col) in spec.cols.iter().enumerate() {
        if let (Some(p), false) = (col.wrap, matches!(col.width, Width::Fixed(_))) {
            tiers.entry(p).or_default().push(i);
        }
    }
    tiers.into_values().collect()
}

/// The `text.align` of a style.
fn align_of(style: &Style) -> Option<ColumnAlign> {
    match style.0.get("text.align") {
        Some(Scalar::Text(t)) => ColumnAlign::ALL.into_iter().find(|a| a.as_str() == t),
        _ => None,
    }
}

/// Takes `excess` out of the columns of each tier in turn, the widest first, none below its minimum.
fn squeeze(widths: &mut [i64], mins: &[i64], tiers: &[Vec<usize>], mut excess: i64) {
    for tier in tiers {
        if excess <= 0 {
            return;
        }
        let at = |widths: &[i64], i: usize, level: i64| widths[i].min(level).max(mins[i]);
        let saved = |widths: &[i64], level: i64| -> i64 {
            tier.iter()
                .map(|&i| (widths[i] - at(widths, i, level)).max(0))
                .sum()
        };
        // The highest level that still saves enough.
        let (mut lo, mut hi) = (0, tier.iter().map(|&i| widths[i]).max().unwrap_or(0));
        while lo < hi {
            let mid = lo + (hi - lo + 1) / 2;
            if saved(widths, mid) >= excess {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        let got = saved(widths, lo);
        let mut spare = (got - excess).max(0);
        for &i in tier {
            let cut = at(widths, i, lo).min(widths[i]);
            let back = i64::from(spare > 0 && cut == lo && widths[i] > lo);
            spare -= back;
            widths[i] = cut + back;
        }
        excess -= got.min(excess);
    }
}
