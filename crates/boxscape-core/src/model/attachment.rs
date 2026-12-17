//! The attachment grammar `id[.target-path][.anchor][@fraction]` and the per-shape anchor catalog
//! (contracts/anchors.md). Geometry is feature 002; this is names and validity only.

use std::fmt;

use crate::diag::{Diagnostic, code};
use crate::model::element::{Body, Element, Shape};
use crate::model::id::Id;
use crate::value::{Num, Ref};

/// A named anchor on an element's outline or box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Anchor {
    /// Top side.
    Top,
    /// Right side.
    Right,
    /// Bottom side.
    Bottom,
    /// Left side.
    Left,
    /// Top-left corner.
    TopLeft,
    /// Top-right corner.
    TopRight,
    /// Bottom-left corner.
    BottomLeft,
    /// Bottom-right corner.
    BottomRight,
    /// Center.
    Center,
    /// North (ellipse and diamond family).
    N,
    /// North-east.
    Ne,
    /// East.
    E,
    /// South-east.
    Se,
    /// South.
    S,
    /// South-west.
    Sw,
    /// West.
    W,
    /// North-west.
    Nw,
    /// A point at an angle: `ellipse@degrees`.
    Ellipse,
    /// Center of a cylinder's top ellipse.
    Topcenter,
    /// Center of a cylinder's bottom ellipse.
    Bottomcenter,
    /// Center of a horizontal cylinder's left end ellipse.
    Leftcenter,
    /// Center of a horizontal cylinder's right end ellipse.
    Rightcenter,
}

impl Anchor {
    /// Every anchor name.
    pub const ALL: [Self; 22] = [
        Self::Top,
        Self::Right,
        Self::Bottom,
        Self::Left,
        Self::TopLeft,
        Self::TopRight,
        Self::BottomLeft,
        Self::BottomRight,
        Self::Center,
        Self::N,
        Self::Ne,
        Self::E,
        Self::Se,
        Self::S,
        Self::Sw,
        Self::W,
        Self::Nw,
        Self::Ellipse,
        Self::Topcenter,
        Self::Bottomcenter,
        Self::Leftcenter,
        Self::Rightcenter,
    ];

    /// The file-format name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Right => "right",
            Self::Bottom => "bottom",
            Self::Left => "left",
            Self::TopLeft => "top-left",
            Self::TopRight => "top-right",
            Self::BottomLeft => "bottom-left",
            Self::BottomRight => "bottom-right",
            Self::Center => "center",
            Self::N => "n",
            Self::Ne => "ne",
            Self::E => "e",
            Self::Se => "se",
            Self::S => "s",
            Self::Sw => "sw",
            Self::W => "w",
            Self::Nw => "nw",
            Self::Ellipse => "ellipse",
            Self::Topcenter => "top-center",
            Self::Bottomcenter => "bottom-center",
            Self::Leftcenter => "left-center",
            Self::Rightcenter => "right-center",
        }
    }

    /// The anchor with this file-format name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.as_str() == name)
    }

    /// True for the four sides, which take a `@fraction` along the side.
    #[must_use]
    pub const fn is_side(self) -> bool {
        matches!(self, Self::Top | Self::Right | Self::Bottom | Self::Left)
    }

    /// The anchors valid for an element of `shape` (box shapes) in documentation order.
    #[must_use]
    pub fn for_shape(shape: Shape) -> Vec<Self> {
        use Anchor::{
            BottomLeft, BottomRight, Bottomcenter, Center, E, Ellipse, Leftcenter, N, Ne, Nw,
            Rightcenter, S, Se, Sw, TopLeft, TopRight, Topcenter, W,
        };
        let sides = [Self::Top, Self::Right, Self::Bottom, Self::Left];
        let corners = [TopLeft, TopRight, BottomLeft, BottomRight];
        let compass = [N, Ne, E, Se, S, Sw, W, Nw];
        let mut v: Vec<Self> = sides.to_vec();
        match shape {
            Shape::Rectangle | Shape::Rounded => v.extend(corners),
            Shape::Ellipse => {
                v.extend(compass);
                v.push(Ellipse);
            }
            Shape::Diamond => v.extend([Ne, Se, Sw, Nw]),
            Shape::Cylinder => {
                v.extend(corners);
                v.extend([Topcenter, Bottomcenter]);
            }
            Shape::CylinderHorizontal => {
                v.extend(corners);
                v.extend([Leftcenter, Rightcenter]);
            }
        }
        v.push(Center);
        v
    }

    /// The rectangle family, valid on text, containers, and slots.
    #[must_use]
    pub fn rectangle() -> Vec<Self> {
        Self::for_shape(Shape::Rectangle)
    }

    /// The anchors valid on `element`.
    #[must_use]
    pub fn for_element(element: &Element) -> Vec<Self> {
        match &element.body {
            Body::Box { shape, .. } => Self::for_shape(*shape),
            _ => Self::rectangle(),
        }
    }

    /// The point of this anchor in box coordinates (thousandths of width and height, origin top-left),
    /// when it has a fixed position; `fraction` is thousandths along a side. Used to detect two
    /// spellings of one point; it is not geometry.
    #[must_use]
    pub const fn box_point(self, fraction: Option<Num>) -> Option<(i64, i64)> {
        let f = match fraction {
            Some(n) => n.thousandths(),
            None => 500,
        };
        match self {
            Self::Top | Self::N => Some((f, 0)),
            Self::Bottom | Self::S => Some((f, 1000)),
            Self::Left | Self::W => Some((0, f)),
            Self::Right | Self::E => Some((1000, f)),
            Self::TopLeft => Some((0, 0)),
            Self::TopRight => Some((1000, 0)),
            Self::BottomLeft => Some((0, 1000)),
            Self::BottomRight => Some((1000, 1000)),
            Self::Center => Some((500, 500)),
            _ => None,
        }
    }
}

/// What part of the element an attachment addresses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// The element itself.
    Element,
    /// A container slot, by name.
    Slot(String),
    /// A table row (feature 003).
    Row(String),
    /// A table cell: row, column (feature 003).
    Cell(String, String),
}

/// A parsed attachment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attachment {
    /// The element id.
    pub id: Id,
    /// The addressed part.
    pub target: Target,
    /// The anchor; `None` selects the default anchor.
    pub anchor: Option<Anchor>,
    /// The `@` suffix: a fraction along a side, or degrees for `ellipse`.
    pub fraction: Option<Num>,
}

impl Attachment {
    /// Parses an attachment string.
    ///
    /// # Errors
    /// `value.bad_form` and `id.invalid` for text that is not an attachment.
    pub fn parse(text: &str) -> Result<Self, Diagnostic> {
        Self::from_ref(&Ref::parse(text)?)
    }

    /// Splits a parsed reference into target path and anchor.
    ///
    /// # Errors
    /// `value.bad_form` for a malformed `rows.` or `cells.` path.
    pub fn from_ref(r: &Ref) -> Result<Self, Diagnostic> {
        let mut parts: Vec<&str> = r.parts.iter().map(String::as_str).collect();
        let anchor = parts.last().and_then(|p| Anchor::from_name(p));
        if anchor.is_some() {
            parts.pop();
        }
        let bad = || {
            Diagnostic::coded(
                code::VALUE_BAD_FORM,
                format!("'{r}' is not a valid attachment."),
            )
            .with_hint("Write id, id.anchor, id.slot.anchor, id.rows.row-id.anchor, or id.anchor@fraction.")
        };
        let target = match parts.as_slice() {
            [] => Target::Element,
            ["rows", row] => Target::Row((*row).to_string()),
            ["cells", row, col] => Target::Cell((*row).to_string(), (*col).to_string()),
            ["rows" | "cells", ..] => return Err(bad()),
            [slot] => Target::Slot((*slot).to_string()),
            _ => return Err(bad()),
        };
        Ok(Self {
            id: r.id.clone(),
            target,
            anchor,
            fraction: r.fraction,
        })
    }
}

impl fmt::Display for Attachment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.id)?;
        match &self.target {
            Target::Element => {}
            Target::Slot(s) => write!(f, ".{s}")?,
            Target::Row(r) => write!(f, ".rows.{r}")?,
            Target::Cell(r, c) => write!(f, ".cells.{r}.{c}")?,
        }
        if let Some(a) = self.anchor {
            write!(f, ".{}", a.as_str())?;
        }
        if let Some(n) = self.fraction {
            write!(f, "@{n}")?;
        }
        Ok(())
    }
}
