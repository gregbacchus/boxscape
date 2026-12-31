//! The cascade (FR-019, FR-020b): layers L1 (themes) < L2 (diagram styles) < L3 (container-scoped
//! styles, outermost first) < L4 (inline style), then inheritance and token resolution.

use std::collections::BTreeMap;
use std::rc::Rc;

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

/// Validated selectors shared by the rule checker and layout, scoped to a document.
#[derive(Default)]
pub(crate) struct Selectors(BTreeMap<String, Rc<Selector>>);
impl Selectors {
    pub(crate) fn compile(&mut self, text: &str) -> Result<Rc<Selector>, crate::diag::Diagnostic> {
        if let Some(sel) = self.0.get(text) {
            return Ok(Rc::clone(sel));
        }
        let sel = Rc::new(Selector::parse(text)?);
        self.0.insert(text.to_owned(), Rc::clone(&sel));
        Ok(sel)
    }
}

/// Per-resolution selector programs. Nonempty layers belong to the same
/// immutable document for the lifetime of the engine. Addresses identify
/// layers only, never their order of application.
#[derive(Default)]
pub(crate) struct Cascade {
    pub selectors: Selectors,
    layers: BTreeMap<*const Rule, Vec<(Rc<Selector>, usize)>>,
}

impl Cascade {
    fn apply_layer(
        &mut self,
        out: &mut BTreeMap<String, Scalar>,
        rules: &[Rule],
        subject: &Subject,
        ancestors: &[Subject],
    ) {
        if rules.is_empty() {
            return;
        }
        let program = self.layers.entry(rules.as_ptr()).or_insert_with(|| {
            let mut program: Vec<_> = rules
                .iter()
                .enumerate()
                .filter_map(|(i, r)| Some((self.selectors.compile(&r.select).ok()?, i)))
                .collect();
            // Stable ordering retains source order for equal specificity.
            program.sort_by_key(|(sel, _)| sel.specificity());
            program
        });
        for (sel, i) in program.iter() {
            if sel.matches(subject, ancestors) {
                if let Some(r) = rules.get(*i) {
                    for (k, v) in &r.set.0 {
                        out.insert(k.clone(), v.clone());
                    }
                }
            }
        }
    }

    /// Layers L1 to L4 for the element at the end of `chain` (outermost first), without inheritance.
    fn own_cascade(
        &mut self,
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
        self.apply_layer(&mut out, &loaded.themes.rules, subject, ancestors);
        if let Some(d) = &loaded.diagram {
            self.apply_layer(&mut out, &d.styles, subject, ancestors);
        }
        for (j, anc) in chain.iter().take(k).enumerate() {
            if let Some(c) = anc.container() {
                let scope = subjects.get(j..k).unwrap_or_default();
                self.apply_layer(&mut out, &c.styles, subject, scope);
            }
        }
        if let Some(s) = &el.style {
            for (name, v) in &s.0 {
                out.insert(name.clone(), v.clone());
            }
        }
        out
    }
}

/// The effective style of the last element of `chain` (outermost first): every layer applied,
/// inheritable properties inherited, tokens resolved. Used for elements that have no id, such as
/// slot content.
#[must_use]
pub fn effective_style_of_chain(loaded: &Loaded, chain: &[&Element]) -> Style {
    Cascade::default().element(loaded, chain)
}

impl Cascade {
    pub(crate) fn element(&mut self, loaded: &Loaded, chain: &[&Element]) -> Style {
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
            let mut own = self.own_cascade(loaded, c, s);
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
    Cascade::default().part(loaded, chain, slot, classes, inline)
}

impl Cascade {
    pub(crate) fn part(
        &mut self,
        loaded: &Loaded,
        chain: &[&Element],
        slot: &str,
        classes: &[String],
        inline: Option<&Style>,
    ) -> Style {
        let Some(d) = &loaded.diagram else {
            return Style::default();
        };
        let boxed = self.element(loaded, chain);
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
        self.apply_layer(&mut out, &loaded.themes.rules, &part, &subjects);
        self.apply_layer(&mut out, &d.styles, &part, &subjects);
        let k = chain.len() - 1;
        for (j, anc) in chain.iter().take(k).enumerate() {
            if let Some(c) = anc.container() {
                let scope = subjects.get(j..k).unwrap_or_default();
                self.apply_layer(&mut out, &c.styles, &part, scope);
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
    Cascade::default().connector(loaded, id)
}

impl Cascade {
    /// The style of an annotation: themes, then diagram rules, then inline.
    pub(crate) fn annotation(
        &mut self,
        loaded: &Loaded,
        kind: &str,
        classes: &[String],
        inline: Option<&Style>,
    ) -> Option<Style> {
        let d = loaded.diagram.as_ref()?;
        let mut classes = classes.to_vec();
        classes.push("depth-0".to_string());
        let subject = Subject::from_owned(kind, classes);
        let mut out = BTreeMap::new();
        self.apply_layer(&mut out, &loaded.themes.rules, &subject, &[]);
        self.apply_layer(&mut out, &d.styles, &subject, &[]);
        if let Some(s) = inline {
            for (name, v) in &s.0 {
                out.insert(name.clone(), v.clone());
            }
        }
        for v in out.values_mut() {
            *v = tokens::substitute(&loaded.themes.tokens, v);
        }
        Some(Style(out))
    }

    pub(crate) fn connector(&mut self, loaded: &Loaded, id: &Id) -> Option<Style> {
        let d = loaded.diagram.as_ref()?;
        let c = d.connectors.get(id)?;
        let subject = Subject::from_owned("connector", {
            let mut cl = c.class.clone();
            cl.push("depth-0".to_string());
            cl
        });
        let mut out = BTreeMap::new();
        self.apply_layer(&mut out, &loaded.themes.rules, &subject, &[]);
        self.apply_layer(&mut out, &d.styles, &subject, &[]);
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
}
