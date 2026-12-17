//! The cascade (FR-019, FR-020b): layers L1 (themes) < L2 (diagram styles) < L4 (inline style).

use crate::Loaded;
use crate::model::id::Id;
use crate::model::theme::{Rule, Scalar, Style};
use crate::theme::selector::{Selector, Subject};
use crate::theme::tokens;

/// The subject a rule is matched against for an element or connector with these classes.
fn subject(ty: &str, classes: &[String]) -> Subject {
    let mut all = classes.to_vec();
    all.push("depth-0".to_string());
    Subject::from_owned(ty, all)
}

fn apply_layer(
    out: &mut std::collections::BTreeMap<String, Scalar>,
    rules: &[Rule],
    subject: &Subject,
) {
    let mut matched: Vec<(_, usize, &Rule)> = rules
        .iter()
        .enumerate()
        .filter_map(|(i, r)| {
            let sel = Selector::parse(&r.select).ok()?;
            sel.matches(subject, &[]).then(|| (sel.specificity(), i, r))
        })
        .collect();
    matched.sort_by_key(|(spec, i, _)| (*spec, *i));
    for (_, _, r) in matched {
        for (k, v) in &r.set.0 {
            out.insert(k.clone(), v.clone());
        }
    }
}

/// The effective style of the element or connector `id`: every layer applied, tokens resolved.
///
/// Returns an empty style when the diagram is absent or has no such id.
#[must_use]
pub fn effective_style(loaded: &Loaded, id: &Id) -> Style {
    let Some(d) = &loaded.diagram else {
        return Style::default();
    };
    let (ty, classes, inline) = if let Some(e) = d.elements.get(id) {
        (e.type_name(), &e.class, e.style.as_ref())
    } else if let Some(c) = d.connectors.get(id) {
        ("connector", &c.class, c.style.as_ref())
    } else {
        return Style::default();
    };
    let subject = subject(ty, classes);
    let mut out = std::collections::BTreeMap::new();
    apply_layer(&mut out, &loaded.themes.rules, &subject);
    apply_layer(&mut out, &d.styles, &subject);
    if let Some(s) = inline {
        for (k, v) in &s.0 {
            out.insert(k.clone(), v.clone());
        }
    }
    for v in out.values_mut() {
        *v = tokens::substitute(&loaded.themes.tokens, v);
    }
    Style(out)
}
