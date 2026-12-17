//! Structural checks on element values (`schema.bad_value`).

use crate::diag::{Diagnostic, code};
use crate::value::Value;

use super::Cx;

/// Checks sizes are non-negative and that `min-size` does not exceed `max-size` on any axis.
pub fn check(cx: &mut Cx<'_>) {
    for f in cx.diagram.walk_elements() {
        let el = f.element;
        if cx.spend(1) {
            return;
        }
        for (name, pair) in [
            ("size", &el.size),
            ("min-size", &el.min_size),
            ("max-size", &el.max_size),
        ] {
            let Some(pair) = pair else { continue };
            for (axis, v) in pair.iter().enumerate() {
                if matches!(v, Value::Fixed(n) | Value::Percent(n) if n.thousandths() < 0) {
                    let d = Diagnostic::coded(
                        code::SCHEMA_BAD_VALUE,
                        format!("'{name}' cannot be negative."),
                    )
                    .with_hint("Use a size of at least 0.")
                    .at(cx
                        .spans
                        .location(&format!("{}.{name}.{axis}", f.path), false));
                    cx.diags.push(d);
                }
            }
        }
        if let Some(crate::value::Length::Fixed(n)) = &el.max_width {
            if n.thousandths() <= 0 {
                let d = Diagnostic::coded(
                    code::SCHEMA_BAD_VALUE,
                    "'max-width' must be greater than 0.".to_string(),
                )
                .with_hint(
                    "Use a positive width, or remove 'max-width' to let the text stay on one line.",
                )
                .at(cx.spans.location(&format!("{}.max-width", f.path), false));
                cx.diags.push(d);
            }
        }
        if let (Some(min), Some(max)) = (&el.min_size, &el.max_size) {
            for axis in 0..2 {
                if let (Some(Value::Fixed(a)), Some(Value::Fixed(b))) =
                    (min.get(axis), max.get(axis))
                {
                    if a > b {
                        let d = Diagnostic::coded(
                            code::SCHEMA_BAD_VALUE,
                            format!(
                                "'min-size' ({a}) is larger than 'max-size' ({b}) on the {} axis.",
                                if axis == 0 { "x" } else { "y" }
                            ),
                        )
                        .with_hint("Make min-size no larger than max-size.")
                        .at(cx
                            .spans
                            .location(&format!("{}.min-size.{axis}", f.path), false))
                        .related(
                            cx.spans
                                .location(&format!("{}.max-size.{axis}", f.path), false),
                        );
                        cx.diags.push(d);
                    }
                }
            }
        }
    }
}
