//! The parsed document tree: maps, sequences, and scalars with spans and comments.

/// A source position (1-based line and column in characters).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Span {
    /// 1-based line, or 0 when the node was built in memory.
    pub line: u32,
    /// 1-based column in characters.
    pub column: u32,
    /// Length in characters.
    pub length: u32,
}

/// How a scalar was written, or how it should be written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Plain (unquoted) scalar, emitted verbatim.
    Plain,
    /// Single-quoted scalar.
    Single,
    /// Double-quoted scalar.
    Double,
    /// Literal block scalar (`|`).
    Literal,
    /// A string whose style the emitter chooses (quoting anything ambiguous).
    Auto,
}

/// The shape of a node.
#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    /// An empty value (`key:` with nothing after it).
    Null,
    /// A scalar; never typed by the parser.
    Scalar {
        /// The decoded text.
        value: String,
        /// How it was (or should be) written.
        style: Style,
    },
    /// A mapping with entries in document order.
    Map(Vec<Entry>),
    /// A sequence. `flow` marks a short flow pair such as `[120, 40]`.
    Seq {
        /// The items.
        items: Vec<Node>,
        /// Whether it is written in flow style.
        flow: bool,
    },
}

/// One `key: value` mapping entry.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// The key text.
    pub key: String,
    /// Where the key was written.
    pub key_span: Span,
    /// The value.
    pub value: Node,
}

impl Entry {
    /// An entry built in memory.
    #[must_use]
    pub fn new(key: impl Into<String>, value: Node) -> Self {
        Self {
            key: key.into(),
            key_span: Span::default(),
            value,
        }
    }
}

/// A document node with its source span and attached comments.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    /// The shape.
    pub kind: Kind,
    /// Where it was written.
    pub span: Span,
    /// Full-line comments directly above it (text after `#`, unaltered).
    pub leading: Vec<String>,
    /// A comment on the same line (text after `#`, unaltered).
    pub trailing: Option<String>,
    /// Comments after the last node of the document (root only).
    pub footer: Vec<String>,
    /// Set when the parser already reported a problem here and substituted an empty value, so later
    /// passes stay quiet instead of reporting a second, derived problem.
    pub invalid: bool,
}

impl Node {
    fn of(kind: Kind) -> Self {
        Self {
            kind,
            span: Span::default(),
            leading: Vec::new(),
            trailing: None,
            footer: Vec::new(),
            invalid: false,
        }
    }

    /// An empty value.
    #[must_use]
    pub fn null() -> Self {
        Self::of(Kind::Null)
    }

    /// A string scalar; the emitter quotes it whenever another YAML reader could misread it.
    #[must_use]
    pub fn string(s: impl Into<String>) -> Self {
        Self::of(Kind::Scalar {
            value: s.into(),
            style: Style::Auto,
        })
    }

    /// A scalar emitted verbatim (numbers and booleans).
    #[must_use]
    pub fn raw(s: impl Into<String>) -> Self {
        Self::of(Kind::Scalar {
            value: s.into(),
            style: Style::Plain,
        })
    }

    /// A string scalar that is always written double-quoted (used where the format mandates quotes).
    #[must_use]
    pub fn quoted(s: impl Into<String>) -> Self {
        Self::of(Kind::Scalar {
            value: s.into(),
            style: Style::Double,
        })
    }

    /// A mapping.
    #[must_use]
    pub fn map(entries: Vec<Entry>) -> Self {
        Self::of(Kind::Map(entries))
    }

    /// A block sequence.
    #[must_use]
    pub fn seq(items: Vec<Self>) -> Self {
        Self::of(Kind::Seq { items, flow: false })
    }

    /// A short flow sequence (`[a, b]`).
    #[must_use]
    pub fn flow(items: Vec<Self>) -> Self {
        Self::of(Kind::Seq { items, flow: true })
    }

    /// The value of `key` when this node is a mapping.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Self> {
        match &self.kind {
            Kind::Map(entries) => entries.iter().find(|e| e.key == key).map(|e| &e.value),
            _ => None,
        }
    }

    /// Structural equality: same shape, keys, and scalar text; ignores spans, styles, and comments.
    #[must_use]
    pub fn structure_eq(&self, other: &Self) -> bool {
        match (&self.kind, &other.kind) {
            (Kind::Null, Kind::Null) => true,
            (Kind::Scalar { value: a, .. }, Kind::Scalar { value: b, .. }) => a == b,
            (Kind::Map(a), Kind::Map(b)) => {
                a.len() == b.len()
                    && a.iter()
                        .zip(b)
                        .all(|(x, y)| x.key == y.key && x.value.structure_eq(&y.value))
            }
            (Kind::Seq { items: a, .. }, Kind::Seq { items: b, .. }) => {
                a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.structure_eq(y))
            }
            _ => false,
        }
    }
}
