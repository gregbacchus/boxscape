//! The `svg` element: custom art with named anchors (feature 010).

use indexmap::IndexMap;
use schemars::JsonSchema;
use serde::Serialize;

use crate::model::id::Id;
use crate::value::Num;

/// Where the art comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum SvgSource {
    /// The SVG document itself.
    Inline(String),
    /// A `./` path beside the diagram, read by the caller.
    File(String),
}

/// How the art takes the element's box.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum SvgFit {
    /// Keeps the proportions, centered.
    #[default]
    Contain,
    /// Fills the box.
    Stretch,
}

/// Custom art.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Svg {
    /// The art.
    pub source: SvgSource,
    /// How it is scaled.
    #[serde(skip_serializing_if = "is_contain")]
    pub fit: SvgFit,
    /// Named points in `viewBox` coordinates, for connectors.
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    #[schemars(with = "std::collections::BTreeMap<String, [f64; 2]>")]
    pub anchors: IndexMap<Id, [Num; 2]>,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_contain(f: &SvgFit) -> bool {
    *f == SvgFit::Contain
}
