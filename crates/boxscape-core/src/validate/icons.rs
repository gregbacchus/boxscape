//! Icon names (feature 010).

use super::Cx;
use crate::diag::{Diagnostic, code};
use crate::icons::BRAND;

/// Every `icon:` must name an icon of a library.
pub fn check(cx: &mut Cx<'_>) {
    for f in cx.diagram.walk_elements() {
        for (key, icon) in f.element.body.icons() {
            if cx.spend(1) {
                return;
            }
            let branded = icon.split_once(':').is_some_and(|(l, _)| l == BRAND);
            let (code, message, hint) = if branded && cx.brand.is_none() {
                (
                    code::ICON_PACK_NOT_INSTALLED,
                    format!("'{icon}' is a brand icon and the brand icons are not installed."),
                    "Run `boxscape icons install brands` (MCP: install_brand_icons).".to_string(),
                )
            } else {
                if crate::icons::exists(icon, cx.brand) {
                    continue;
                }
                let suggestions = cx
                    .may_suggest()
                    .then(|| crate::icons::find_in(icon, cx.brand).err())
                    .flatten()
                    .map_or_else(Vec::new, |u| u.suggestions);
                let hint = if suggestions.is_empty() {
                    "Write library:name, with library ai, aws, azure, brand, file, gcp, k8s or lucide."
                    .to_string()
                } else {
                    format!("Did you mean {}?", suggestions.join(", "))
                };
                (
                    code::REF_UNKNOWN_ICON,
                    format!("No icon is called '{icon}'."),
                    hint,
                )
            };
            cx.diags.push(
                Diagnostic::coded(code, message)
                    .with_hint(hint)
                    .at(cx.spans.location(&format!("{}.{key}", f.path), false)),
            );
        }
    }
}
