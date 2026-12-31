//! The diagram model: typed data read from the document tree and written back canonically.

pub mod attachment;
pub mod callout;
pub mod connector;
pub mod container;
pub mod diagram;
pub mod element;
pub mod from_node;
pub mod id;
pub mod sequence;
pub mod svg;
pub mod table;
pub mod theme;

pub use connector::{
    Cardinalities, Cardinality, Connector, Ends, Jumps, Label, LabelAlign, LabelPos, Marker,
    Notation, Route, RouteStyle, Side,
};
pub use container::{Container, ContainerKind, Layout, LayoutMode, Slot};
pub use diagram::{Canvas, CanvasSize, Diagram, FORMAT_VERSION};
pub use element::{Body, Edges, Element, Part, PartMap, Place, Position, Shape};
pub use id::Id;
pub use table::{Attribute, Cell, Column, ColumnAlign, ColumnWidth, Entity, Key, RowStyle, Table};
pub use theme::{Rule, Scalar, Style};
