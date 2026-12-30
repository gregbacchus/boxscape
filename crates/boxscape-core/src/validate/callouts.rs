//! Callout targets and positions (feature 009).

use std::collections::BTreeMap;

use super::Cx;
use super::connectors::{attachment, check_attachment};
use crate::diag::{Diagnostic, code, nearest};
use crate::model::attachment::Target;
use crate::model::callout::CalloutTarget;
use crate::model::element::Found;
use crate::model::id::Id;
use crate::value::{Ref, Value};

/// Checks every callout.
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
        match &c.target {
            Some(CalloutTarget::Ref(r)) => {
                let path = format!("callouts.{id}.target");
                if cx.diagram.connectors.contains_key(&r.id) {
                    let Some(att) = attachment(cx, r, &path) else {
                        continue;
                    };
                    let fraction = att.fraction.map_or(0, crate::value::Num::thousandths);
                    if att.target != Target::Element
                        || att.anchor.is_some()
                        || !(0..=1000).contains(&fraction)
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
                    unknown(cx, id, r, &path, &by_id);
                }
            }
            Some(CalloutTarget::Point(p)) => references(cx, id, p, "target", &by_id),
            None => {}
        }
        if let Some(at) = &c.at {
            references(cx, id, at, "at", &by_id);
        }
    }
}

/// The elements a relative coordinate names must exist.
fn references(
    cx: &mut Cx<'_>,
    id: &Id,
    pair: &[Value; 2],
    field: &str,
    by_id: &BTreeMap<&Id, &Found<'_>>,
) {
    for v in pair {
        if let Value::Relative { target, .. } = v {
            if !by_id.contains_key(&target.id) {
                unknown(cx, id, target, &format!("callouts.{id}.{field}"), by_id);
            }
        }
    }
}

fn unknown(cx: &mut Cx<'_>, id: &Id, r: &Ref, path: &str, by_id: &BTreeMap<&Id, &Found<'_>>) {
    if cx.skipped.contains(&r.id) {
        return;
    }
    let hint = nearest(by_id.keys().map(|k| k.as_str()), r.id.as_str()).map_or_else(
        || "Name an element or a connector.".to_string(),
        |n| format!("Did you mean '{n}'?"),
    );
    cx.diags.push(
        Diagnostic::coded(
            code::REF_UNKNOWN_ELEMENT,
            format!("Callout '{id}' refers to unknown '{}'.", r.id),
        )
        .with_hint(hint)
        .at(cx.spans.location(path, false)),
    );
}
