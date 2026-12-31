//! Reference integrity: id uniqueness and connector targets (`id.*`, `ref.*`).

use std::collections::BTreeMap;

use crate::diag::{Diagnostic, code};
use crate::model::id::Id;

use super::Cx;

/// Checks id uniqueness across elements and connectors, and that every connector end names an element.
pub fn check(cx: &mut Cx<'_>) {
    duplicate_ids(cx);
    connector_targets(cx);
}

fn duplicate_ids(cx: &mut Cx<'_>) {
    let mut first: BTreeMap<&Id, String> = BTreeMap::new();
    let found = cx.diagram.walk_elements();
    let defs = found
        .iter()
        .filter_map(|f| f.id.map(|id| (id, f.path.clone())))
        .chain(
            cx.diagram
                .connectors
                .keys()
                .map(|id| (id, format!("connectors.{id}"))),
        )
        .chain(
            cx.diagram
                .callouts
                .keys()
                .map(|id| (id, format!("callouts.{id}"))),
        )
        .chain(
            cx.diagram
                .markers
                .keys()
                .map(|id| (id, format!("markers.{id}"))),
        );
    let mut dups = Vec::new();
    for (id, path) in defs {
        if cx.spend(1) {
            return;
        }
        match first.get(id) {
            Some(prev) => dups.push((id.clone(), path, prev.clone())),
            None => {
                first.insert(id, path);
            }
        }
    }
    for (id, path, prev) in dups {
        let d = Diagnostic::coded(
            code::ID_DUPLICATE,
            format!("The id '{id}' is defined more than once."),
        )
        .with_hint("Ids are unique across the whole diagram; rename one of them.")
        .at(cx.spans.location(&path, true))
        .related(cx.spans.location(&prev, true));
        cx.diags.push(d);
    }
}

fn connector_targets(cx: &mut Cx<'_>) {
    let known: std::collections::BTreeSet<Id> = cx
        .diagram
        .walk_elements()
        .into_iter()
        .filter_map(|f| f.id.cloned())
        .collect();
    for (cid, conn) in &cx.diagram.connectors {
        for (end, r) in [("from", &conn.from), ("to", &conn.to)] {
            if cx.spend(1) {
                return;
            }
            if known.contains(&r.id) || cx.skipped.contains(&r.id) {
                continue;
            }
            let hint = cx
                .nearest(known.iter().map(Id::as_str), r.id.as_str())
                .map_or_else(
                    || "Check that the element is defined under 'elements'.".to_string(),
                    |n| format!("Did you mean '{n}'?"),
                );
            let msg = format!("Connector '{cid}' targets unknown element '{}'.", r.id);
            let d = Diagnostic::coded(code::REF_UNKNOWN_ELEMENT, msg)
                .with_hint(hint)
                .at(cx.spans.location(&format!("connectors.{cid}.{end}"), false));
            cx.diags.push(d);
        }
    }
}
