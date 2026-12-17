//! Container validity: slot sets per kind and layout consistency (FR-012, FR-015, FR-015a).

use crate::diag::{Diagnostic, code, nearest};
use crate::model::container::{Container, LayoutMode};

use super::Cx;

/// Checks every container's slots and layout.
pub fn check(cx: &mut Cx<'_>) {
    for f in cx.diagram.walk_elements() {
        if cx.spend(1) {
            return;
        }
        let Some(c) = f.element.container() else {
            continue;
        };
        let allowed = c.kind.slots();
        for name in c.slots.keys() {
            if allowed.contains(&name.as_str()) {
                continue;
            }
            let hint = if name == "icon" {
                "The 'icon' slot is planned for feature 005 (mind maps, icons, SVG).".to_string()
            } else {
                nearest(allowed.iter().copied(), name).map_or_else(
                    || {
                        format!(
                            "A '{}' container has the slots: {}. The body is 'children'.",
                            c.kind.as_str(),
                            allowed.join(", ")
                        )
                    },
                    |n| format!("Did you mean '{n}'?"),
                )
            };
            let d = Diagnostic::coded(
                code::SLOT_UNKNOWN,
                format!("A '{}' container has no slot '{name}'.", c.kind.as_str()),
            )
            .with_hint(hint)
            .at(cx.spans.location(&format!("{}.slots.{name}", f.path), true));
            cx.diags.push(d);
        }
        layout(cx, &f.path, c);
    }
}

fn layout(cx: &mut Cx<'_>, path: &str, c: &Container) {
    let Some(l) = &c.layout else { return };
    let at =
        |cx: &Cx<'_>, p: &str, key: bool| cx.spans.location(&format!("{path}.layout.{p}"), key);
    let bad = |cx: &mut Cx<'_>, prop: &str, msg: String, hint: &str| {
        let loc = at(cx, prop, true);
        cx.diags.push(
            Diagnostic::coded(code::SCHEMA_BAD_VALUE, msg)
                .with_hint(hint)
                .at(loc),
        );
    };
    if l.mode == LayoutMode::Grid {
        match l.columns {
            None => {
                let loc = cx.spans.location(&format!("{path}.layout"), true);
                cx.diags.push(
                    Diagnostic::coded(
                        code::SCHEMA_MISSING_PROPERTY,
                        "A grid layout needs 'columns'.",
                    )
                    .with_hint("Add columns: 2 (or any whole number of at least 1).")
                    .at(loc),
                );
            }
            Some(n) if n < 1 => bad(
                cx,
                "columns",
                format!("'columns' is {n}; a grid needs at least 1."),
                "Use a whole number of at least 1.",
            ),
            Some(_) => {}
        }
    } else if l.columns.is_some() {
        bad(
            cx,
            "columns",
            format!(
                "'columns' only applies to mode: grid, not '{}'.",
                l.mode.as_str()
            ),
            "Remove 'columns', or change the mode to grid.",
        );
    }
    if l.direction.is_some() && !matches!(l.mode, LayoutMode::Stack | LayoutMode::Flow) {
        bad(
            cx,
            "direction",
            format!(
                "'direction' only applies to stack and flow, not '{}'.",
                l.mode.as_str()
            ),
            "Remove 'direction', or change the mode to stack or flow.",
        );
    }
    if l.wrap.is_some() && l.mode != LayoutMode::Stack {
        bad(
            cx,
            "wrap",
            format!(
                "'wrap' only applies to mode: stack, not '{}'.",
                l.mode.as_str()
            ),
            "Remove 'wrap', or use mode: flow, which always wraps.",
        );
    }
}
