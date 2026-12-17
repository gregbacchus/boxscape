//! Diagnostic codes added by geometry resolution (contracts/diagnostics.md).

use boxscape_core::diag::{Severity, code};

#[test]
fn new_codes_are_catalogued_with_severity_and_description() {
    for (c, sev) in [
        ("resolve.overflow", Severity::Error),
        ("route.marker_clearance", Severity::Warning),
        ("text.font_substituted", Severity::Warning),
    ] {
        assert!(code::ALL.iter().any(|(k, _)| *k == c), "{c} not in ALL");
        assert_eq!(code::default_severity(c), sev, "{c}");
        assert!(
            code::describe(c).is_some_and(|d| !d.is_empty()),
            "{c} undescribed"
        );
    }
}

#[test]
fn constants_match_the_code_strings() {
    assert_eq!(code::RESOLVE_OVERFLOW, "resolve.overflow");
    assert_eq!(code::ROUTE_MARKER_CLEARANCE, "route.marker_clearance");
    assert_eq!(code::TEXT_FONT_SUBSTITUTED, "text.font_substituted");
}

#[test]
fn the_dropped_entry_direction_warning_does_not_exist() {
    assert!(!code::ALL.iter().any(|(k, _)| *k == "route.entry_direction"));
}
