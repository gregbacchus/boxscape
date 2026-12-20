//! The restricted YAML subset: parser, tree, and canonical emitter (contracts/yaml-subset.md).

mod emitter;
mod lexer;
mod node;
mod parser;

pub use emitter::emit;
pub use node::{Entry, Kind, Node, Span, Style};
pub(crate) use parser::parse_document;
pub use parser::{Parsed, parse, parse_with};
