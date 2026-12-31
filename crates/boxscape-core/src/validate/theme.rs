//! Theme validation (T053): selectors, style vocabulary, unsafe values, tokens, unknown classes (FR-021).

use std::collections::{BTreeMap, BTreeSet};

use crate::diag::{Diagnostic, code, nearest};
use crate::model::container::ContainerKind;
use crate::model::diagram::Diagram;
use crate::model::element::Found;
use crate::model::from_node::SpanTable;
use crate::model::theme::{Rule, Scalar, Style};
use crate::theme::Resolved;
use crate::theme::cascade::Selectors;
use crate::theme::cascade::subject_of;
use crate::theme::style::{check_property, check_slot_property, check_unsafe};
use crate::theme::tokens;

struct Check<'a> {
    spans: &'a SpanTable,
    selectors: &'a mut Selectors,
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
            let hint = tokens::unknown_hint(self.resolved.tokens.keys().map(String::as_str), name);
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

    fn rules(&mut self, base: &str, rules: &[Rule]) {
        for (i, r) in rules.iter().enumerate() {
            let path = format!("{base}.{i}");
            if let Err(d) = self.selectors.compile(&r.select) {
                self.push(d, &format!("{path}.select"), false);
            }
            self.style(&format!("{path}.set"), &r.set);
        }
    }

    fn containers(&mut self, prefix: &str, containers: &BTreeMap<String, BTreeMap<String, Style>>) {
        for (kind, slots) in containers {
            let base = format!("{prefix}.containers.{kind}");
            let Some(k) = ContainerKind::ALL.iter().find(|k| k.as_str() == kind) else {
                let names: Vec<&str> = ContainerKind::ALL.iter().map(|k| k.as_str()).collect();
                let hint = nearest(names.iter().copied(), kind).map_or_else(
                    || format!("Container kinds: {}.", names.join(", ")),
                    |n| format!("Did you mean '{n}'?"),
                );
                self.push(
                    Diagnostic::coded(
                        code::SCHEMA_BAD_ENUM,
                        format!("'{kind}' is not a container kind."),
                    )
                    .with_hint(hint),
                    &base,
                    true,
                );
                continue;
            };
            for (slot, layout) in slots {
                let path = format!("{base}.{slot}");
                if !k.slots().contains(&slot.as_str()) {
                    let hint = if slot == "icon" {
                        "The 'icon' slot is planned for feature 005 (mind maps, icons, SVG)."
                            .to_string()
                    } else {
                        format!(
                            "A '{kind}' container has the slots: {}. A theme cannot add or remove slots.",
                            k.slots().join(", ")
                        )
                    };
                    self.push(
                        Diagnostic::coded(
                            code::THEME_UNKNOWN_SLOT,
                            format!("A '{kind}' container has no slot '{slot}'."),
                        )
                        .with_hint(hint),
                        &path,
                        true,
                    );
                    continue;
                }
                for (name, v) in &layout.0 {
                    let p = format!("{path}.{name}");
                    if let Some(d) = check_unsafe(v) {
                        self.push(d, &p, false);
                    } else if let Err(d) = check_slot_property(name, v) {
                        let key = d.code == code::SCHEMA_UNKNOWN_PROPERTY;
                        self.push(d, &p, key);
                    } else {
                        self.unknown_tokens(v, &p);
                    }
                }
            }
        }
    }

    /// Warns about scoped rules that cannot match anything inside their container.
    fn scope(&mut self, container: &Found<'_>, rules: &[Rule], all: &[Found<'_>]) {
        for (i, r) in rules.iter().enumerate() {
            let Ok(sel) = self.selectors.compile(&r.select) else {
                continue;
            };
            let reachable = all.iter().any(|d| {
                let Some(j) = d
                    .ancestors
                    .iter()
                    .position(|a| std::ptr::eq(*a, container.element))
                else {
                    return false;
                };
                let k = d.ancestors.len();
                let subjects: Vec<_> = d
                    .ancestors
                    .iter()
                    .enumerate()
                    .map(|(n, e)| subject_of(e, n))
                    .collect();
                sel.matches(
                    &subject_of(d.element, k),
                    subjects.get(j..).unwrap_or_default(),
                )
            });
            if !reachable {
                self.push(
                    Diagnostic::warning(
                        code::THEME_NO_EFFECT,
                        format!("The scoped rule '{}' matches nothing inside this container.", r.select),
                    )
                    .with_hint("Scoped styles apply only to elements inside the container; move the rule to 'styles' or fix the selector."),
                    &format!("{}.styles.{i}.select", container.path),
                    false,
                );
            }
        }
    }

    /// Warns about element classes that no rule in any layer selects (`ref.unknown_class`).
    fn unknown_classes(&mut self, diagram: &Diagram, found: &[Found<'_>]) {
        let mut names: BTreeSet<String> = BTreeSet::new();
        let mut collect = |rules: &[Rule]| {
            for r in rules {
                if let Ok(sel) = self.selectors.compile(&r.select) {
                    names.extend(sel.classes().map(str::to_string));
                }
            }
        };
        for t in &self.resolved.themes {
            collect(&t.doc.rules);
        }
        collect(&diagram.styles);
        for f in found {
            if let Some(cn) = f.element.container() {
                collect(&cn.styles);
            }
        }
        let known: BTreeSet<&str> = names.iter().map(String::as_str).collect();
        let used = diagram
            .connectors
            .iter()
            .map(|(id, k)| (format!("connectors.{id}"), &k.class))
            .chain(found.iter().map(|f| (f.path.clone(), &f.element.class)));
        let mut out = Vec::new();
        // As elsewhere, only the first few get a guess: each one reads every class.
        let mut guesses = super::SUGGESTIONS;
        for (path, classes) in used {
            for c in classes {
                if !known.contains(c.as_str()) {
                    let near = (guesses > 0)
                        .then(|| nearest(known.iter().copied(), c))
                        .flatten();
                    guesses = guesses.saturating_sub(1);
                    let hint = near.map_or_else(
                        || format!("Add a rule that selects '.{c}' to a theme or to 'styles', or remove the class."),
                        |n| format!("Did you mean '{n}'?"),
                    );
                    out.push((
                        path.clone(),
                        Diagnostic::warning(
                            code::REF_UNKNOWN_CLASS,
                            format!("No rule selects the class '{c}'."),
                        )
                        .with_hint(hint),
                    ));
                }
            }
        }
        for (path, d) in out {
            self.push(d, &format!("{path}.class"), true);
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

/// Validates every style-bearing part of the diagram and of the resolved themes.
#[must_use]
pub fn check(diagram: &Diagram, resolved: &Resolved, spans: &SpanTable) -> Vec<Diagnostic> {
    check_with(diagram, resolved, spans, &mut Selectors::default())
}

pub(crate) fn check_with(
    diagram: &Diagram,
    resolved: &Resolved,
    spans: &SpanTable,
    selectors: &mut Selectors,
) -> Vec<Diagnostic> {
    let mut c = Check {
        spans,
        selectors,
        resolved,
        diags: Vec::new(),
    };
    for t in &resolved.themes {
        c.token_defs(&format!("{}.tokens", t.prefix), t.doc.tokens.iter());
        c.rules(&format!("{}.rules", t.prefix), &t.doc.rules);
        c.containers(&t.prefix, &t.doc.containers);
    }
    c.token_defs("tokens", diagram.tokens.iter());
    c.rules("styles", &diagram.styles);
    let found = diagram.walk_elements();
    for f in &found {
        if let Some(s) = &f.element.style {
            c.style(&format!("{}.style", f.path), s);
        }
        if let Some(cn) = f.element.container() {
            c.rules(&format!("{}.styles", f.path), &cn.styles);
            c.scope(f, &cn.styles, &found);
        }
    }
    for (id, k) in &diagram.connectors {
        if let Some(s) = &k.style {
            c.style(&format!("connectors.{id}.style"), s);
        }
    }
    c.unknown_classes(diagram, &found);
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
