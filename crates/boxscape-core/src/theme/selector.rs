//! The constrained selector grammar (contracts/theme-rules.md, FR-018a): parsing, specificity, matching.

use crate::diag::{Diagnostic, code, nearest};

/// Element types a selector may name.
pub const TYPES: &[&str] = &[
    "box",
    "container",
    "text",
    "icon",
    "svg",
    "sequence",
    "table",
    "entity",
    "callout",
    "note",
    "marker",
    "legend",
    "mindmap",
    "topic",
    "connector",
    "branch",
    "leader",
];

/// Slot names a selector may target with `::slot`.
pub const SLOTS: &[&str] = &[
    "title",
    "header",
    "footer",
    "subtitle",
    "icon",
    "badge",
    "zone",
    "row",
    "cell",
    "key",
    "column",
    "participant",
    "lifeline",
    "message",
    "activation",
    "fragment",
    "note",
    "group",
    "rule",
];

/// How a compound relates to the one on its left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Combinator {
    Descendant,
    Child,
}

/// One compound selector: `[type] *(.class) [::slot]`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Compound {
    ty: Option<String>,
    classes: Vec<String>,
    slot: Option<String>,
}

/// What a selector is matched against: an element's type, classes (explicit and implicit), and slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subject {
    ty: String,
    classes: Vec<String>,
    slot: Option<String>,
}

impl Subject {
    /// A subject of type `ty` carrying `classes`.
    #[must_use]
    pub fn new(ty: &str, classes: &[&str]) -> Self {
        Self {
            ty: ty.to_string(),
            classes: classes.iter().map(|c| (*c).to_string()).collect(),
            slot: None,
        }
    }

    /// The same subject, narrowed to one of its slots.
    #[must_use]
    pub fn with_slot(mut self, slot: &str) -> Self {
        self.slot = Some(slot.to_string());
        self
    }

    /// The element type of the subject.
    #[must_use]
    pub fn type_name(&self) -> &str {
        &self.ty
    }

    /// The implicit classes of the subject (`depth-N`, `shape-*`, `kind-*`): those the cascade adds.
    pub fn implicit_classes(&self) -> impl Iterator<Item = String> + '_ {
        self.classes
            .iter()
            .filter(|c| {
                c.starts_with("depth-") || c.starts_with("shape-") || c.starts_with("kind-")
            })
            .cloned()
    }

    /// A subject built from owned class names.
    #[must_use]
    pub fn from_owned(ty: &str, classes: Vec<String>) -> Self {
        Self {
            ty: ty.to_string(),
            classes,
            slot: None,
        }
    }
}

impl Compound {
    fn matches(&self, s: &Subject) -> bool {
        self.ty.as_ref().is_none_or(|t| *t == s.ty)
            && self.classes.iter().all(|c| s.classes.contains(c))
            && self.slot == s.slot
    }
}

/// Specificity: (class count, type count, slot count, combinator count); higher wins.
pub type Specificity = (usize, usize, usize, usize);

/// A parsed selector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selector {
    /// Compounds left to right; each carries the combinator linking it to the previous one.
    parts: Vec<(Combinator, Compound)>,
}

fn bad(selector: &str, why: impl Into<String>, hint: impl Into<String>) -> Diagnostic {
    Diagnostic::coded(
        code::THEME_BAD_SELECTOR,
        format!("Bad selector '{selector}': {}", why.into()),
    )
    .with_hint(hint)
}

fn ident(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

const GRAMMAR_HINT: &str =
    "Use `[type][.class]...[::slot]`, joined by a space (descendant) or ` > ` (direct child).";

fn compound(whole: &str, text: &str) -> Result<Compound, Diagnostic> {
    let (head, slot) = match text.split_once("::") {
        Some((h, s)) => (h, Some(s)),
        None => (text, None),
    };
    if let Some(s) = slot {
        if !SLOTS.contains(&s) {
            let hint = nearest(SLOTS.iter().copied(), s).map_or_else(
                || format!("Valid slots: {}.", SLOTS.join(", ")),
                |n| format!("Did you mean '{n}'?"),
            );
            return Err(bad(whole, format!("unknown slot '{s}'"), hint));
        }
    }
    let mut pieces = head.split('.');
    let ty = pieces.next().unwrap_or_default();
    let classes: Vec<&str> = pieces.collect();
    let ty = if ty.is_empty() {
        None
    } else {
        if !ident(ty) {
            return Err(bad(whole, format!("unexpected text '{ty}'"), GRAMMAR_HINT));
        }
        if !TYPES.contains(&ty) {
            let hint = nearest(TYPES.iter().copied(), ty).map_or_else(
                || format!("Valid types: {}.", TYPES.join(", ")),
                |n| format!("Did you mean '{n}'?"),
            );
            return Err(bad(whole, format!("unknown type '{ty}'"), hint));
        }
        Some(ty.to_string())
    };
    for c in &classes {
        if !ident(c) {
            return Err(bad(
                whole,
                format!("'{c}' is not a valid class name"),
                "Class names use a-z, 0-9 and '-'.",
            ));
        }
    }
    if ty.is_none() && classes.is_empty() {
        return Err(bad(
            whole,
            "a compound needs a type or a class",
            GRAMMAR_HINT,
        ));
    }
    Ok(Compound {
        ty,
        classes: classes.iter().map(|c| (*c).to_string()).collect(),
        slot: slot.map(str::to_string),
    })
}

impl Selector {
    /// Parses a selector, rejecting every construct the grammar excludes with `theme.bad_selector`.
    ///
    /// # Errors
    /// Returns the diagnostic describing the first problem.
    pub fn parse(text: &str) -> Result<Self, Diagnostic> {
        #[cfg(test)]
        PARSES.with(|n| n.set(n.get() + 1));
        let tokens: Vec<&str> = text.split_whitespace().collect();
        if tokens.is_empty() {
            return Err(bad(text, "it is empty", GRAMMAR_HINT));
        }
        let mut parts = Vec::new();
        let mut comb = Combinator::Descendant;
        let mut expect_compound = true;
        for tok in tokens {
            if tok == ">" {
                if expect_compound {
                    return Err(bad(
                        text,
                        "a '>' needs a selector on its left",
                        GRAMMAR_HINT,
                    ));
                }
                comb = Combinator::Child;
                expect_compound = true;
                continue;
            }
            let c = compound(text, tok)?;
            parts.push((
                if parts.is_empty() {
                    Combinator::Descendant
                } else {
                    comb
                },
                c,
            ));
            comb = Combinator::Descendant;
            expect_compound = false;
        }
        if expect_compound {
            return Err(bad(
                text,
                "a '>' needs a selector on its right",
                GRAMMAR_HINT,
            ));
        }
        Ok(Self { parts })
    }

    /// The specificity tuple (classes, types, slots, combinators).
    #[must_use]
    pub fn specificity(&self) -> Specificity {
        let mut s = (0, 0, 0, self.parts.len().saturating_sub(1));
        for (_, c) in &self.parts {
            s.0 += c.classes.len();
            s.1 += usize::from(c.ty.is_some());
            s.2 += usize::from(c.slot.is_some());
        }
        s
    }

    /// Every class name the selector mentions.
    pub fn classes(&self) -> impl Iterator<Item = &str> {
        self.parts
            .iter()
            .flat_map(|(_, c)| c.classes.iter().map(String::as_str))
    }

    /// True when the selector matches `subject`, whose ancestors (outermost first) are `ancestors`.
    #[must_use]
    pub fn matches(&self, subject: &Subject, ancestors: &[Subject]) -> bool {
        let Some(((_, last), rest)) = self.parts.split_last() else {
            return false;
        };
        last.matches(subject) && Self::match_rest(rest, last_comb(&self.parts), ancestors)
    }

    fn match_rest(
        rest: &[(Combinator, Compound)],
        comb: Combinator,
        ancestors: &[Subject],
    ) -> bool {
        let Some(((prev_comb, c), earlier)) = rest.split_last() else {
            return true;
        };
        match comb {
            Combinator::Child => match ancestors.split_last() {
                Some((parent, above)) => {
                    c.matches(parent) && Self::match_rest(earlier, *prev_comb, above)
                }
                None => false,
            },
            Combinator::Descendant => (0..ancestors.len()).rev().any(|i| {
                ancestors.get(i).is_some_and(|a| {
                    c.matches(a)
                        && Self::match_rest(
                            earlier,
                            *prev_comb,
                            ancestors.get(..i).unwrap_or_default(),
                        )
                })
            }),
        }
    }
}

fn last_comb(parts: &[(Combinator, Compound)]) -> Combinator {
    parts.last().map_or(Combinator::Descendant, |(c, _)| *c)
}

#[cfg(test)]
thread_local! {static PARSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };}

#[cfg(test)]
#[test]
fn selector_compilation_is_independent_of_box_count() {
    let count = |n| {
        let mut doc = String::from("boxscape: \"0.1\"\nelements:\n");
        for i in 0..n {
            use std::fmt::Write;
            let _ = writeln!(
                doc,
                "  e{i}:\n    type: box\n    shape: {}",
                if i % 2 == 0 { "ellipse" } else { "diamond" }
            );
        }
        PARSES.set(0);
        assert!(
            crate::render::png(
                doc.as_bytes(),
                &crate::Limits::default(),
                &crate::resolver::InMemoryResolver::new(),
                false
            )
            .is_ok()
        );
        PARSES.get()
    };
    assert_eq!(count(2), count(20));
    let rules = include_str!("builtin/default.theme.yaml")
        .matches("- select:")
        .count();
    assert!(count(2) <= rules, "each selector should compile once");
}
