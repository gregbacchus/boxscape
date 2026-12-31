//! Random valid diagrams for property tests, plus shuffling and line-diff helpers.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

use boxscape_core::model::{
    Body, Connector, Container, ContainerKind, Diagram, Edges, Element, Id, Label, LabelAlign,
    LabelPos, Layout, LayoutMode, PartMap, Place, Position, Scalar, Shape, Slot, Style,
};
use boxscape_core::model::{Ends, Jumps, Marker, Route, RouteStyle, Side};
use boxscape_core::value::{Amount, End, Keyword, Length, Num, Offset, Ref, Value};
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

/// The token names value forms may use; the generated diagram defines them all.
const VALUE_TOKENS: &[&str] = &["space.1", "space.2", "space.3"];

fn token_name() -> impl Strategy<Value = String> {
    prop::sample::select(VALUE_TOKENS.to_vec()).prop_map(str::to_string)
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

fn hex() -> impl Strategy<Value = String> {
    prop_oneof!["#[0-9a-f]{3}", "#[0-9a-f]{6}", "#[0-9a-f]{8}"]
}

fn color_value() -> impl Strategy<Value = Scalar> {
    prop_oneof![
        4 => hex().prop_map(Scalar::Text),
        1 => prop::sample::select(vec!["none", "transparent"]).prop_map(|s| Scalar::Text(s.to_string())),
    ]
}

fn pos_len() -> impl Strategy<Value = Scalar> {
    (1i64..40_000).prop_map(|t| Scalar::Number(Num::from_thousandths(t)))
}

/// A style property name with a value that is valid for it.
fn style_entry() -> impl Strategy<Value = (String, Scalar)> {
    let enumeration = |name: &'static str, options: &'static [&'static str]| {
        prop::sample::select(options.to_vec())
            .prop_map(move |o| (name.to_string(), Scalar::Text(o.to_string())))
    };
    prop_oneof![
        color_value().prop_map(|v| ("fill".to_string(), v)),
        color_value().prop_map(|v| ("stroke".to_string(), v)),
        color_value().prop_map(|v| ("text.color".to_string(), v)),
        non_neg().prop_map(|n| ("stroke.width".to_string(), Scalar::Number(n))),
        non_neg().prop_map(|n| ("radius".to_string(), Scalar::Number(n))),
        non_neg().prop_map(|n| ("gap".to_string(), Scalar::Number(n))),
        pos_len().prop_map(|v| ("font.size".to_string(), v)),
        pos_len().prop_map(|v| ("line.height".to_string(), v)),
        (0i64..=1000).prop_map(|t| (
            "opacity".to_string(),
            Scalar::Number(Num::from_thousandths(t))
        )),
        (1i64..=9).prop_map(|w| (
            "font.weight".to_string(),
            Scalar::Number(Num::from_thousandths(w * 100_000))
        )),
        "[A-Za-z][A-Za-z ,-]{0,12}".prop_map(|f| ("font.family".to_string(), Scalar::Text(f))),
        prop::collection::vec(non_neg().prop_map(Scalar::Number), 4..=4)
            .prop_map(|v| ("padding".to_string(), Scalar::List(v))),
        enumeration("stroke.style", &["solid", "dashed", "dotted"]),
        enumeration("text.align", &["start", "center", "end"]),
        enumeration("jump.shape", &["arc", "gap", "square"]),
    ]
}

fn style() -> impl Strategy<Value = Option<Style>> {
    prop::option::of(
        prop::collection::vec(style_entry(), 0..4).prop_map(|v| Style(v.into_iter().collect())),
    )
}

fn token_map() -> impl Strategy<Value = BTreeMap<String, Scalar>> {
    let entry = prop_oneof![
        ("color\\.[a-z][a-z0-9-]{0,5}", hex().prop_map(Scalar::Text)),
        (
            "space\\.[a-z][a-z0-9-]{0,5}",
            non_neg().prop_map(Scalar::Number)
        ),
        (
            "font\\.[a-z][a-z0-9-]{0,5}",
            "[A-Za-z][A-Za-z ,-]{0,12}".prop_map(Scalar::Text)
        ),
        ("slot\\.[a-z][a-z0-9-]{0,5}", num().prop_map(Scalar::Number)),
    ];
    prop::collection::vec(entry, 0..4).prop_map(|v| v.into_iter().collect())
}

fn rules() -> impl Strategy<Value = Vec<boxscape_core::model::Rule>> {
    let select = prop::sample::select(vec![
        "box",
        "text",
        "connector",
        "container",
        "box text",
        "box > text",
    ]);
    prop::collection::vec(
        (select, prop::collection::vec(style_entry(), 1..3)).prop_map(|(sel, set)| {
            boxscape_core::model::Rule {
                select: sel.to_string(),
                set: Style(set.into_iter().collect()),
            }
        }),
        0..3,
    )
}

/// A reference every shape accepts: the element, a side (optionally with a fraction), or its center.
fn reference(ids: Vec<Id>) -> impl Strategy<Value = Ref> {
    let anchor = prop_oneof![
        1 => Just((Vec::<&str>::new(), false)),
        4 => prop::sample::select(vec!["right", "left", "top", "bottom"]).prop_map(|s| (vec![s], true)),
        1 => Just((vec!["center"], false)),
    ];
    (
        prop::sample::select(ids),
        anchor,
        prop::option::of(0i64..=1000),
    )
        .prop_map(|(id, (parts, takes_fraction), f)| Ref {
            id,
            parts: parts.into_iter().map(str::to_string).collect(),
            fraction: f.filter(|_| takes_fraction).map(Num::from_thousandths),
        })
}

fn amount() -> impl Strategy<Value = Amount> {
    prop_oneof![
        non_neg().prop_map(Amount::Fixed),
        token_name().prop_map(Amount::Token)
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
        1 => token_name().prop_map(Value::Token),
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

fn badge_text() -> impl Strategy<Value = String> {
    "[A-Za-z0-9]{1,6}"
}

fn length() -> impl Strategy<Value = Length> {
    prop_oneof![
        num().prop_map(Length::Fixed),
        token_name().prop_map(Length::Token)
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
            prop::option::of(text()),
            prop::option::of(badge_text()),
        )
            .prop_map(|(shape, text, badge)| {
                let text = text.map(|t| PartMap::single(Position::Center, t));
                let badge = badge.map(|b| {
                    let at = *shape.badge_positions().first().unwrap();
                    PartMap::single(at, b)
                });
                Body::Box {
                    shape,
                    text,
                    badge,
                    icon: None,
                }
            }),
        text().prop_map(|text| Body::Text { text }),
    ];
    let pair = |s: BoxedStrategy<Value>| (s.clone(), s).prop_map(|(a, b)| [a, b]);
    let at = prop::option::of(pair(value(ids.clone()).boxed()));
    let place = prop::sample::select(Place::ALL.to_vec());
    let anchor = prop::option::of((place.clone(), place).prop_map(|(h, v)| [h, v]));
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
        (at, anchor, size, minmax),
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
                (at, anchor, size, minmax),
                (margin, order, z, meta, style),
            )| {
                let mut e = Element::new(body);
                e.class = class;
                e.name = name;
                e.description = description;
                e.at = at;
                e.anchor = anchor;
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
    let align = prop::sample::select(vec![LabelAlign::Start, LabelAlign::Center, LabelAlign::End]);
    (text(), pos, prop::option::of((length(), length())), align).prop_map(
        |(text, at, off, align)| Label {
            text,
            at,
            offset: off.map(|(a, b)| [a, b]),
            align,
        },
    )
}

/// Route data that is valid in every context: fixed and percent waypoints, in-range segments.
fn route() -> impl Strategy<Value = (Option<Route>, Option<Ends>, Option<Jumps>)> {
    let simple = prop_oneof![
        non_neg().prop_map(Value::Fixed),
        (0i64..=100_000).prop_map(|t| Value::Percent(Num::from_thousandths(t))),
        (any::<bool>(), non_neg()).prop_map(|(neg, n)| Value::EndRelative {
            end: if neg { End::Start } else { End::End },
            negative: neg,
            amount: Amount::Fixed(n),
        }),
    ];
    let side = prop::sample::select(Side::ALL.to_vec());
    let marker = prop::option::of(prop::sample::select(Marker::ALL.to_vec()));
    let route = (
        prop::sample::select(RouteStyle::ALL.to_vec()),
        prop::collection::vec([simple.clone(), simple.clone()], 0..3),
        prop::option::of(side.clone()),
        prop::option::of(side),
        prop::collection::btree_map(0u32..3, simple, 0..3),
    )
        .prop_map(|(style, via, exit, enter, segments)| Route {
            style,
            via,
            exit,
            enter,
            segments: if style == RouteStyle::Elbow {
                segments
            } else {
                BTreeMap::new()
            },
        });
    (
        prop::option::of(route),
        prop::option::of((marker.clone(), marker).prop_map(|(from, to)| Ends { from, to })),
        prop::option::of(prop::sample::select(Jumps::ALL.to_vec())),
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
        route(),
    )
        .prop_map(
            |(from, to, class, (name, description), labels, meta, style, (route, ends, jumps))| {
                let mut c = Connector::new(from, to);
                c.route = route;
                c.ends = ends;
                c.jumps = jumps;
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

/// A random valid diagram (already normalized).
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
                    prop::collection::vec(prop::sample::select(vec!["boxscape/default@1"]), 0..3),
                ),
                token_map(),
                rules(),
            )
        })
        .prop_map(
            |(ids, elements, conn_names, conns, (description, source, theme), tokens, styles)| {
                let mut d = Diagram::new();
                d.title = Some("Generated".to_string());
                d.description = description;
                d.source = source.map(|_| "https://example.com/source".to_string());
                d.theme = theme.into_iter().map(str::to_string).collect();
                d.styles = styles;
                d.tokens = tokens;
                for t in VALUE_TOKENS {
                    d.tokens.insert(
                        (*t).to_string(),
                        Scalar::Number(Num::from_thousandths(4000)),
                    );
                }
                let taken: BTreeSet<&Id> = ids.iter().collect();
                d.elements = ids.iter().cloned().zip(elements).collect();
                for (n, c) in conn_names.iter().zip(conns) {
                    if let Ok(id) = Id::parse(n) {
                        if !taken.contains(&id) {
                            d.connectors.insert(id, c);
                        }
                    }
                }
                nest(&mut d);
                clear_forward_refs(&mut d);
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

/// Randomly reorders every mapping's entries, except the `elements` and `children` maps, whose order is the
/// authored order of an auto-layout and is preserved (order-significant lists are left alone too).
pub fn shuffle(node: &mut Node, rng: &mut Rng) {
    shuffle_in(node, rng, false);
}

fn shuffle_in(node: &mut Node, rng: &mut Rng, ordered: bool) {
    match &mut node.kind {
        Kind::Map(entries) => {
            if !ordered {
                for i in (1..entries.len()).rev() {
                    let j = rng.below(i + 1);
                    entries.swap(i, j);
                }
            }
            for e in entries {
                let keep = matches!(e.key.as_str(), "elements" | "children");
                shuffle_in(&mut e.value, rng, keep);
            }
        }
        Kind::Seq { items, .. } => {
            for i in items {
                shuffle_in(i, rng, false);
            }
        }
        _ => {}
    }
}

/// The changed region between two texts after trimming their common prefix and suffix.
///
/// Because the region is everything between the common prefix and suffix, two edits far apart show up as a
/// large region, so small bounds on `removed` and `added` prove that a change was local.
pub struct LineDiff {
    pub removed: usize,
    pub added: usize,
}

pub fn line_diff(a: &str, b: &str) -> LineDiff {
    let a: Vec<&str> = a.lines().collect();
    let b: Vec<&str> = b.lines().collect();
    let prefix = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let suffix = a[prefix..]
        .iter()
        .rev()
        .zip(b[prefix..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    LineDiff {
        removed: a.len() - prefix - suffix,
        added: b.len() - prefix - suffix,
    }
}

/// Turns some boxes into containers (kind, slots, layout, children taken from the following element),
/// choosing by position so the shape of the result follows from the generated data.
fn nest(d: &mut Diagram) {
    let ids: Vec<Id> = d.elements.keys().cloned().collect();
    let mut i = 0;
    while i < ids.len() {
        let (Some(id), true) = (ids.get(i), i % 3 == 0) else {
            i += 1;
            continue;
        };
        let child_id = ids.get(i + 1).cloned();
        let child = child_id.as_ref().and_then(|c| d.elements.shift_remove(c));
        if let Some(el) = d.elements.get_mut(id) {
            let kind = ContainerKind::ALL[i / 3 % 4];
            let mut c = Container {
                kind,
                clip: i % 2 == 0,
                ..Container::default()
            };
            for (n, slot) in kind.slots().iter().enumerate() {
                if (i + n) % 2 == 0 {
                    c.slots
                        .insert((*slot).to_string(), Slot::Text(format!("slot {slot}")));
                }
            }
            if i % 2 == 1 {
                let mut l = Layout::new(LayoutMode::Stack);
                l.direction = Some(boxscape_core::model::container::Direction::Row);
                l.gap = Some(Length::Fixed(Num::from_thousandths(8000)));
                c.layout = Some(l);
            }
            if let (Some(cid), Some(child)) = (child_id, child) {
                c.children.insert(cid, child);
            }
            let name = el.name.clone();
            let text = match &el.body {
                Body::Box { text, .. } => text
                    .as_ref()
                    .and_then(|t| t.only_plain(Position::Center))
                    .map(str::to_string),
                _ => None,
            };
            el.body = Body::Container(c);
            el.name = name.or(text);
        }
        i += 2;
    }
}

/// Replaces relative values that point at the element itself or at later elements (in document
/// order, nested elements included) with fixed zero, so generated documents have no reference cycles.
fn clear_forward_refs(d: &mut Diagram) {
    let order: BTreeMap<Id, usize> = d
        .walk_elements()
        .iter()
        .filter_map(|f| f.id.cloned())
        .enumerate()
        .map(|(i, id)| (id, i))
        .collect();
    fn go(el: &mut Element, own: usize, order: &BTreeMap<Id, usize>) {
        for pair in [&mut el.at, &mut el.size, &mut el.min_size, &mut el.max_size] {
            let Some(p) = pair else { continue };
            for v in p.iter_mut() {
                if matches!(v, Value::Relative { target, .. } if order.get(&target.id).is_none_or(|t| *t >= own))
                {
                    *v = Value::Fixed(Num::from_thousandths(0));
                }
            }
        }
        if let Body::Container(c) = &mut el.body {
            for (cid, child) in &mut c.children {
                let me = order.get(cid).copied().unwrap_or(0);
                go(child, me, order);
            }
        }
    }
    for (id, el) in &mut d.elements {
        let me = order.get(id).copied().unwrap_or(0);
        go(el, me, &order);
    }
}
