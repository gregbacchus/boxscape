//! The cascade (FR-019, FR-020b): layers L1 (themes) < L2 (diagram styles) < L3 (container-scoped
//! styles, outermost first) < L4 (inline style), then inheritance and token resolution.

use std::collections::BTreeMap;

use crate::Loaded;
use crate::model::element::Element;
use crate::model::id::Id;
use crate::model::theme::{Rule, Scalar, Style};
use crate::theme::selector::{Selector, Subject};
use crate::theme::style::INHERITED;
use crate::theme::tokens;

/// The subject a rule is matched against for `el` at nesting depth `depth`.
#[must_use]
pub fn subject_of(el: &Element, depth: usize) -> Subject {
    let mut classes = el.class.clone();
    classes.push(format!("depth-{depth}"));
    if let crate::model::element::Body::Box { shape, .. } = &el.body {
        classes.push(format!("shape-{}", shape.as_str()));
    }
    if let Some(c) = el.container() {
        classes.push(c.kind.as_str().to_string());
        classes.push(format!("kind-{}", c.kind.as_str()));
    }
    Subject::from_owned(el.type_name(), classes)
}

fn apply_layer(
    out: &mut BTreeMap<String, Scalar>,
    rules: &[Rule],
    subject: &Subject,
    ancestors: &[Subject],
) {
    let mut matched: Vec<(_, usize, &Rule)> = rules
        .iter()
        .enumerate()
        .filter_map(|(i, r)| {
            let sel = Selector::parse(&r.select).ok()?;
            sel.matches(subject, ancestors)
                .then(|| (sel.specificity(), i, r))
        })
        .collect();
    matched.sort_by_key(|(spec, i, _)| (*spec, *i));
    for (_, _, r) in matched {
        for (k, v) in &r.set.0 {
            out.insert(k.clone(), v.clone());
        }
    }
}

/// Layers L1 to L4 for the element at the end of `chain` (outermost first), without inheritance.
fn own_cascade(
    loaded: &Loaded,
    chain: &[&Element],
    subjects: &[Subject],
) -> BTreeMap<String, Scalar> {
    let mut out = BTreeMap::new();
    let (Some(el), Some(subject)) = (chain.last(), subjects.last()) else {
        return out;
    };
    let k = chain.len() - 1;
    let ancestors = subjects.get(..k).unwrap_or_default();
    apply_layer(&mut out, &loaded.themes.rules, subject, ancestors);
    if let Some(d) = &loaded.diagram {
        apply_layer(&mut out, &d.styles, subject, ancestors);
    }
    for (j, anc) in chain.iter().take(k).enumerate() {
        if let Some(c) = anc.container() {
            let scope = subjects.get(j..k).unwrap_or_default();
            apply_layer(&mut out, &c.styles, subject, scope);
        }
    }
    if let Some(s) = &el.style {
        for (name, v) in &s.0 {
            out.insert(name.clone(), v.clone());
        }
    }
    out
}

/// The effective style of the last element of `chain` (outermost first): every layer applied,
/// inheritable properties inherited, tokens resolved. Used for elements that have no id, such as
/// slot content.
#[must_use]
pub fn effective_style_of_chain(loaded: &Loaded, chain: &[&Element]) -> Style {
    let subjects: Vec<Subject> = chain
        .iter()
        .enumerate()
        .map(|(i, e)| subject_of(e, i))
        .collect();
    let mut inherited: BTreeMap<String, Scalar> = BTreeMap::new();
    let mut last = BTreeMap::new();
    for k in 0..chain.len() {
        let c = chain.get(..=k).unwrap_or_default();
        let s = subjects.get(..=k).unwrap_or_default();
        let mut own = own_cascade(loaded, c, s);
        for name in INHERITED {
            if !own.contains_key(*name) {
                if let Some(v) = inherited.get(*name) {
                    own.insert((*name).to_string(), v.clone());
                }
            }
        }
        inherited = own
            .iter()
            .filter(|(n, _)| INHERITED.contains(&n.as_str()))
            .map(|(n, v)| (n.clone(), v.clone()))
            .collect();
        last = own;
    }
    for v in last.values_mut() {
        *v = tokens::substitute(&loaded.themes.tokens, v);
    }
    Style(last)
}

/// The effective style of a part (`slot` is `badge` or `zone`) of the box `id`.
///
/// See [`effective_part_style_of_chain`]. Returns an empty style when the diagram is absent or has
/// no such element.
#[must_use]
pub fn effective_part_style(
    loaded: &Loaded,
    id: &Id,
    slot: &str,
    classes: &[String],
    inline: Option<&Style>,
) -> Style {
    let Some(d) = &loaded.diagram else {
        return Style::default();
    };
    let Some(f) = d.walk_elements().into_iter().find(|f| f.id == Some(id)) else {
        return Style::default();
    };
    let mut chain: Vec<&Element> = f.ancestors.clone();
    chain.push(f.element);
    effective_part_style_of_chain(loaded, &chain, slot, classes, inline)
}

/// The effective style of a part (`slot` is `badge` or `zone`) of the box at the end of `chain`
/// (outermost first).
///
/// It starts from the box's inherited text properties, then applies every rule that selects the part
/// (a subject of the box's type with the part's slot and `classes`), then the part's own `inline`
/// style; tokens are resolved. Box properties such as `fill` and `padding` do not flow into a part.
#[must_use]
pub fn effective_part_style_of_chain(
    loaded: &Loaded,
    chain: &[&Element],
    slot: &str,
    classes: &[String],
    inline: Option<&Style>,
) -> Style {
    let Some(d) = &loaded.diagram else {
        return Style::default();
    };
    let boxed = effective_style_of_chain(loaded, chain);
    let mut subjects: Vec<Subject> = chain
        .iter()
        .enumerate()
        .map(|(i, e)| subject_of(e, i))
        .collect();
    let Some(own) = subjects.pop() else {
        return Style::default();
    };
    let mut part_classes = classes.to_vec();
    part_classes.extend(own.implicit_classes());
    let part = Subject::from_owned(own.type_name(), part_classes).with_slot(slot);
    let mut out: BTreeMap<String, Scalar> = boxed
        .0
        .iter()
        .filter(|(n, _)| INHERITED.contains(&n.as_str()))
        .map(|(n, v)| (n.clone(), v.clone()))
        .collect();
    apply_layer(&mut out, &loaded.themes.rules, &part, &subjects);
    apply_layer(&mut out, &d.styles, &part, &subjects);
    let k = chain.len() - 1;
    for (j, anc) in chain.iter().take(k).enumerate() {
        if let Some(c) = anc.container() {
            let scope = subjects.get(j..k).unwrap_or_default();
            apply_layer(&mut out, &c.styles, &part, scope);
        }
    }
    if let Some(s) = inline {
        for (name, v) in &s.0 {
            out.insert(name.clone(), v.clone());
        }
    }
    for v in out.values_mut() {
        *v = tokens::substitute(&loaded.themes.tokens, v);
    }
    Style(out)
}

/// The effective style of the element or connector `id`: every layer applied, inheritable
/// properties inherited, tokens resolved.
///
/// Returns an empty style when the diagram is absent or has no such id.
#[must_use]
pub fn effective_style(loaded: &Loaded, id: &Id) -> Style {
    let Some(d) = &loaded.diagram else {
        return Style::default();
    };
    if let Some(f) = d.walk_elements().into_iter().find(|f| f.id == Some(id)) {
        let mut chain: Vec<&Element> = f.ancestors.clone();
        chain.push(f.element);
        return effective_style_of_chain(loaded, &chain);
    }
    effective_connector_style(loaded, id).unwrap_or_default()
}

/// The effective style of the connector `id`, or `None` when the diagram has no such connector.
///
/// Unlike [`effective_style`] it does not search the elements first, so it costs nothing in the size
/// of the diagram.
#[must_use]
pub fn effective_connector_style(loaded: &Loaded, id: &Id) -> Option<Style> {
    let d = loaded.diagram.as_ref()?;
    let c = d.connectors.get(id)?;
    let subject = Subject::from_owned("connector", {
        let mut cl = c.class.clone();
        cl.push("depth-0".to_string());
        cl
    });
    let mut out = BTreeMap::new();
    apply_layer(&mut out, &loaded.themes.rules, &subject, &[]);
    apply_layer(&mut out, &d.styles, &subject, &[]);
    if let Some(s) = &c.style {
        for (name, v) in &s.0 {
            out.insert(name.clone(), v.clone());
        }
    }
    for v in out.values_mut() {
        *v = tokens::substitute(&loaded.themes.tokens, v);
    }
    Some(Style(out))
}
