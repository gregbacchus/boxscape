//! Random valid diagrams for property tests, plus shuffling and line-diff helpers.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

use boxscape_core::model::{
    Body, Connector, Diagram, Edges, Element, Id, Label, LabelAlign, LabelPos, Scalar, Shape, Style,
};
use boxscape_core::value::{Amount, Keyword, Length, Num, Offset, Ref, Value};
use boxscape_core::yaml::{Kind, Node};
use proptest::prelude::*;

fn num() -> impl Strategy<Value = Num> {
    (-5_000i64..50_000).prop_map(|t| Num::from_thousandths(t * if t % 7 == 0 { 1 } else { 1000 }))
}

fn non_neg() -> impl Strategy<Value = Num> {
    (0i64..40_000).prop_map(|t| Num::from_thousandths(t * if t % 5 == 0 { 1 } else { 1000 }))
}

fn text() -> impl Strategy<Value = String> {
    super::string_strategy()
}

fn name_token() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9-]{0,6}"
}

fn class_name() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9-]{0,4}"
}

fn scalar() -> impl Strategy<Value = Scalar> {
    prop_oneof![
        text().prop_map(Scalar::Text),
        num().prop_map(Scalar::Number),
        any::<bool>().prop_map(Scalar::Bool)
    ]
}

fn scalar_map() -> impl Strategy<Value = BTreeMap<String, Scalar>> {
    prop::collection::btree_map("[a-z][a-z0-9.]{0,8}", scalar(), 0..3)
}

fn style() -> impl Strategy<Value = Option<Style>> {
    prop::option::of(scalar_map().prop_map(Style))
}

fn reference(ids: Vec<Id>) -> impl Strategy<Value = Ref> {
    let parts = prop::collection::vec(
        prop::sample::select(vec!["right", "left", "top", "bottom", "centre", "top-left"]),
        0..2,
    );
    (
        prop::sample::select(ids),
        parts,
        prop::option::of(0i64..=1000),
    )
        .prop_map(|(id, parts, f)| Ref {
            id,
            parts: parts.into_iter().map(str::to_string).collect(),
            fraction: f.map(Num::from_thousandths),
        })
}

fn amount() -> impl Strategy<Value = Amount> {
    prop_oneof![
        non_neg().prop_map(Amount::Fixed),
        "[a-z][a-z0-9-]{0,5}".prop_map(Amount::Token)
    ]
}

fn value(ids: Vec<Id>) -> impl Strategy<Value = Value> {
    prop_oneof![
        3 => num().prop_map(Value::Fixed),
        1 => non_neg().prop_map(Value::Percent),
        1 => (reference(ids), prop::option::of((any::<bool>(), amount()))).prop_map(|(target, off)| Value::Relative {
            target,
            offset: off.map(|(negative, amount)| Offset { negative, amount }),
        }),
        1 => "[a-z][a-z0-9-]{0,5}".prop_map(Value::Token),
    ]
}

fn size_value(ids: Vec<Id>) -> impl Strategy<Value = Value> {
    prop_oneof![
        3 => non_neg().prop_map(Value::Fixed),
        1 => non_neg().prop_map(Value::Percent),
        1 => prop::sample::select(vec![Keyword::Fit, Keyword::Fill, Keyword::Auto]).prop_map(Value::Keyword),
        1 => reference(ids).prop_map(|target| Value::Relative { target, offset: None }),
    ]
}

fn length() -> impl Strategy<Value = Length> {
    prop_oneof![
        num().prop_map(Length::Fixed),
        "[a-z][a-z0-9-]{0,5}".prop_map(Length::Token)
    ]
}

fn edges() -> impl Strategy<Value = Edges> {
    prop_oneof![
        length().prop_map(Edges::All),
        [length(), length(), length(), length()].prop_map(Edges::Each)
    ]
}

fn element(ids: Vec<Id>) -> impl Strategy<Value = Element> {
    let body = prop_oneof![
        (
            prop::sample::select(Shape::ALL.to_vec()),
            prop::option::of(text())
        )
            .prop_map(|(shape, text)| Body::Box { shape, text }),
        text().prop_map(|text| Body::Text { text }),
    ];
    let pair = |s: BoxedStrategy<Value>| (s.clone(), s).prop_map(|(a, b)| [a, b]);
    let at = prop::option::of(pair(value(ids.clone()).boxed()));
    let size = prop::option::of(pair(size_value(ids.clone()).boxed()));
    let minmax = prop::option::of((non_neg(), non_neg(), non_neg(), non_neg())).prop_map(|o| {
        o.map(|(a, b, c, d)| {
            let (lo, hi) = ([a.min(b), c.min(d)], [a.max(b), c.max(d)]);
            (
                [Value::Fixed(lo[0]), Value::Fixed(lo[1])],
                [Value::Fixed(hi[0]), Value::Fixed(hi[1])],
            )
        })
    });
    (
        body,
        prop::collection::vec(class_name(), 0..4),
        (prop::option::of(text()), prop::option::of(text())),
        (at, size, minmax),
        (
            prop::option::of(edges()),
            -3i64..4,
            -3i64..4,
            scalar_map(),
            style(),
        ),
    )
        .prop_map(
            |(
                body,
                class,
                (name, description),
                (at, size, minmax),
                (margin, order, z, meta, style),
            )| {
                let mut e = Element::new(body);
                e.class = class;
                e.name = name;
                e.description = description;
                e.at = at;
                e.size = size;
                if let Some((lo, hi)) = minmax {
                    e.min_size = Some(lo);
                    e.max_size = Some(hi);
                }
                e.margin = margin;
                e.order = order;
                e.z = z;
                e.meta = meta;
                e.style = style;
                e
            },
        )
}

fn label() -> impl Strategy<Value = Label> {
    let pos = prop_oneof![
        Just(LabelPos::Start),
        Just(LabelPos::Mid),
        Just(LabelPos::End),
        (0i64..=1000).prop_map(|t| LabelPos::Fraction(Num::from_thousandths(t))),
    ];
    let align = prop::sample::select(vec![LabelAlign::Start, LabelAlign::Centre, LabelAlign::End]);
    (text(), pos, prop::option::of((length(), length())), align).prop_map(
        |(text, at, off, align)| Label {
            text,
            at,
            offset: off.map(|(a, b)| [a, b]),
            align,
        },
    )
}

fn connector(ids: Vec<Id>) -> impl Strategy<Value = Connector> {
    (
        reference(ids.clone()),
        reference(ids),
        prop::collection::vec(class_name(), 0..3),
        (prop::option::of(text()), prop::option::of(text())),
        prop::collection::vec(label(), 0..3),
        scalar_map(),
        style(),
    )
        .prop_map(
            |(from, to, class, (name, description), labels, meta, style)| {
                let mut c = Connector::new(from, to);
                c.class = class;
                c.name = name;
                c.description = description;
                c.labels = labels;
                c.meta = meta;
                c.style = style;
                c
            },
        )
}

/// A random valid diagram (already normalised).
pub fn diagram() -> impl Strategy<Value = Diagram> {
    prop::collection::btree_set("[a-z][a-z0-9_-]{0,5}", 1..7)
        .prop_flat_map(|names| {
            let ids: Vec<Id> = names.iter().filter_map(|n| Id::parse(n).ok()).collect();
            let n = ids.len();
            let conn_ids = prop::collection::btree_set("[a-z][a-z0-9_-]{0,5}", 0..4);
            (
                Just(ids.clone()),
                prop::collection::vec(element(ids.clone()), n..=n),
                conn_ids,
                prop::collection::vec(connector(ids), 4..=4),
                (
                    prop::option::of(text()),
                    prop::option::of(text()),
                    prop::collection::vec(
                        "[a-z]{1,6}/[a-z]{1,4}@1|\\./[a-z]{1,5}\\.theme\\.yaml",
                        0..3,
                    ),
                ),
                scalar_map(),
            )
        })
        .prop_map(
            |(ids, elements, conn_names, conns, (description, source, theme), tokens)| {
                let mut d = Diagram::new();
                d.title = Some("Generated".to_string());
                d.description = description;
                d.source = source.map(|_| "https://example.com/source".to_string());
                d.theme = theme;
                d.tokens = tokens;
                let taken: BTreeSet<&Id> = ids.iter().collect();
                d.elements = ids.iter().cloned().zip(elements).collect();
                for (n, c) in conn_names.iter().zip(conns) {
                    if let Ok(id) = Id::parse(n) {
                        if !taken.contains(&id) {
                            d.connectors.insert(id, c);
                        }
                    }
                }
                d.normalize();
                d
            },
        )
}

/// A tiny xorshift generator so shuffles are reproducible from a proptest seed.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(n.max(1)).unwrap_or(1)).unwrap_or(0)
    }
}

/// Randomly reorders every mapping's entries (order-significant lists are left alone).
pub fn shuffle(node: &mut Node, rng: &mut Rng) {
    match &mut node.kind {
        Kind::Map(entries) => {
            for i in (1..entries.len()).rev() {
                let j = rng.below(i + 1);
                entries.swap(i, j);
            }
            for e in entries {
                shuffle(&mut e.value, rng);
            }
        }
        Kind::Seq { items, .. } => {
            for i in items {
                shuffle(i, rng);
            }
        }
        _ => {}
    }
}

/// Edit script between two texts: (removed, added) line counts and the number of separate change groups.
pub struct LineDiff {
    pub removed: usize,
    pub added: usize,
    pub groups: usize,
}

pub fn line_diff(a: &str, b: &str) -> LineDiff {
    let a: Vec<&str> = a.lines().collect();
    let b: Vec<&str> = b.lines().collect();
    let (n, m) = (a.len(), b.len());
    let mut lcs = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[i][j] = if a[i] == b[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let (mut removed, mut added, mut groups) = (0, 0, 0);
    let mut in_group = false;
    while i < n || j < m {
        if i < n && j < m && a[i] == b[j] {
            in_group = false;
            i += 1;
            j += 1;
            continue;
        }
        if !in_group {
            groups += 1;
            in_group = true;
        }
        if j >= m || (i < n && lcs[i + 1][j] >= lcs[i][j + 1]) {
            removed += 1;
            i += 1;
        } else {
            added += 1;
            j += 1;
        }
    }
    LineDiff {
        removed,
        added,
        groups,
    }
}
