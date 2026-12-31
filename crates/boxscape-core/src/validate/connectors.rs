//! Connector validity: attachments (targets, slots, anchors, fractions), route data, coincident points
//! (FR-022 to FR-025b, FR-027, FR-030j).

use std::collections::BTreeMap;

use crate::diag::{Diagnostic, code, nearest};
use crate::model::attachment::{Anchor, Attachment, Target};
use crate::model::connector::{Connector, RouteStyle};
use crate::model::element::Found;
use crate::model::id::Id;
use crate::value::Ref;

use super::Cx;

/// Segments a default elbow route can have between two points.
const SEGMENTS_PER_LEG: usize = 5;

/// Where an attachment point was first seen: the spelling, the connector, and the end.
type Seen = BTreeMap<(Id, String, (i64, i64)), (String, Id, &'static str)>;

/// Checks every connector.
pub fn check(cx: &mut Cx<'_>) {
    let found = cx.diagram.walk_elements();
    let by_id: BTreeMap<&Id, &Found<'_>> = found
        .iter()
        .filter_map(|f| f.id.map(|id| (id, f)))
        .collect();
    // (element, path, point) -> (spelling, connector, end) of the first attachment seen.
    let mut points: Seen = BTreeMap::new();
    for (cid, conn) in &cx.diagram.connectors {
        if cx.spend(1) {
            return;
        }
        for (end, r) in [("from", &conn.from), ("to", &conn.to)] {
            let path = format!("connectors.{cid}.{end}");
            let Some(f) = by_id.get(&r.id) else { continue };
            let Some(att) = attachment(cx, r, &path) else {
                continue;
            };
            if !check_attachment(cx, f, &att, &path) {
                continue;
            }
            note_point(cx, &mut points, cid, end, &att, r);
        }
        route(cx, cid, conn);
        cardinality(cx, cid, conn);
    }
}

fn cardinality(cx: &mut Cx<'_>, cid: &Id, conn: &Connector) {
    let (Some(card), Some(ends)) = (&conn.cardinality, &conn.ends) else {
        return;
    };
    for (end, both) in [
        ("from", card.from.is_some() && ends.from.is_some()),
        ("to", card.to.is_some() && ends.to.is_some()),
    ] {
        if both {
            cx.diags.push(
                Diagnostic::coded(
                    code::ERD_BAD_CARDINALITY,
                    format!("Connector '{cid}' has both ends.{end} and cardinality.{end}."),
                )
                .with_hint("Cardinality sets the end marker; remove one of the two.")
                .at(cx
                    .spans
                    .location(&format!("connectors.{cid}.ends.{end}"), false)),
            );
        }
    }
}

pub(super) fn attachment(cx: &mut Cx<'_>, r: &Ref, path: &str) -> Option<Attachment> {
    match Attachment::from_ref(r) {
        Ok(a) => Some(a),
        Err(d) => {
            cx.diags.push(d.at(cx.spans.location(path, false)));
            None
        }
    }
}

fn names(list: &[Anchor]) -> Vec<&'static str> {
    list.iter().map(|a| a.as_str()).collect()
}

/// Returns true when the attachment is fully valid (so later checks may rely on it).
pub(super) fn check_attachment(
    cx: &mut Cx<'_>,
    f: &Found<'_>,
    att: &Attachment,
    path: &str,
) -> bool {
    let el = f.element;
    let anchors = match &att.target {
        Target::Element => Anchor::for_element(el),
        // `id.name`, where `name` is an anchor the art declares.
        Target::Slot(name) if matches!(&el.body, crate::model::element::Body::Svg(s) if s.anchors.keys().any(|a| a.as_str() == name)) =>
        {
            if att.anchor.is_none() && att.fraction.is_none() {
                return true;
            }
            Vec::new()
        }
        Target::Slot(slot) => {
            let slots: &[&str] = el.container().map_or(&[], |c| c.kind.slots());
            if !slots.contains(&slot.as_str()) {
                bad_slot_or_anchor(cx, f, att, slot, slots, path);
                return false;
            }
            Anchor::rectangle()
        }
        Target::Row(row) => {
            if !check_row(cx, f, att, row, None, path) {
                return false;
            }
            vec![Anchor::Left, Anchor::Right, Anchor::Center]
        }
        Target::Cell(row, column) => {
            if !check_row(cx, f, att, row, Some(column), path) {
                return false;
            }
            Anchor::rectangle()
        }
    };
    let mut ok = true;
    if let Some(a) = att.anchor {
        if !anchors.contains(&a) {
            let hint = format!("Valid anchors here: {}.", names(&anchors).join(", "));
            cx.diags.push(
                Diagnostic::coded(
                    code::REF_UNKNOWN_ANCHOR,
                    format!(
                        "'{}' is not an anchor of '{}' ({}).",
                        a.as_str(),
                        att.id,
                        describe(f)
                    ),
                )
                .with_hint(hint)
                .at(cx.spans.location(path, false)),
            );
            ok = false;
        }
    }
    ok && check_fraction(cx, att, path)
}

/// True when `row` (and `column`, for a cell) exists on the table or entity.
fn check_row(
    cx: &mut Cx<'_>,
    f: &Found<'_>,
    att: &Attachment,
    row: &str,
    column: Option<&str>,
    path: &str,
) -> bool {
    use crate::model::element::Body;
    let (rows, columns): (Vec<&str>, Vec<&str>) = match &f.element.body {
        Body::Table(t) => (
            t.rows.keys().map(Id::as_str).collect(),
            t.columns.keys().map(Id::as_str).collect(),
        ),
        Body::Entity(e) => (
            e.columns.keys().map(Id::as_str).collect(),
            crate::model::table::ENTITY_CELLS.to_vec(),
        ),
        _ => (Vec::new(), Vec::new()),
    };
    let problem = if rows.contains(&row) {
        column
            .filter(|c| !columns.contains(c))
            .map(|c| ("column", c, &columns))
    } else {
        Some(("row", row, &rows))
    };
    let Some((what, name, known)) = problem else {
        return true;
    };
    let hint = nearest(known.iter().copied(), name).map_or_else(
        || {
            if known.is_empty() {
                "Only table and entity elements have rows and cells.".to_string()
            } else {
                format!("Known {what}s: {}.", known.join(", "))
            }
        },
        |n| format!("Did you mean '{n}'?"),
    );
    cx.diags.push(
        Diagnostic::coded(
            code::REF_UNKNOWN_ROW,
            format!("'{}' has no {what} '{name}'.", att.id),
        )
        .with_hint(hint)
        .at(cx.spans.location(path, false)),
    );
    false
}

fn describe(f: &Found<'_>) -> String {
    use crate::model::element::Body;
    match &f.element.body {
        Body::Box { shape, .. } => shape.as_str().to_string(),
        Body::Text { .. } => "text".to_string(),
        Body::Icon { .. } => "icon".to_string(),
        Body::Svg(_) => "svg".to_string(),
        Body::Container(_) => "container".to_string(),
        Body::Table(_) => "table".to_string(),
        Body::Entity(_) => "entity".to_string(),
        Body::Sequence(_) => "sequence".to_string(),
    }
}

fn bad_slot_or_anchor(
    cx: &mut Cx<'_>,
    f: &Found<'_>,
    att: &Attachment,
    slot: &str,
    slots: &[&str],
    path: &str,
) {
    let anchors = Anchor::for_element(f.element);
    let loc = cx.spans.location(path, false);
    if let Some(n) = nearest(slots.iter().copied(), slot) {
        cx.diags.push(
            Diagnostic::coded(
                code::REF_UNKNOWN_SLOT,
                format!("'{}' has no slot '{slot}'.", att.id),
            )
            .with_hint(format!("Did you mean '{n}'?"))
            .at(loc),
        );
    } else if let Some(n) = nearest(names(&anchors), slot) {
        cx.diags.push(
            Diagnostic::coded(
                code::REF_UNKNOWN_ANCHOR,
                format!(
                    "'{slot}' is not an anchor of '{}' ({}).",
                    att.id,
                    describe(f)
                ),
            )
            .with_hint(format!("Did you mean '{n}'?"))
            .at(loc),
        );
    } else if slots.is_empty() {
        cx.diags.push(
            Diagnostic::coded(
                code::REF_UNKNOWN_ANCHOR,
                format!(
                    "'{slot}' is not an anchor of '{}' ({}).",
                    att.id,
                    describe(f)
                ),
            )
            .with_hint(format!(
                "Valid anchors here: {}.",
                names(&anchors).join(", ")
            ))
            .at(loc),
        );
    } else {
        cx.diags.push(
            Diagnostic::coded(
                code::REF_UNKNOWN_SLOT,
                format!("'{}' has no slot '{slot}'.", att.id),
            )
            .with_hint(format!("'{}' has the slots: {}.", att.id, slots.join(", ")))
            .at(loc),
        );
    }
}

fn check_fraction(cx: &mut Cx<'_>, att: &Attachment, path: &str) -> bool {
    let Some(frac) = att.fraction else {
        return true;
    };
    let loc = cx.spans.location(path, false);
    let (max, what) = match att.anchor {
        Some(a) if a.is_side() => (1000, "a fraction from 0 to 1"),
        Some(Anchor::Ellipse) => (360_000, "an angle from 0 to 360 degrees"),
        _ => {
            cx.diags.push(
                Diagnostic::coded(
                    code::SCHEMA_BAD_VALUE,
                    format!("'@{frac}' needs a side anchor or 'ellipse'."),
                )
                .with_hint("Write top@0.3 (a side and a fraction) or ellipse@45 (an angle), or drop the '@' part.")
                .at(loc),
            );
            return false;
        }
    };
    if (0..=max).contains(&frac.thousandths()) {
        return true;
    }
    cx.diags.push(
        Diagnostic::coded(
            code::ANCHOR_FRACTION_RANGE,
            format!("'@{frac}' is out of range."),
        )
        .with_hint(format!("Use {what}."))
        .at(loc),
    );
    false
}

fn note_point(
    cx: &mut Cx<'_>,
    points: &mut Seen,
    cid: &Id,
    end: &'static str,
    att: &Attachment,
    r: &Ref,
) {
    let Some(anchor) = att.anchor else { return };
    let Some(pt) = anchor.box_point(att.fraction) else {
        return;
    };
    let target = match &att.target {
        Target::Slot(s) => s.clone(),
        _ => String::new(),
    };
    let spelling = r.to_string();
    match points.get(&(att.id.clone(), target.clone(), pt)) {
        Some((first, other, other_end)) if other != cid && *first != spelling => {
            let d = Diagnostic::warning(
                code::ANCHOR_COINCIDENT,
                format!("'{spelling}' is the same point as '{first}' on connector '{other}'."),
            )
            .with_hint("Use different fractions to spread connectors along a side, or write the attachments identically.")
            .at(cx.spans.location(&format!("connectors.{cid}.{end}"), false))
            .related(cx.spans.location(&format!("connectors.{other}.{other_end}"), false));
            cx.diags.push(d);
        }
        Some(_) => {}
        None => {
            points.insert((att.id.clone(), target, pt), (spelling, cid.clone(), end));
        }
    }
}

fn route(cx: &mut Cx<'_>, cid: &Id, conn: &Connector) {
    let Some(r) = &conn.route else { return };
    if r.segments.is_empty() {
        return;
    }
    let base = format!("connectors.{cid}.route.segments");
    if r.style != RouteStyle::Elbow {
        cx.diags.push(
            Diagnostic::coded(
                code::ROUTE_BAD_SEGMENT,
                format!(
                    "'segments' only applies to elbow routes, not '{}'.",
                    r.style.as_str()
                ),
            )
            .with_hint("Remove 'segments', or use style: elbow.")
            .at(cx.spans.location(&base, true)),
        );
        return;
    }
    let max = SEGMENTS_PER_LEG * (r.via.len() + 1);
    for i in r.segments.keys() {
        if (*i as usize) >= max {
            cx.diags.push(
                Diagnostic::coded(
                    code::ROUTE_BAD_SEGMENT,
                    format!("Segment {i} does not exist; this route has at most {max} segments."),
                )
                .with_hint(format!(
                    "Use an index from 0 to {}; each waypoint adds up to {SEGMENTS_PER_LEG} segments.",
                    max - 1
                ))
                .at(cx.spans.location(&format!("{base}.{i}"), true)),
            );
        }
    }
}
