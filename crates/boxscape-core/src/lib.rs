//! Pure diagram logic for boxscape: model, validation, layout, rendering.
//!
//! This crate performs no I/O and reads no clock, environment, or RNG (INV-D2).

// `Diagnostic` is the error type throughout; boxing it everywhere would only add noise.
#![allow(clippy::result_large_err)]

pub mod canon;
pub mod diag;
pub mod error_example;
pub mod geom;
pub mod icons;
pub mod limits;
pub mod model;
pub mod render;
pub mod resolver;
pub mod schema;
pub mod skills;
pub mod spelling;
pub mod svg;
pub mod theme;
pub mod validate;
pub mod value;
pub mod yaml;

pub use limits::{Budget, Limits};
pub use model::diagram::Diagram;
pub use model::from_node::SpanTable;
pub use resolver::Resolver;
pub use yaml::{Parsed, parse};

use diag::{Diagnostic, sort_diagnostics};
use yaml::Node;

/// The result of [`load`]: the model (when interpretable), every diagnostic, and source positions.
#[derive(Debug, Clone)]
pub struct Loaded {
    /// The diagram; `None` when the document could not be interpreted at all (for example an
    /// unsupported version). When diagnostics contain errors the diagram is best-effort only.
    pub diagram: Option<Diagram>,
    /// Every diagnostic from parsing, reading, and validation, in deterministic order.
    pub diagnostics: Vec<Diagnostic>,
    /// Source positions by property path.
    pub spans: SpanTable,
    /// The parsed document tree, with comments.
    pub root: Node,
    /// The resolved themes: layer L1 rules and the merged token table.
    pub themes: theme::Resolved,
    /// The installed brand icons, when the diagram names one and the resolver supplies them.
    pub brand: Option<std::sync::Arc<icons::Library>>,
    /// The SVG files the diagram names and the resolver supplies, by path.
    pub files: std::collections::BTreeMap<String, String>,
}

impl Loaded {
    /// The SVG document of a source, if it is at hand.
    #[must_use]
    pub fn art<'a>(&'a self, source: &'a model::svg::SvgSource) -> Option<&'a str> {
        match source {
            model::svg::SvgSource::Inline(text) => Some(text),
            model::svg::SvgSource::File(path) => self.files.get(path).map(String::as_str),
        }
    }
}

impl Loaded {
    /// True when no diagnostic has error severity.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.diagnostics
            .iter()
            .all(|d| d.severity != diag::Severity::Error)
    }
}

/// Parses, reads, and validates a document, reporting every problem found in one pass.
#[must_use]
pub fn load(bytes: &[u8], limits: &Limits, resolver: &dyn Resolver) -> Loaded {
    load_with_theme(bytes, limits, resolver, false, None)
}

fn load_with_theme(
    bytes: &[u8],
    limits: &Limits,
    resolver: &dyn Resolver,
    default_theme: bool,
    render_selectors: Option<&mut theme::cascade::Selectors>,
) -> Loaded {
    let mut budget = Budget::new(limits.work);
    let parsed = yaml::parse_document(bytes, limits, &mut budget, render_selectors.is_none());
    let mut diagnostics = parsed.diagnostics;
    let mut read = model::from_node::read(&parsed.node, limits);
    let root = if render_selectors.is_none() {
        parsed.node
    } else {
        drop(parsed.node);
        Node::null()
    };
    if default_theme {
        if let Some(doc) = &mut read.diagram {
            doc.theme.clear();
        }
    }
    diagnostics.extend(read.diagnostics);
    let mut spans = read.spans;
    let mut themes = theme::Resolved::default();
    let mut brand = None;
    let mut files = std::collections::BTreeMap::new();
    if let Some(d) = &read.diagram {
        let branded = d.walk_elements().iter().any(|f| {
            f.element
                .body
                .icon()
                .is_some_and(|i| i.starts_with("brand:"))
        });
        if branded {
            brand = resolver
                .asset(icons::BRAND_ASSET)
                .and_then(|bytes| icons::open(&bytes))
                .map(std::sync::Arc::new);
        }
        let mut total = 0;
        for f in d.walk_elements() {
            let model::element::Body::Svg(model::svg::Svg {
                source: model::svg::SvgSource::File(path),
                ..
            }) = &f.element.body
            else {
                continue;
            };
            if !path.starts_with("./") || files.contains_key(path) {
                continue;
            }
            let text = resolver
                .asset(path)
                .filter(|b| b.len() <= limits.svg_bytes)
                .and_then(|b| String::from_utf8(b).ok());
            if let Some(text) = text {
                total += text.len();
                if total > limits.svg_total_bytes {
                    break;
                }
                files.insert(path.clone(), text);
            }
        }
        let (merged, theme_diags, theme_spans) =
            theme::extends::resolve(d, &spans, resolver, limits, &mut budget);
        diagnostics.extend(theme_diags);
        spans.extend(theme_spans);
        diagnostics.extend(validate::validate(
            d,
            &spans,
            &read.skipped_ids,
            &mut budget,
            limits,
            &merged.tokens,
            validate::External {
                brand: brand.as_deref(),
                files: &files,
            },
        ));
        diagnostics.extend(match render_selectors {
            Some(cache) => validate::theme::check_with(d, &merged, &spans, cache),
            None => validate::theme::check(d, &merged, &spans),
        });
        themes = merged;
    }
    spelling::annotate(&mut diagnostics);
    sort_diagnostics(&mut diagnostics);
    Loaded {
        diagram: read.diagram,
        diagnostics,
        spans,
        root,
        themes,
        brand,
        files,
    }
}

/// Crate version, exposed for `--version` and MCP server info.
#[must_use]
pub const fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_present() {
        assert_ne!(version(), "");
    }
}
