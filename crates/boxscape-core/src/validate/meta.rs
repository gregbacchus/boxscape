//! Document metadata: a missing title and a malformed `source` URL (data-model.md `Diagram`).

use crate::diag::{Diagnostic, Severity, code};

use super::Cx;

/// Checks `title` and `source`.
pub fn check(cx: &mut Cx<'_>) {
    let d = cx.diagram;
    // A title that was present but unreadable already has its own diagnostic; do not pile on.
    let missing = match d.title.as_deref() {
        Some(t) => t.trim().is_empty(),
        None => cx.spans.get("title").is_none(),
    };
    if missing {
        let loc = cx.spans.location("title", true);
        cx.diags.push(
            Diagnostic::new(
                code::META_NO_TITLE,
                Severity::Warning,
                "The diagram has no title.",
            )
            .with_hint("Add a 'title:' so the rendered diagram can be named and found.")
            .at(loc),
        );
    }
    if let Some(src) = &d.source
        && let Some(why) = bad_source(src)
    {
        let loc = cx.spans.location("source", false);
        cx.diags.push(
            Diagnostic::error(
                code::META_BAD_SOURCE,
                format!("'source' is not acceptable: {why}."),
            )
            .with_hint("Use an absolute http(s) URL without credentials, e.g. https://example.com/diagram.")
            .at(loc),
        );
    }
}

/// Why `src` is not an absolute http(s) URL without credentials, or `None` when it is fine.
fn bad_source(src: &str) -> Option<&'static str> {
    let Some(rest) = ["https://", "http://"]
        .iter()
        .find_map(|p| src.strip_prefix(p))
    else {
        return Some("it must start with http:// or https://");
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() {
        return Some("it has no host");
    }
    if authority.contains('@') {
        return Some("it contains credentials");
    }
    if src.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Some("it contains whitespace or control characters");
    }
    None
}
