//! Validation: every problem reported in one pass, in deterministic order (INV-I4).

use std::collections::{BTreeMap, BTreeSet};

use crate::diag::{Diagnostic, sort_diagnostics};
use crate::limits::{Budget, Limits};
use crate::model::diagram::Diagram;
use crate::model::from_node::SpanTable;
use crate::model::id::Id;
use crate::model::theme::Scalar;

mod callouts;
mod connectors;
mod containers;
mod icons;
mod meta;
mod references;
mod sequence;
mod structure;
mod svg;
mod tables;
pub mod theme;
mod values;

/// Errors that guess at the intended name. Each guess reads every candidate, so a file of wrong
/// names would otherwise cost the square of its size.
const SUGGESTIONS: usize = 20;

/// Shared state for validation passes.
pub struct Cx<'a> {
    /// The diagram under validation.
    pub diagram: &'a Diagram,
    /// Source positions for locating diagnostics.
    pub spans: &'a SpanTable,
    /// Ids dropped by the reader because of an error.
    pub skipped: &'a BTreeSet<Id>,
    /// Collected diagnostics.
    pub diags: Vec<Diagnostic>,
    /// The limits in force.
    pub limits: &'a Limits,
    /// The merged token table (themes, then the diagram).
    pub tokens: &'a BTreeMap<String, Scalar>,
    /// The SVG files read for the diagram.
    pub files: &'a BTreeMap<String, String>,
    /// The installed brand icons, if any.
    pub brand: Option<&'a crate::icons::Library>,
    budget: &'a mut Budget,
    exhausted: bool,
    suggestions: usize,
}

impl Cx<'_> {
    /// Takes one of the suggestions left.
    pub fn may_suggest(&mut self) -> bool {
        let left = self.suggestions > 0;
        self.suggestions = self.suggestions.saturating_sub(1);
        left
    }

    /// The candidate closest to `wrong`, while suggestions last.
    pub fn nearest<'n>(
        &mut self,
        candidates: impl IntoIterator<Item = &'n str>,
        wrong: &str,
    ) -> Option<String> {
        self.may_suggest()
            .then(|| crate::diag::nearest(candidates, wrong))
            .flatten()
    }

    /// Spends `n` units of the work budget; returns true when the budget is exhausted and the pass must stop.
    pub fn spend(&mut self, n: u64) -> bool {
        if let Some(d) = self.budget.spend(n) {
            self.diags.push(d);
            self.exhausted = true;
        }
        self.exhausted || self.budget.exhausted()
    }
}

/// What the diagram names that came from outside it.
#[derive(Debug, Clone, Copy)]
pub struct External<'a> {
    /// The installed brand icons, if any.
    pub brand: Option<&'a crate::icons::Library>,
    /// The SVG files read for the diagram, by path.
    pub files: &'a BTreeMap<String, String>,
}

/// Validates a diagram and returns all diagnostics, sorted.
#[must_use]
pub fn validate(
    diagram: &Diagram,
    spans: &SpanTable,
    skipped: &BTreeSet<Id>,
    budget: &mut Budget,
    limits: &Limits,
    tokens: &BTreeMap<String, Scalar>,
    external: External<'_>,
) -> Vec<Diagnostic> {
    let mut cx = Cx {
        diagram,
        spans,
        skipped,
        diags: Vec::new(),
        limits,
        tokens,
        brand: external.brand,
        files: external.files,
        budget,
        exhausted: false,
        suggestions: SUGGESTIONS,
    };
    references::check(&mut cx);
    structure::check(&mut cx);
    meta::check(&mut cx);
    containers::check(&mut cx);
    tables::check(&mut cx);
    connectors::check(&mut cx);
    icons::check(&mut cx);
    svg::check(&mut cx);
    sequence::check(&mut cx);
    callouts::check(&mut cx);
    values::check(&mut cx);
    let mut diags = cx.diags;
    sort_diagnostics(&mut diags);
    diags
}
