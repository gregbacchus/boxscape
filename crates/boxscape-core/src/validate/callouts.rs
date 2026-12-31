//! Targets, positions and numbers of callouts, markers and the legend (feature 009).

use std::collections::BTreeMap;

use super::Cx;
use super::connectors::{attachment, check_attachment};
use crate::diag::{Diagnostic, code};
use crate::model::attachment::Target;
use crate::model::callout::CalloutTarget;
use crate::model::element::Found;
use crate::model::id::Id;
use crate::value::{Ref, Value};

/// Checks every annotation.
pub fn check(cx: &mut Cx<'_>) {
    let found = cx.diagram.walk_elements();
    let by_id: BTreeMap<&Id, &Found<'_>> = found
        .iter()
        .filter_map(|f| f.id.map(|id| (id, f)))
        .collect();
    for (id, c) in &cx.diagram.callouts {
        if cx.spend(1) {
            return;
        }
        let base = format!("callouts.{id}");
        if let Some(t) = &c.target {
            target(cx, &base, t, &by_id);
        }
        if let Some(at) = &c.at {
            references(cx, &base, at, "at", &by_id);
        }
    }
    for (id, m) in &cx.diagram.markers {
        if cx.spend(1) {
            return;
        }
        target(cx, &format!("markers.{id}"), &m.target, &by_id);
    }
    if let Some(at) = cx.diagram.legend.as_ref().and_then(|l| l.at.as_ref()) {
        references(cx, "legend", at, "at", &by_id);
    }
    numbers(cx);
}

fn target(cx: &mut Cx<'_>, base: &str, t: &CalloutTarget, by_id: &BTreeMap<&Id, &Found<'_>>) {
    let r = match t {
        CalloutTarget::Point(p) => {
            references(cx, base, p, "target", by_id);
            return;
        }
        CalloutTarget::Ref(r) => r,
    };
    let path = format!("{base}.target");
    if cx.diagram.connectors.contains_key(&r.id) {
        let Some(att) = attachment(cx, r, &path) else {
            return;
        };
        let fraction = att.fraction.map_or(0, crate::value::Num::thousandths);
        if att.target != Target::Element || att.anchor.is_some() || !(0..=1000).contains(&fraction)
        {
            cx.diags.push(
                Diagnostic::coded(
                    code::VALUE_BAD_FORM,
                    format!("'{r}' is not a point on connector '{}'.", r.id),
                )
                .with_hint("Write the connector id, or id@fraction from 0 to 1.")
                .at(cx.spans.location(&path, false)),
            );
        }
    } else if let Some(f) = by_id.get(&r.id) {
        if let Some(att) = attachment(cx, r, &path) {
            check_attachment(cx, f, &att, &path);
        }
    } else {
        unknown(cx, base, r, &path, by_id);
    }
}

/// Marker labels: short, carried by one note, and matched between notes and markers.
fn numbers(cx: &mut Cx<'_>) {
    let diagram = cx.diagram;
    let mut notes: BTreeMap<&str, &Id> = BTreeMap::new();
    for (id, c) in &diagram.callouts {
        let Some(label) = c.marker.as_deref() else {
            continue;
        };
        let path = format!("callouts.{id}.marker");
        label_form(cx, label, &path);
        let spotted = c.target.is_some() || diagram.markers.values().any(|m| m.label == label);
        if let Some(first) = notes.get(label) {
            warn(
                cx,
                code::MARKER_DUPLICATE,
                format!("Callouts '{first}' and '{id}' both carry marker '{label}'."),
                "Give each note its own label.",
                &path,
            );
        } else {
            notes.insert(label, id);
        }
        if diagram.legend.is_none() && c.target.is_none() && c.at.is_none() {
            cx.diags.push(
                Diagnostic::coded(
                    code::SCHEMA_MISSING_PROPERTY,
                    format!("Callout '{id}' has nowhere to be drawn."),
                )
                .with_hint("Add 'target:' or 'at:', or add a 'legend:' to list it in.")
                .at(cx.spans.location(&format!("callouts.{id}"), true)),
            );
        } else if !spotted {
            warn(
                cx,
                code::MARKER_UNMATCHED,
                format!("No marker shows where note '{label}' belongs."),
                "Give the callout a 'target:', or add it under 'markers:'.",
                &path,
            );
        }
    }
    for (id, m) in &diagram.markers {
        let path = format!("markers.{id}.label");
        label_form(cx, &m.label, &path);
        if !notes.contains_key(m.label.as_str()) {
            warn(
                cx,
                code::MARKER_UNMATCHED,
                format!("Marker '{id}' has no note labeled '{}'.", m.label),
                "Add 'marker:' with this label to a callout.",
                &path,
            );
        }
    }
}

fn label_form(cx: &mut Cx<'_>, label: &str, path: &str) {
    if !(1..=4).contains(&label.chars().count()) {
        cx.diags.push(
            Diagnostic::coded(code::VALUE_BAD_FORM, "A marker label is 1 to 4 characters.")
                .with_hint("Use a number or a letter.")
                .at(cx.spans.location(path, false)),
        );
    }
}

fn warn(cx: &mut Cx<'_>, code: &str, message: String, hint: &str, path: &str) {
    cx.diags.push(
        Diagnostic::warning(code, message)
            .with_hint(hint)
            .at(cx.spans.location(path, false)),
    );
}

/// The elements a relative coordinate names must exist.
fn references(
    cx: &mut Cx<'_>,
    base: &str,
    pair: &[Value; 2],
    field: &str,
    by_id: &BTreeMap<&Id, &Found<'_>>,
) {
    for v in pair {
        if let Value::Relative { target, .. } = v {
            if !by_id.contains_key(&target.id) {
                unknown(cx, base, target, &format!("{base}.{field}"), by_id);
            }
        }
    }
}

fn unknown(cx: &mut Cx<'_>, base: &str, r: &Ref, path: &str, by_id: &BTreeMap<&Id, &Found<'_>>) {
    if cx.skipped.contains(&r.id) {
        return;
    }
    let hint = cx
        .nearest(by_id.keys().map(|k| k.as_str()), r.id.as_str())
        .map_or_else(
            || "Name an element or a connector.".to_string(),
            |n| format!("Did you mean '{n}'?"),
        );
    cx.diags.push(
        Diagnostic::coded(
            code::REF_UNKNOWN_ELEMENT,
            format!("'{base}' refers to unknown '{}'.", r.id),
        )
        .with_hint(hint)
        .at(cx.spans.location(path, false)),
    );
}
