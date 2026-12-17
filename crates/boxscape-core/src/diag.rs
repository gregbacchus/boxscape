//! Diagnostics: stable codes, severities, locations, and the report envelope.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Diagnostic severity.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// The document is invalid.
    Error,
    /// The document is valid but suspect.
    Warning,
    /// Informational.
    Info,
}

/// Where a diagnostic applies.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
pub struct Location {
    /// Document property path, e.g. `connectors.c1.to`.
    pub path: String,
    /// Element or connector id, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// 1-based line, when the diagnostic came from text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// 1-based column (characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column: Option<u32>,
    /// Length in characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<u32>,
}

impl Location {
    /// A location with only a property path.
    #[must_use]
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            ..Self::default()
        }
    }

    /// Sets the element id.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets line and column.
    #[must_use]
    pub const fn with_pos(mut self, line: Option<u32>, column: Option<u32>) -> Self {
        self.line = line;
        self.column = column;
        self
    }

    /// Sets the length.
    #[must_use]
    pub const fn with_length(mut self, length: u32) -> Self {
        self.length = Some(length);
        self
    }
}

/// One located, coded problem with an optional fix hint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Diagnostic {
    /// Stable machine code, e.g. `ref.unknown_element`.
    pub code: String,
    /// Severity.
    pub severity: Severity,
    /// Human-readable message.
    pub message: String,
    /// How to fix it, when a likely fix exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// Primary location.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    /// Related locations.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related: Vec<Location>,
}

impl Diagnostic {
    /// A diagnostic with severity `severity`.
    #[must_use]
    pub fn new(code: &str, severity: Severity, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            severity,
            message: message.into(),
            hint: None,
            location: None,
            related: Vec::new(),
        }
    }

    /// An error.
    #[must_use]
    pub fn error(code: &str, message: impl Into<String>) -> Self {
        Self::new(code, Severity::Error, message)
    }

    /// A warning.
    #[must_use]
    pub fn warning(code: &str, message: impl Into<String>) -> Self {
        Self::new(code, Severity::Warning, message)
    }

    /// A diagnostic using the catalogue's default severity for `code`.
    #[must_use]
    pub fn coded(code: &str, message: impl Into<String>) -> Self {
        Self::new(code, code::default_severity(code), message)
    }

    /// Adds a fix hint.
    #[must_use]
    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Sets the primary location.
    #[must_use]
    pub fn at(mut self, location: Location) -> Self {
        self.location = Some(location);
        self
    }

    /// Adds a related location.
    #[must_use]
    pub fn related(mut self, location: Location) -> Self {
        self.related.push(location);
        self
    }

    /// Line of the primary location.
    #[must_use]
    pub fn line(&self) -> Option<u32> {
        self.location.as_ref().and_then(|l| l.line)
    }

    /// Path of the primary location (empty when absent).
    #[must_use]
    pub fn path(&self) -> &str {
        self.location.as_ref().map_or("", |l| l.path.as_str())
    }
}

/// Sorts diagnostics by (line, path, code) for deterministic output (INV-I4, INV-D1).
pub fn sort_diagnostics(diags: &mut [Diagnostic]) {
    diags.sort_by(|a, b| {
        (a.line(), a.path(), a.code.as_str(), a.message.as_str()).cmp(&(
            b.line(),
            b.path(),
            b.code.as_str(),
            b.message.as_str(),
        ))
    });
}

/// The serialised validation result (INV-C3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ValidationReport {
    /// Report schema version; only minor additions are allowed within `"1"`.
    pub schema_version: String,
    /// Diagnostics in deterministic order.
    pub diagnostics: Vec<Diagnostic>,
}

impl ValidationReport {
    /// Wraps diagnostics (sorted) in the envelope.
    #[must_use]
    pub fn new(mut diagnostics: Vec<Diagnostic>) -> Self {
        sort_diagnostics(&mut diagnostics);
        Self {
            schema_version: "1".to_string(),
            diagnostics,
        }
    }
}

/// Nearest candidate to `target` by edit distance ≤ 2 (ties: first in iteration order).
pub fn nearest<I, S>(candidates: I, target: &str) -> Option<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut best: Option<(usize, String)> = None;
    for c in candidates {
        let c = c.as_ref();
        let dist = edit_distance(c, target);
        if dist <= 2 && best.as_ref().is_none_or(|(b, _)| dist < *b) {
            best = Some((dist, c.to_string()));
        }
    }
    best.map(|(_, s)| s)
}

/// Levenshtein distance over Unicode scalar values.
#[must_use]
pub fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let sub = prev.get(j).copied().unwrap_or(0) + usize::from(ca != cb);
            let del = prev.get(j + 1).copied().unwrap_or(0) + 1;
            let ins = cur.last().copied().unwrap_or(0) + 1;
            cur.push(sub.min(del).min(ins));
        }
        prev = cur;
    }
    prev.last().copied().unwrap_or(0)
}

pub mod code {
    //! Stable diagnostic codes (contracts/errors.md). Never reuse or rename.

    use super::{Diagnostic, Severity};

    /// `syntax.tab`
    pub const SYNTAX_TAB: &str = "syntax.tab";
    /// `syntax.bom`
    pub const SYNTAX_BOM: &str = "syntax.bom";
    /// `syntax.crlf`
    pub const SYNTAX_CRLF: &str = "syntax.crlf";
    /// `syntax.indent`
    pub const SYNTAX_INDENT: &str = "syntax.indent";
    /// `syntax.unterminated_string`
    pub const SYNTAX_UNTERMINATED_STRING: &str = "syntax.unterminated_string";
    /// `syntax.bad_escape`
    pub const SYNTAX_BAD_ESCAPE: &str = "syntax.bad_escape";
    /// `syntax.encoding`
    pub const SYNTAX_ENCODING: &str = "syntax.encoding";
    /// `yaml.anchor`
    pub const YAML_ANCHOR: &str = "yaml.anchor";
    /// `yaml.alias`
    pub const YAML_ALIAS: &str = "yaml.alias";
    /// `yaml.merge`
    pub const YAML_MERGE: &str = "yaml.merge";
    /// `yaml.tag`
    pub const YAML_TAG: &str = "yaml.tag";
    /// `yaml.flow`
    pub const YAML_FLOW: &str = "yaml.flow";
    /// `yaml.multidoc`
    pub const YAML_MULTIDOC: &str = "yaml.multidoc";
    /// `yaml.directive`
    pub const YAML_DIRECTIVE: &str = "yaml.directive";
    /// `yaml.duplicate_key`
    pub const YAML_DUPLICATE_KEY: &str = "yaml.duplicate_key";
    /// `yaml.complex_key`
    pub const YAML_COMPLEX_KEY: &str = "yaml.complex_key";
    /// `yaml.folded`
    pub const YAML_FOLDED: &str = "yaml.folded";
    /// `schema.unknown_property`
    pub const SCHEMA_UNKNOWN_PROPERTY: &str = "schema.unknown_property";
    /// `schema.missing_property`
    pub const SCHEMA_MISSING_PROPERTY: &str = "schema.missing_property";
    /// `schema.wrong_type`
    pub const SCHEMA_WRONG_TYPE: &str = "schema.wrong_type";
    /// `schema.bad_enum`
    pub const SCHEMA_BAD_ENUM: &str = "schema.bad_enum";
    /// `schema.bad_value`
    pub const SCHEMA_BAD_VALUE: &str = "schema.bad_value";
    /// `version.missing`
    pub const VERSION_MISSING: &str = "version.missing";
    /// `version.unsupported`
    pub const VERSION_UNSUPPORTED: &str = "version.unsupported";
    /// `version.unknown_property`
    pub const VERSION_UNKNOWN_PROPERTY: &str = "version.unknown_property";
    /// `id.invalid`
    pub const ID_INVALID: &str = "id.invalid";
    /// `id.duplicate`
    pub const ID_DUPLICATE: &str = "id.duplicate";
    /// `ref.unknown_element`
    pub const REF_UNKNOWN_ELEMENT: &str = "ref.unknown_element";
    /// `ref.unknown_slot`
    pub const REF_UNKNOWN_SLOT: &str = "ref.unknown_slot";
    /// `ref.unknown_row`
    pub const REF_UNKNOWN_ROW: &str = "ref.unknown_row";
    /// `ref.unknown_anchor`
    pub const REF_UNKNOWN_ANCHOR: &str = "ref.unknown_anchor";
    /// `ref.unknown_class`
    pub const REF_UNKNOWN_CLASS: &str = "ref.unknown_class";
    /// `ref.unknown_token`
    pub const REF_UNKNOWN_TOKEN: &str = "ref.unknown_token";
    /// `ref.unknown_theme`
    pub const REF_UNKNOWN_THEME: &str = "ref.unknown_theme";
    /// `ref.unknown_icon`
    pub const REF_UNKNOWN_ICON: &str = "ref.unknown_icon";
    /// `ref.unresolved_external`
    pub const REF_UNRESOLVED_EXTERNAL: &str = "ref.unresolved_external";
    /// `value.bad_form`
    pub const VALUE_BAD_FORM: &str = "value.bad_form";
    /// `value.cycle`
    pub const VALUE_CYCLE: &str = "value.cycle";
    /// `value.unresolvable`
    pub const VALUE_UNRESOLVABLE: &str = "value.unresolvable";
    /// `value.axis`
    pub const VALUE_AXIS: &str = "value.axis";
    /// `number.precision`
    pub const NUMBER_PRECISION: &str = "number.precision";
    /// `number.range`
    pub const NUMBER_RANGE: &str = "number.range";
    /// `anchor.fraction_range`
    pub const ANCHOR_FRACTION_RANGE: &str = "anchor.fraction_range";
    /// `anchor.empty_slot`
    pub const ANCHOR_EMPTY_SLOT: &str = "anchor.empty_slot";
    /// `anchor.name_collision`
    pub const ANCHOR_NAME_COLLISION: &str = "anchor.name_collision";
    /// `anchor.coincident`
    pub const ANCHOR_COINCIDENT: &str = "anchor.coincident";
    /// `layout.cycle`
    pub const LAYOUT_CYCLE: &str = "layout.cycle";
    /// `layout.overflow`
    pub const LAYOUT_OVERFLOW: &str = "layout.overflow";
    /// `layout.text_overflow`
    pub const LAYOUT_TEXT_OVERFLOW: &str = "layout.text_overflow";
    /// `layout.callout_no_space`
    pub const LAYOUT_CALLOUT_NO_SPACE: &str = "layout.callout_no_space";
    /// `slot.unknown`
    pub const SLOT_UNKNOWN: &str = "slot.unknown";
    /// `route.overlap`
    pub const ROUTE_OVERLAP: &str = "route.overlap";
    /// `route.crosses_element`
    pub const ROUTE_CROSSES_ELEMENT: &str = "route.crosses_element";
    /// `route.bad_segment`
    pub const ROUTE_BAD_SEGMENT: &str = "route.bad_segment";
    /// `theme.cycle`
    pub const THEME_CYCLE: &str = "theme.cycle";
    /// `theme.token_cycle`
    pub const THEME_TOKEN_CYCLE: &str = "theme.token_cycle";
    /// `theme.bad_selector`
    pub const THEME_BAD_SELECTOR: &str = "theme.bad_selector";
    /// `theme.unknown_slot`
    pub const THEME_UNKNOWN_SLOT: &str = "theme.unknown_slot";
    /// `theme.no_effect`
    pub const THEME_NO_EFFECT: &str = "theme.no_effect";
    /// `theme.unsafe_value`
    pub const THEME_UNSAFE_VALUE: &str = "theme.unsafe_value";
    /// `erd.duplicate_column`
    pub const ERD_DUPLICATE_COLUMN: &str = "erd.duplicate_column";
    /// `erd.unknown_column`
    pub const ERD_UNKNOWN_COLUMN: &str = "erd.unknown_column";
    /// `erd.bad_cardinality`
    pub const ERD_BAD_CARDINALITY: &str = "erd.bad_cardinality";
    /// `marker.duplicate`
    pub const MARKER_DUPLICATE: &str = "marker.duplicate";
    /// `marker.unmatched`
    pub const MARKER_UNMATCHED: &str = "marker.unmatched";
    /// `svg.unsafe`
    pub const SVG_UNSAFE: &str = "svg.unsafe";
    /// `svg.no_bounds`
    pub const SVG_NO_BOUNDS: &str = "svg.no_bounds";
    /// `svg.too_large`
    pub const SVG_TOO_LARGE: &str = "svg.too_large";
    /// `meta.no_title`
    pub const META_NO_TITLE: &str = "meta.no_title";
    /// `meta.bad_source`
    pub const META_BAD_SOURCE: &str = "meta.bad_source";
    /// `limit.size`
    pub const LIMIT_SIZE: &str = "limit.size";
    /// `limit.depth`
    pub const LIMIT_DEPTH: &str = "limit.depth";
    /// `limit.elements`
    pub const LIMIT_ELEMENTS: &str = "limit.elements";
    /// `limit.connectors`
    pub const LIMIT_CONNECTORS: &str = "limit.connectors";
    /// `limit.string`
    pub const LIMIT_STRING: &str = "limit.string";
    /// `limit.waypoints`
    pub const LIMIT_WAYPOINTS: &str = "limit.waypoints";
    /// `limit.rules`
    pub const LIMIT_RULES: &str = "limit.rules";
    /// `limit.extends_depth`
    pub const LIMIT_EXTENDS_DEPTH: &str = "limit.extends_depth";
    /// `limit.svg`
    pub const LIMIT_SVG: &str = "limit.svg";
    /// `limit.ref_depth`
    pub const LIMIT_REF_DEPTH: &str = "limit.ref_depth";
    /// `limit.work`
    pub const LIMIT_WORK: &str = "limit.work";

    /// Every code with its default severity.
    pub const ALL: &[(&str, Severity)] = &[
        (SYNTAX_TAB, Severity::Error),
        (SYNTAX_BOM, Severity::Warning),
        (SYNTAX_CRLF, Severity::Warning),
        (SYNTAX_INDENT, Severity::Error),
        (SYNTAX_UNTERMINATED_STRING, Severity::Error),
        (SYNTAX_BAD_ESCAPE, Severity::Error),
        (SYNTAX_ENCODING, Severity::Error),
        (YAML_ANCHOR, Severity::Error),
        (YAML_ALIAS, Severity::Error),
        (YAML_MERGE, Severity::Error),
        (YAML_TAG, Severity::Error),
        (YAML_FLOW, Severity::Error),
        (YAML_MULTIDOC, Severity::Error),
        (YAML_DIRECTIVE, Severity::Error),
        (YAML_DUPLICATE_KEY, Severity::Error),
        (YAML_COMPLEX_KEY, Severity::Error),
        (YAML_FOLDED, Severity::Error),
        (SCHEMA_UNKNOWN_PROPERTY, Severity::Error),
        (SCHEMA_MISSING_PROPERTY, Severity::Error),
        (SCHEMA_WRONG_TYPE, Severity::Error),
        (SCHEMA_BAD_ENUM, Severity::Error),
        (SCHEMA_BAD_VALUE, Severity::Error),
        (VERSION_MISSING, Severity::Error),
        (VERSION_UNSUPPORTED, Severity::Error),
        (VERSION_UNKNOWN_PROPERTY, Severity::Warning),
        (ID_INVALID, Severity::Error),
        (ID_DUPLICATE, Severity::Error),
        (REF_UNKNOWN_ELEMENT, Severity::Error),
        (REF_UNKNOWN_SLOT, Severity::Error),
        (REF_UNKNOWN_ROW, Severity::Error),
        (REF_UNKNOWN_ANCHOR, Severity::Error),
        (REF_UNKNOWN_CLASS, Severity::Warning),
        (REF_UNKNOWN_TOKEN, Severity::Error),
        (REF_UNKNOWN_THEME, Severity::Error),
        (REF_UNKNOWN_ICON, Severity::Error),
        (REF_UNRESOLVED_EXTERNAL, Severity::Error),
        (VALUE_BAD_FORM, Severity::Error),
        (VALUE_CYCLE, Severity::Error),
        (VALUE_UNRESOLVABLE, Severity::Error),
        (VALUE_AXIS, Severity::Error),
        (NUMBER_PRECISION, Severity::Error),
        (NUMBER_RANGE, Severity::Error),
        (ANCHOR_FRACTION_RANGE, Severity::Error),
        (ANCHOR_EMPTY_SLOT, Severity::Error),
        (ANCHOR_NAME_COLLISION, Severity::Error),
        (ANCHOR_COINCIDENT, Severity::Warning),
        (LAYOUT_CYCLE, Severity::Error),
        (LAYOUT_OVERFLOW, Severity::Warning),
        (LAYOUT_TEXT_OVERFLOW, Severity::Warning),
        (LAYOUT_CALLOUT_NO_SPACE, Severity::Warning),
        (SLOT_UNKNOWN, Severity::Error),
        (ROUTE_OVERLAP, Severity::Warning),
        (ROUTE_CROSSES_ELEMENT, Severity::Warning),
        (ROUTE_BAD_SEGMENT, Severity::Error),
        (THEME_CYCLE, Severity::Error),
        (THEME_TOKEN_CYCLE, Severity::Error),
        (THEME_BAD_SELECTOR, Severity::Error),
        (THEME_UNKNOWN_SLOT, Severity::Error),
        (THEME_NO_EFFECT, Severity::Warning),
        (THEME_UNSAFE_VALUE, Severity::Error),
        (ERD_DUPLICATE_COLUMN, Severity::Error),
        (ERD_UNKNOWN_COLUMN, Severity::Error),
        (ERD_BAD_CARDINALITY, Severity::Error),
        (MARKER_DUPLICATE, Severity::Warning),
        (MARKER_UNMATCHED, Severity::Warning),
        (SVG_UNSAFE, Severity::Error),
        (SVG_NO_BOUNDS, Severity::Error),
        (SVG_TOO_LARGE, Severity::Error),
        (META_NO_TITLE, Severity::Warning),
        (META_BAD_SOURCE, Severity::Error),
        (LIMIT_SIZE, Severity::Error),
        (LIMIT_DEPTH, Severity::Error),
        (LIMIT_ELEMENTS, Severity::Error),
        (LIMIT_CONNECTORS, Severity::Error),
        (LIMIT_STRING, Severity::Error),
        (LIMIT_WAYPOINTS, Severity::Error),
        (LIMIT_RULES, Severity::Error),
        (LIMIT_EXTENDS_DEPTH, Severity::Error),
        (LIMIT_SVG, Severity::Error),
        (LIMIT_REF_DEPTH, Severity::Error),
        (LIMIT_WORK, Severity::Error),
    ];

    /// Default severity of `code` (`Error` for unknown codes).
    #[must_use]
    pub fn default_severity(code: &str) -> Severity {
        ALL.iter()
            .find(|(c, _)| *c == code)
            .map_or(Severity::Error, |(_, s)| *s)
    }

    /// Informational exit-code mapping (INV-C4): `limit.*` is 5, any other error 3, else 0.
    #[must_use]
    pub fn exit_code(diags: &[Diagnostic]) -> u8 {
        let errors = || diags.iter().filter(|d| d.severity == Severity::Error);
        if errors().any(|d| d.code.starts_with("limit.")) {
            5
        } else if errors().next().is_some() {
            3
        } else {
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(code: &'static str, path: &str, line: Option<u32>) -> Diagnostic {
        Diagnostic::error(code, "m").at(Location::new(path).with_pos(line, line.map(|_| 1)))
    }

    #[test]
    fn json_shape_matches_contract() {
        let diag = Diagnostic::error(
            code::REF_UNKNOWN_ELEMENT,
            "Connector 'c1' targets unknown element 'webb'.",
        )
        .with_hint("Did you mean 'web'?")
        .at(Location::new("connectors.c1.to")
            .with_id("c1")
            .with_pos(Some(42), Some(11))
            .with_length(4))
        .related(Location::new("elements.web").with_pos(Some(7), None));
        let v = serde_json::to_value(&diag).unwrap();
        assert_eq!(v["code"], "ref.unknown_element");
        assert_eq!(v["severity"], "error");
        assert_eq!(v["hint"], "Did you mean 'web'?");
        assert_eq!(v["location"]["path"], "connectors.c1.to");
        assert_eq!(v["location"]["id"], "c1");
        assert_eq!(v["location"]["line"], 42);
        assert_eq!(v["location"]["column"], 11);
        assert_eq!(v["location"]["length"], 4);
        assert_eq!(v["related"][0]["path"], "elements.web");
        assert_eq!(v["related"][0]["line"], 7);
    }

    #[test]
    fn absent_fields_are_omitted() {
        let v = serde_json::to_value(Diagnostic::error(code::ID_INVALID, "x")).unwrap();
        assert!(v.get("hint").is_none());
        assert!(v.get("location").is_none());
        assert!(v.get("related").is_none());
    }

    #[test]
    fn sorted_by_line_then_path_then_code() {
        let mut v = vec![
            d("b.code", "z", Some(5)),
            d("a.code", "z", Some(5)),
            d("a.code", "a", Some(5)),
            d("a.code", "a", Some(2)),
            Diagnostic::error("a.code", "no location"),
        ];
        sort_diagnostics(&mut v);
        let got: Vec<_> = v
            .iter()
            .map(|x| (x.line(), x.path().to_string(), x.code.clone()))
            .collect();
        assert_eq!(
            got,
            vec![
                (None, String::new(), "a.code".into()),
                (Some(2), "a".into(), "a.code".into()),
                (Some(5), "a".into(), "a.code".into()),
                (Some(5), "z".into(), "a.code".into()),
                (Some(5), "z".into(), "b.code".into()),
            ]
        );
    }

    #[test]
    fn report_envelope_has_schema_version() {
        let r = ValidationReport::new(vec![]);
        let v = serde_json::to_value(&r).unwrap();
        assert_eq!(v["schema_version"], "1");
        assert_eq!(v["diagnostics"], serde_json::json!([]));
    }

    #[test]
    fn catalogue_codes_are_unique_and_warnings_flagged() {
        let mut seen = std::collections::BTreeSet::new();
        for (c, _) in code::ALL {
            assert!(seen.insert(*c), "duplicate code {c}");
        }
        assert_eq!(code::default_severity(code::SYNTAX_BOM), Severity::Warning);
        assert_eq!(code::default_severity(code::SYNTAX_TAB), Severity::Error);
        assert_eq!(
            code::default_severity(code::REF_UNKNOWN_CLASS),
            Severity::Warning
        );
    }

    #[test]
    fn exit_class_maps_limits_to_5() {
        assert_eq!(
            code::exit_code(&[Diagnostic::error(code::LIMIT_SIZE, "x")]),
            5
        );
        assert_eq!(
            code::exit_code(&[Diagnostic::error(code::ID_INVALID, "x")]),
            3
        );
        assert_eq!(
            code::exit_code(&[Diagnostic::warning(code::SYNTAX_BOM, "x")]),
            0
        );
    }

    #[test]
    fn nearest_name_within_distance_two() {
        assert_eq!(nearest(["web", "db"], "webb"), Some("web".to_string()));
        assert_eq!(nearest(["web", "db"], "zzzzzz"), None);
        assert_eq!(nearest::<[&str; 0], &str>([], "x"), None);
    }
}
