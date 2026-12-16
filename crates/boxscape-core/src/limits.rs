//! Resource limits and the deterministic work budget (research R9, INV-S1).

use crate::diag::{Diagnostic, code};

/// All resource limits in one place so they can be tuned without format changes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Limits {
    /// Deterministic work budget (counted operations) standing in for wall time.
    pub work: u64,
    /// Maximum document size in bytes.
    pub size_bytes: usize,
    /// Maximum nesting depth (YAML and element nesting).
    pub depth: usize,
    /// Maximum number of elements.
    pub elements: usize,
    /// Maximum number of connectors.
    pub connectors: usize,
    /// Maximum length of any scalar string in bytes.
    pub string_bytes: usize,
    /// Maximum waypoints per connector.
    pub waypoints: usize,
    /// Maximum stylesheet rules per layer.
    pub rules_per_layer: usize,
    /// Maximum theme `extends` depth.
    pub extends_depth: usize,
    /// Maximum size of one custom SVG in bytes.
    pub svg_bytes: usize,
    /// Maximum total custom SVG bytes.
    pub svg_total_bytes: usize,
    /// Maximum relative-reference chain depth.
    pub ref_depth: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            work: 50_000_000,
            size_bytes: 4 * 1024 * 1024,
            depth: 32,
            elements: 20_000,
            connectors: 20_000,
            string_bytes: 64 * 1024,
            waypoints: 64,
            rules_per_layer: 5_000,
            extends_depth: 8,
            svg_bytes: 256 * 1024,
            svg_total_bytes: 4 * 1024 * 1024,
            ref_depth: 64,
        }
    }
}

macro_rules! check {
    ($name:ident, $field:ident, $code:expr, $what:literal) => {
        #[doc = concat!("Returns `", stringify!($code), "` when `n` exceeds the ", $what, " limit.")]
        #[must_use]
        pub fn $name(&self, n: usize) -> Option<Diagnostic> {
            (n > self.$field).then(|| {
                Diagnostic::error(
                    $code,
                    format!(
                        concat!($what, " {} exceeds the limit of {}."),
                        n, self.$field
                    ),
                )
                .with_hint("Reduce the size of the input, or split the diagram.")
            })
        }
    };
}

impl Limits {
    check!(
        check_size,
        size_bytes,
        code::LIMIT_SIZE,
        "document size (bytes)"
    );
    check!(check_depth, depth, code::LIMIT_DEPTH, "nesting depth");
    check!(
        check_elements,
        elements,
        code::LIMIT_ELEMENTS,
        "element count"
    );
    check!(
        check_connectors,
        connectors,
        code::LIMIT_CONNECTORS,
        "connector count"
    );
    check!(
        check_string,
        string_bytes,
        code::LIMIT_STRING,
        "string length (bytes)"
    );
    check!(
        check_waypoints,
        waypoints,
        code::LIMIT_WAYPOINTS,
        "waypoint count"
    );
    check!(
        check_rules,
        rules_per_layer,
        code::LIMIT_RULES,
        "rule count"
    );
    check!(
        check_extends_depth,
        extends_depth,
        code::LIMIT_EXTENDS_DEPTH,
        "theme extends depth"
    );
    check!(
        check_ref_depth,
        ref_depth,
        code::LIMIT_REF_DEPTH,
        "reference chain depth"
    );
    check!(check_svg, svg_bytes, code::LIMIT_SVG, "SVG size (bytes)");

    /// Combines two limit sets, taking the smaller of each field (callers may only tighten).
    #[must_use]
    pub fn tightened(&self, other: &Self) -> Self {
        Self {
            work: self.work.min(other.work),
            size_bytes: self.size_bytes.min(other.size_bytes),
            depth: self.depth.min(other.depth),
            elements: self.elements.min(other.elements),
            connectors: self.connectors.min(other.connectors),
            string_bytes: self.string_bytes.min(other.string_bytes),
            waypoints: self.waypoints.min(other.waypoints),
            rules_per_layer: self.rules_per_layer.min(other.rules_per_layer),
            extends_depth: self.extends_depth.min(other.extends_depth),
            svg_bytes: self.svg_bytes.min(other.svg_bytes),
            svg_total_bytes: self.svg_total_bytes.min(other.svg_total_bytes),
            ref_depth: self.ref_depth.min(other.ref_depth),
        }
    }
}

/// Deterministic work counter; every lexer, parser, and validator pass spends from it.
#[derive(Debug, Clone)]
pub struct Budget {
    remaining: u64,
    exhausted: bool,
}

impl Budget {
    /// A budget of `total` operations.
    #[must_use]
    pub const fn new(total: u64) -> Self {
        Self {
            remaining: total,
            exhausted: false,
        }
    }

    /// Spends `n` operations. Returns `limit.work` the first time the budget runs out, then `None`.
    pub fn spend(&mut self, n: u64) -> Option<Diagnostic> {
        if self.exhausted {
            return None;
        }
        if let Some(rest) = self.remaining.checked_sub(n) {
            self.remaining = rest;
            None
        } else {
            self.remaining = 0;
            self.exhausted = true;
            Some(
                Diagnostic::error(
                    code::LIMIT_WORK,
                    "The work budget for this document was exhausted.",
                )
                .with_hint("Simplify the document, or split it into smaller diagrams."),
            )
        }
    }

    /// Whether the budget has run out.
    #[must_use]
    pub const fn exhausted(&self) -> bool {
        self.exhausted
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diag::code;

    #[test]
    fn defaults_match_research_r9() {
        let l = Limits::default();
        assert_eq!(l.work, 50_000_000);
        assert_eq!(l.size_bytes, 4 * 1024 * 1024);
        assert_eq!(l.depth, 32);
        assert_eq!(l.elements, 20_000);
        assert_eq!(l.connectors, 20_000);
        assert_eq!(l.string_bytes, 64 * 1024);
        assert_eq!(l.waypoints, 64);
        assert_eq!(l.rules_per_layer, 5_000);
        assert_eq!(l.extends_depth, 8);
        assert_eq!(l.svg_bytes, 256 * 1024);
        assert_eq!(l.svg_total_bytes, 4 * 1024 * 1024);
        assert_eq!(l.ref_depth, 64);
    }

    #[test]
    fn breach_helpers_report_limit_codes() {
        let l = Limits::default();
        assert!(l.check_size(l.size_bytes).is_none());
        assert_eq!(
            l.check_size(l.size_bytes + 1).map(|d| d.code),
            Some(code::LIMIT_SIZE.to_string())
        );
        assert_eq!(
            l.check_depth(33).map(|d| d.code),
            Some(code::LIMIT_DEPTH.to_string())
        );
        assert!(l.check_depth(32).is_none());
        assert_eq!(
            l.check_elements(20_001).map(|d| d.code),
            Some(code::LIMIT_ELEMENTS.to_string())
        );
        assert_eq!(
            l.check_connectors(20_001).map(|d| d.code),
            Some(code::LIMIT_CONNECTORS.to_string())
        );
        assert_eq!(
            l.check_string(64 * 1024 + 1).map(|d| d.code),
            Some(code::LIMIT_STRING.to_string())
        );
        assert_eq!(
            l.check_waypoints(65).map(|d| d.code),
            Some(code::LIMIT_WAYPOINTS.to_string())
        );
        assert_eq!(
            l.check_rules(5_001).map(|d| d.code),
            Some(code::LIMIT_RULES.to_string())
        );
        assert_eq!(
            l.check_extends_depth(9).map(|d| d.code),
            Some(code::LIMIT_EXTENDS_DEPTH.to_string())
        );
        assert_eq!(
            l.check_ref_depth(65).map(|d| d.code),
            Some(code::LIMIT_REF_DEPTH.to_string())
        );
        assert_eq!(
            l.check_svg(256 * 1024 + 1).map(|d| d.code),
            Some(code::LIMIT_SVG.to_string())
        );
    }

    #[test]
    fn caller_can_only_tighten() {
        let l = Limits::default().tightened(&Limits {
            depth: 4,
            work: u64::MAX,
            ..Limits::default()
        });
        assert_eq!(l.depth, 4);
        assert_eq!(l.work, 50_000_000);
    }

    #[test]
    fn budget_is_exhausted_deterministically() {
        let mut b = Budget::new(10);
        assert!(b.spend(6).is_none());
        assert!(b.spend(4).is_none());
        let d = b.spend(1).expect("exhausted");
        assert_eq!(d.code, code::LIMIT_WORK);
        // Stays exhausted and reports once.
        assert!(b.spend(1).is_none());
        assert!(b.exhausted());
    }
}
