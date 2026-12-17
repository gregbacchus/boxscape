//! Theme resolution: built-in names and `./` references, ordered `extends`, cycles and depth (FR-020).

use std::collections::{BTreeMap, BTreeSet};

use crate::diag::{Diagnostic, Location, code, nearest};
use crate::limits::{Budget, Limits};
use crate::model::diagram::Diagram;
use crate::model::from_node::{SpanTable, read_theme};
use crate::model::theme::{Rule, Scalar, ThemeDoc};
use crate::resolver::Resolver;
use crate::yaml;

/// The built-in themes: (reference, document text). Immutable per version (FR-020a).
pub const BUILTIN: &[(&str, &str)] = &[
    (
        "boxscape/default@1",
        include_str!("builtin/default.theme.yaml"),
    ),
    (
        "boxscape/compact@1",
        include_str!("builtin/compact.theme.yaml"),
    ),
    (BASE, include_str!("builtin/default-v2.theme.yaml")),
    (
        "boxscape/compact@2",
        include_str!("builtin/compact-v2.theme.yaml"),
    ),
    ("boxscape/vivid@1", include_str!("builtin/vivid.theme.yaml")),
    ("boxscape/night@1", include_str!("builtin/night.theme.yaml")),
];

/// The built-in theme every theme stack starts from (feature 003, FR-002).
pub const BASE: &str = "boxscape/default@2";

/// Removed built-ins and what replaces them.
pub const RETIRED: &[(&str, &str)] = &[
    (
        "boxscape/light@1",
        "Use 'boxscape/default@2' (it is applied automatically).",
    ),
    (
        "boxscape/mono@1",
        "Use 'boxscape/default@2' (it is applied automatically).",
    ),
    (
        "boxscape/dark@1",
        "Use 'boxscape/night@1' to get the dark palette.",
    ),
];

/// One theme document that took part, with the path prefix its diagnostics use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedTheme {
    /// The reference it was loaded by (`boxscape/default@1`, `./acme.theme.yaml`).
    pub reference: String,
    /// Path prefix for diagnostics and spans: `theme[<reference>]`.
    pub prefix: String,
    /// The document.
    pub doc: ThemeDoc,
}

/// Everything the themes contribute: layer L1 rules and the merged token table.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resolved {
    /// Theme documents in application order (extended themes before the themes that extend them).
    pub themes: Vec<LoadedTheme>,
    /// Layer L1 rules, in application order.
    pub rules: Vec<Rule>,
    /// Merged tokens: theme tokens in order, then the diagram's own.
    pub tokens: BTreeMap<String, Scalar>,
    /// Where each final token value was defined (a property path).
    pub token_origin: BTreeMap<String, String>,
}

struct Ctx<'a> {
    resolver: &'a dyn Resolver,
    limits: &'a Limits,
    budget: &'a mut Budget,
    diags: Vec<Diagnostic>,
    spans: SpanTable,
    loaded: Vec<LoadedTheme>,
    done: BTreeSet<String>,
    stack: Vec<String>,
    stopped: bool,
}

fn local_path_ok(r: &str) -> bool {
    r.starts_with("./")
        && !r.contains('\\')
        && !r.split('/').any(|p| p == "..")
        && r.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '/' | '-' | '_'))
}

impl Ctx<'_> {
    fn err(&mut self, d: Diagnostic, at: &Location) {
        self.diags.push(d.at(at.clone()));
    }

    fn include(&mut self, reference: &str, at: &Location, depth: usize) {
        if self.stopped || self.done.contains(reference) {
            return;
        }
        if self.stack.iter().any(|s| s == reference) {
            let chain = self.stack.join(" -> ");
            self.err(
                Diagnostic::coded(
                    code::THEME_CYCLE,
                    format!("Theme '{reference}' extends itself ({chain} -> {reference})."),
                )
                .with_hint("Remove one of the 'extends' entries that closes the loop."),
                at,
            );
            return;
        }
        if let Some(d) = self.limits.check_extends_depth(depth) {
            self.err(d, at);
            return;
        }
        let Some(text) = self.fetch(reference, at) else {
            return;
        };
        if let Some(d) = self.budget.spend(text.len() as u64) {
            self.diags.push(d);
            self.stopped = true;
            return;
        }
        let prefix = format!("theme[{reference}]");
        let parsed = yaml::parse_with(text.as_bytes(), self.limits, self.budget);
        for mut d in parsed.diagnostics {
            let path = d
                .location
                .as_ref()
                .map(|l| l.path.clone())
                .unwrap_or_default();
            if let Some(l) = &mut d.location {
                l.path = if path.is_empty() {
                    prefix.clone()
                } else {
                    format!("{prefix}.{path}")
                };
            }
            self.diags.push(d);
        }
        let (doc, diags, spans) = read_theme(&parsed.node, self.limits, &prefix);
        self.diags.extend(diags);
        self.spans.extend(spans);
        self.stack.push(reference.to_string());
        for (i, ext) in doc.extends.iter().enumerate() {
            let loc = self.spans.location(&format!("{prefix}.extends.{i}"), false);
            self.include(ext, &loc, depth + 1);
        }
        self.stack.pop();
        self.done.insert(reference.to_string());
        self.loaded.push(LoadedTheme {
            reference: reference.to_string(),
            prefix,
            doc,
        });
    }

    fn fetch(&mut self, reference: &str, at: &Location) -> Option<String> {
        if let Some((_, text)) = BUILTIN.iter().find(|(n, _)| *n == reference) {
            return Some((*text).to_string());
        }
        if reference.starts_with("./") {
            if !local_path_ok(reference) {
                self.err(
                    Diagnostic::coded(
                        code::SCHEMA_BAD_VALUE,
                        format!("'{reference}' is not an allowed theme path."),
                    )
                    .with_hint("Use a './'-relative path without '..', backslashes, or unusual characters."),
                    at,
                );
                return None;
            }
            let found = self.resolver.theme(reference);
            if found.is_none() {
                self.err(
                    Diagnostic::coded(
                        code::REF_UNRESOLVED_EXTERNAL,
                        format!("Theme file '{reference}' could not be loaded."),
                    )
                    .with_hint("Check that the file exists next to the diagram, or use a built-in theme such as 'boxscape/default@1'."),
                    at,
                );
            }
            return found;
        }
        if let Some((_, hint)) = RETIRED.iter().find(|(n, _)| *n == reference) {
            self.err(
                Diagnostic::coded(
                    code::REF_RETIRED_THEME,
                    format!("Theme '{reference}' was removed."),
                )
                .with_hint(*hint),
                at,
            );
            return None;
        }
        let hint = nearest(BUILTIN.iter().map(|(n, _)| *n), reference).map_or_else(
            || {
                format!(
                    "Built-in themes: {}. External themes start with './'.",
                    BUILTIN
                        .iter()
                        .map(|(n, _)| *n)
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            },
            |n| format!("Did you mean '{n}'?"),
        );
        self.err(
            Diagnostic::coded(
                code::REF_UNKNOWN_THEME,
                format!("Unknown theme '{reference}'."),
            )
            .with_hint(hint),
            at,
        );
        None
    }
}

/// Resolves the diagram's `theme` list. Returns the merged result, its diagnostics, and the spans
/// of every theme document read (to be merged into the diagram's span table).
#[must_use]
pub fn resolve(
    diagram: &Diagram,
    diagram_spans: &SpanTable,
    resolver: &dyn Resolver,
    limits: &Limits,
    budget: &mut Budget,
) -> (Resolved, Vec<Diagnostic>, SpanTable) {
    let mut cx = Ctx {
        resolver,
        limits,
        budget,
        diags: Vec::new(),
        spans: SpanTable::default(),
        loaded: Vec::new(),
        done: BTreeSet::new(),
        stack: Vec::new(),
        stopped: false,
    };
    let base_at = diagram_spans.location("theme", true);
    // An explicit base version stays first even when listed after an override.
    let base = diagram
        .theme
        .iter()
        .find(|r| matches!(r.as_str(), "boxscape/default@1" | BASE))
        .map_or(BASE, String::as_str);
    cx.include(base, &base_at, 1);
    for (i, r) in diagram.theme.iter().enumerate() {
        let loc = diagram_spans.location(&format!("theme.{i}"), false);
        cx.include(r, &loc, 1);
    }
    let mut out = Resolved::default();
    for t in &cx.loaded {
        for (k, v) in &t.doc.tokens {
            out.tokens.insert(k.clone(), v.clone());
            out.token_origin
                .insert(k.clone(), format!("{}.tokens.{k}", t.prefix));
        }
        out.rules.extend(t.doc.rules.iter().cloned());
    }
    for (k, v) in &diagram.tokens {
        out.tokens.insert(k.clone(), v.clone());
        out.token_origin.insert(k.clone(), format!("tokens.{k}"));
    }
    out.themes = cx.loaded;
    (out, cx.diags, cx.spans)
}
