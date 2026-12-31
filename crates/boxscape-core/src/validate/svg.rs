//! Custom SVG objects (feature 010): safety, bounds, size and anchor names.

use super::Cx;
use crate::diag::{Diagnostic, code};
use crate::model::attachment::Anchor;
use crate::model::element::Body;
use crate::model::svg::SvgSource;

/// Every `svg` element must have safe art with bounds, and anchor names of its own.
pub fn check(cx: &mut Cx<'_>) {
    let mut total = 0;
    for f in cx.diagram.walk_elements() {
        let Body::Svg(svg) = &f.element.body else {
            continue;
        };
        for name in svg.anchors.keys() {
            if Anchor::from_name(name.as_str()).is_some() {
                let path = format!("{}.anchors.{name}", f.path);
                cx.diags.push(
                    Diagnostic::coded(
                        code::ANCHOR_NAME_COLLISION,
                        format!("'{name}' is already an anchor of every element."),
                    )
                    .with_hint("Choose another name, such as 'port' or 'output'.")
                    .at(cx.spans.location(&path, true)),
                );
            }
        }
        let location = cx.spans.location(&format!("{}.source", f.path), false);
        let text = match &svg.source {
            SvgSource::Inline(text) => text,
            SvgSource::File(path) => {
                let Some(text) = cx.files.get(path) else {
                    cx.diags.push(
                        Diagnostic::coded(
                            code::REF_UNRESOLVED_EXTERNAL,
                            format!("The SVG '{path}' could not be read."),
                        )
                        .with_hint(
                            "Give a ./ path beside the diagram, to a file of at most 256 KiB, \
                             or use source: inline:. The MCP server reads no files.",
                        )
                        .at(location),
                    );
                    continue;
                };
                text
            }
        };
        total += text.len();
        // Reading art costs work in proportion to its size.
        if cx.spend(u64::try_from(text.len() / 64).unwrap_or(u64::MAX).max(1)) {
            return;
        }
        if let Some(d) = cx.limits.check_svg(text.len()) {
            cx.diags.push(d.at(location));
            continue;
        }
        if total > cx.limits.svg_total_bytes {
            cx.diags.push(
                Diagnostic::coded(code::LIMIT_SVG, "The SVG art of the diagram is over 4 MiB.")
                    .with_hint("Use fewer or simpler drawings.")
                    .at(location),
            );
            return;
        }
        if let Err(refused) = crate::svg::inspect(text) {
            cx.diags.push(
                Diagnostic::coded(refused.code, refused.message)
                    .with_hint(
                        "Use plain shapes and gradients, with a viewBox; convert text to paths.",
                    )
                    .at(location),
            );
        }
    }
}
