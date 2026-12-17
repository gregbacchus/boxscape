//! Theme validation (T053): selectors, style vocabulary, unsafe values, tokens, unknown classes (FR-021).

use std::collections::BTreeSet;

use crate::diag::{Diagnostic, code, nearest};
use crate::model::diagram::Diagram;
use crate::model::from_node::SpanTable;
use crate::model::theme::{Rule, Scalar, Style};
use crate::theme::Resolved;
use crate::theme::selector::Selector;
use crate::theme::style::{check_property, check_unsafe};
use crate::theme::tokens;

struct Check<'a> {
    spans: &'a SpanTable,
    resolved: &'a Resolved,
    diags: Vec<Diagnostic>,
}

impl Check<'_> {
    fn push(&mut self, d: Diagnostic, path: &str, key: bool) {
        let loc = self.spans.location(path, key);
        self.diags.push(d.at(loc));
    }

    fn unknown_tokens(&mut self, value: &Scalar, path: &str) {
        for name in tokens::references(value) {
            if self.resolved.tokens.contains_key(name) {
                continue;
            }
            let hint = nearest(self.resolved.tokens.keys().map(String::as_str), name).map_or_else(
                || "Define the token under 'tokens:', or use one from the theme.".to_string(),
                |n| format!("Did you mean '${n}'?"),
            );
            self.push(
                Diagnostic::coded(code::REF_UNKNOWN_TOKEN, format!("Unknown token '${name}'."))
                    .with_hint(hint),
                path,
                false,
            );
        }
    }

    fn style(&mut self, base: &str, style: &Style) {
        for (k, v) in &style.0 {
            let path = format!("{base}.{k}");
            if let Some(d) = check_unsafe(v) {
                self.push(d, &path, false);
                continue;
            }
            match check_property(k, v) {
                Ok(()) => self.unknown_tokens(v, &path),
                Err(d) => {
                    let key = d.code == code::SCHEMA_UNKNOWN_PROPERTY;
                    self.push(d, &path, key);
                }
            }
        }
    }

    fn rules(&mut self, base: &str, rules: &[Rule], used: Option<&BTreeSet<&str>>) {
        for (i, r) in rules.iter().enumerate() {
            let path = format!("{base}.{i}");
            match Selector::parse(&r.select) {
                Err(d) => self.push(d, &format!("{path}.select"), false),
                Ok(sel) => {
                    if let Some(used) = used {
                        for c in sel.classes() {
                            if !used.contains(c) && !implicit(c) {
                                let hint = nearest(used.iter().copied(), c).map_or_else(
                                    || "No element or connector has this class.".to_string(),
                                    |n| format!("Did you mean '{n}'?"),
                                );
                                self.push(
                                    Diagnostic::warning(
                                        code::REF_UNKNOWN_CLASS,
                                        format!(
                                            "Class '{c}' is not used by any element or connector."
                                        ),
                                    )
                                    .with_hint(hint),
                                    &format!("{path}.select"),
                                    false,
                                );
                            }
                        }
                    }
                }
            }
            self.style(&format!("{path}.set"), &r.set);
        }
    }

    fn token_defs<'t>(&mut self, base: &str, defs: impl Iterator<Item = (&'t String, &'t Scalar)>) {
        for (k, v) in defs {
            let path = format!("{base}.{k}");
            if let Some(d) = check_unsafe(v) {
                self.push(d, &path, false);
                continue;
            }
            if let Err(d) = tokens::check_definition(k, v) {
                let key = d.code == code::SCHEMA_BAD_VALUE;
                self.push(d, &path, key);
                continue;
            }
            self.unknown_tokens(v, &path);
        }
    }
}

fn implicit(c: &str) -> bool {
    c.starts_with("depth-")
        || c.starts_with("kind-")
        || matches!(
            c,
            "side-left" | "side-right" | "card" | "panel" | "lane" | "group"
        )
}

/// Validates every style-bearing part of the diagram and of the resolved themes.
#[must_use]
pub fn check(diagram: &Diagram, resolved: &Resolved, spans: &SpanTable) -> Vec<Diagnostic> {
    let mut c = Check {
        spans,
        resolved,
        diags: Vec::new(),
    };
    for t in &resolved.themes {
        c.token_defs(&format!("{}.tokens", t.prefix), t.doc.tokens.iter());
        c.rules(&format!("{}.rules", t.prefix), &t.doc.rules, None);
    }
    c.token_defs("tokens", diagram.tokens.iter());
    let used: BTreeSet<&str> = diagram
        .elements
        .values()
        .flat_map(|e| e.class.iter())
        .chain(diagram.connectors.values().flat_map(|k| k.class.iter()))
        .map(String::as_str)
        .collect();
    c.rules("styles", &diagram.styles, Some(&used));
    for (id, e) in &diagram.elements {
        if let Some(s) = &e.style {
            c.style(&format!("elements.{id}.style"), s);
        }
    }
    for (id, k) in &diagram.connectors {
        if let Some(s) = &k.style {
            c.style(&format!("connectors.{id}.style"), s);
        }
    }
    let mut reported = BTreeSet::new();
    for name in tokens::cyclic(&resolved.tokens) {
        if reported.contains(&name) {
            continue;
        }
        let mut cur = name.clone();
        let mut members = Vec::new();
        while reported.insert(cur.clone()) {
            members.push(cur.clone());
            match resolved.tokens.get(&cur).and_then(tokens::reference) {
                Some(next) => cur = next.to_string(),
                None => break,
            }
        }
        let origin = resolved
            .token_origin
            .get(&name)
            .cloned()
            .unwrap_or_default();
        c.push(
            Diagnostic::coded(
                code::THEME_TOKEN_CYCLE,
                format!(
                    "Tokens refer to each other in a loop: {}.",
                    members.join(" -> ")
                ),
            )
            .with_hint("Give one of these tokens a literal value."),
            &origin,
            false,
        );
    }
    c.diags
}
