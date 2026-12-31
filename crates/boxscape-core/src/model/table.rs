//! The `table` and `entity` element types (feature 008).

use indexmap::IndexMap;
use schemars::JsonSchema;
use serde::Serialize;

use crate::model::element::Part;
use crate::model::id::Id;
use crate::model::theme::Style;
use crate::value::Length;

/// How wide a table column is.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ColumnWidth {
    /// As wide as its widest cell (default).
    #[default]
    Fit,
    /// An equal share of what the other columns leave.
    Fill,
    /// A length in diagram units; longer text wraps.
    #[serde(untagged)]
    Fixed(Length),
}

/// Horizontal alignment of a column's text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ColumnAlign {
    /// Left (default).
    #[default]
    Start,
    /// Centered.
    Center,
    /// Right.
    End,
}

impl ColumnAlign {
    /// Every alignment.
    pub const ALL: [Self; 3] = [Self::Start, Self::Center, Self::End];

    /// The file-format name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }
}

/// A table column.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Column {
    /// Header text; empty for none.
    pub header: String,
    /// Width rule; absent leaves it to the `column.width` style, else `fit`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<ColumnWidth>,
    /// Text alignment; absent leaves it to the column's `text.align` style, else `start`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align: Option<ColumnAlign>,
}

/// A cell: text, with an optional badge, classes and style.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Cell {
    /// The text and its class and style.
    #[serde(flatten)]
    pub part: Part,
    /// A short token drawn in a pill after the text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge: Option<String>,
}

/// Classes and style for one row.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct RowStyle {
    /// Classes selecting theme rules for the row.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub class: Vec<String>,
    /// Inline style.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
}

/// The schema of a cell: a string or a mapping.
#[derive(JsonSchema)]
#[allow(dead_code)]
#[serde(untagged)]
enum CellSchema {
    Text(String),
    Full {
        text: String,
        badge: Option<String>,
        class: Option<Vec<String>>,
        style: Option<Style>,
    },
}

/// A table: columns and rows of cells.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Table {
    /// Caption row above the header.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Columns by id, in authored order.
    pub columns: IndexMap<Id, Column>,
    /// Rows by id, in authored order; each maps column id to cell.
    #[serde(skip_serializing_if = "IndexMap::is_empty")]
    #[schemars(with = "IndexMap<String, IndexMap<String, CellSchema>>")]
    pub rows: IndexMap<Id, IndexMap<Id, Cell>>,
    /// Classes and style by row id.
    #[serde(rename = "row-styles", skip_serializing_if = "IndexMap::is_empty")]
    pub row_styles: IndexMap<Id, RowStyle>,
    /// A `library:name` icon drawn before the title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

/// A key marker on an entity column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Key {
    /// Primary key.
    Pk,
    /// Foreign key.
    Fk,
    /// Unique.
    Unique,
}

impl Key {
    /// Every key marker.
    pub const ALL: [Self; 3] = [Self::Pk, Self::Fk, Self::Unique];

    /// The file-format name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pk => "pk",
            Self::Fk => "fk",
            Self::Unique => "unique",
        }
    }

    /// The text drawn in the key column.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Pk => "PK",
            Self::Fk => "FK",
            Self::Unique => "UK",
        }
    }
}

/// An entity column; drawn as one row.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Attribute {
    /// The data type, free text.
    #[serde(rename = "type")]
    pub data_type: String,
    /// Key markers, sorted.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub key: Vec<Key>,
    /// Whether the value may be null; shown as `type?`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub nullable: bool,
    /// `entity.column` this column refers to; checked, never drawn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub references: Option<String>,
    /// Classes selecting theme rules for the row.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub class: Vec<String>,
    /// Inline style for the row.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
}

/// An entity of an entity-relationship diagram.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Entity {
    /// Heading; the element id when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Columns by name, in authored order.
    pub columns: IndexMap<Id, Attribute>,
    /// A `library:name` icon drawn before the title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

/// The cell column names of an entity row, for `cells.<row>.<column>`.
pub const ENTITY_CELLS: [&str; 3] = ["key", "name", "type"];
