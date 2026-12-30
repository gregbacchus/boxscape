//! Icon names (feature 010).

use super::Cx;
use crate::diag::{Diagnostic, code};
use crate::model::element::Body;

/// Every `icon:` must name an icon of a library.
pub fn check(cx: &mut Cx<'_>) {
    for f in cx.diagram.walk_elements() {
        let Body::Icon { icon, .. } = &f.element.body else {
            continue;
        };
        if cx.spend(1) {
            return;
        }
        let Err(unknown) = crate::icons::find(icon) else {
            continue;
        };
        let hint = if unknown.suggestions.is_empty() {
            "Write library:name, with library aws, azure, file, gcp, k8s or lucide.".to_string()
        } else {
            format!("Did you mean {}?", unknown.suggestions.join(", "))
        };
        cx.diags.push(
            Diagnostic::coded(
                code::REF_UNKNOWN_ICON,
                format!("No icon is called '{icon}'."),
            )
            .with_hint(hint)
            .at(cx.spans.location(&format!("{}.icon", f.path), false)),
        );
    }
}
