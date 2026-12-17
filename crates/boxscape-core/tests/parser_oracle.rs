//! Oracle test: emitter output is read identically by an independent full-YAML parser (research R1).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

mod support;

use boxscape_core::limits::Limits;
use boxscape_core::yaml::{Kind, Node, emit, parse};
use proptest::prelude::*;
use saphyr_parser::{Event, Parser, ScalarStyle};

/// A tree as the independent parser sees it.
#[derive(Debug, PartialEq)]
enum O {
    Map(Vec<(String, O)>),
    Seq(Vec<O>),
    Scalar(String),
    Null,
}

/// Parses with saphyr; panics (fails the test) if the oracle rejects the text or reads an unquoted
/// scalar that a typed YAML reader would not treat as a string.
fn oracle(text: &str, typed_ok: &dyn Fn(&str) -> bool) -> O {
    enum Frame {
        Map(Vec<(String, O)>, Option<String>),
        Seq(Vec<O>),
    }
    let mut stack: Vec<Frame> = Vec::new();
    let mut root = None;
    let done = |o: O, stack: &mut Vec<Frame>, root: &mut Option<O>| match stack.last_mut() {
        None => *root = Some(o),
        Some(Frame::Seq(v)) => v.push(o),
        Some(Frame::Map(m, key)) => match key.take() {
            Some(k) => m.push((k, o)),
            None => match o {
                O::Scalar(k) => *key = Some(k),
                other => panic!("non-scalar key {other:?} in {text:?}"),
            },
        },
    };
    for ev in Parser::new_from_str(text) {
        let (ev, span) = ev.unwrap_or_else(|e| panic!("oracle rejected {text:?}: {e}"));
        match ev {
            Event::MappingStart(..) => stack.push(Frame::Map(vec![], None)),
            Event::SequenceStart(..) => stack.push(Frame::Seq(vec![])),
            Event::MappingEnd => {
                let Some(Frame::Map(m, _)) = stack.pop() else {
                    panic!("frame")
                };
                done(O::Map(m), &mut stack, &mut root);
            }
            Event::SequenceEnd => {
                let Some(Frame::Seq(v)) = stack.pop() else {
                    panic!("frame")
                };
                done(O::Seq(v), &mut stack, &mut root);
            }
            Event::Scalar(v, style, ..) => {
                let plain = matches!(style, ScalarStyle::Plain);
                assert!(
                    !(plain && span.start.index() != span.end.index()) || typed_ok(&v),
                    "plain scalar {v:?} would be typed by another YAML reader, in {text:?}"
                );
                if plain && span.start.index() == span.end.index() {
                    done(O::Null, &mut stack, &mut root);
                } else {
                    done(O::Scalar(v.into_owned()), &mut stack, &mut root);
                }
            }
            _ => {}
        }
    }
    root.unwrap_or(O::Null)
}

/// Independent check of the YAML 1.1/1.2 implicit-typing rules: true when a *plain* scalar would
/// be read as something other than a string (null, bool, int, float, sexagesimal, date).
fn would_be_typed(v: &str) -> bool {
    let lower = v.to_ascii_lowercase();
    if ["", "~", "null", "yes", "no", "on", "off", "true", "false"].contains(&lower.as_str()) {
        return true;
    }
    let body = v.trim_start_matches(['+', '-']);
    let all = |s: &str, f: fn(char) -> bool| !s.is_empty() && s.chars().all(f);
    if body.starts_with(|c: char| c.is_ascii_digit())
        && all(body, |c| c.is_ascii_digit() || c == '_')
    {
        return true;
    }
    for (prefix, f) in [
        (
            "0x",
            (|c: char| c.is_ascii_hexdigit() || c == '_') as fn(char) -> bool,
        ),
        ("0o", |c: char| c.is_digit(8) || c == '_'),
        ("0b", |c: char| c == '0' || c == '1' || c == '_'),
    ] {
        if body.strip_prefix(prefix).is_some_and(|r| all(r, f)) {
            return true;
        }
    }
    if matches!(body.to_ascii_lowercase().as_str(), ".inf" | ".nan") {
        return true;
    }
    if (body.starts_with(|c: char| c.is_ascii_digit() || c == '.')) && body.parse::<f64>().is_ok() {
        return true;
    }
    let parts: Vec<&str> = body.split(':').collect();
    if parts.len() >= 2
        && parts.iter().all(|p| {
            p.starts_with(|c: char| c.is_ascii_digit())
                && p.chars().all(|c| c.is_ascii_digit() || c == '.')
        })
    {
        return true;
    }
    let b = body.as_bytes();
    b.len() >= 8
        && b.get(..4).is_some_and(|d| d.iter().all(u8::is_ascii_digit))
        && b.get(4) == Some(&b'-')
}

/// Plain scalars in generated trees are only numbers and `true` (raw), keys, or safe strings.
fn plain_is_safe(v: &str) -> bool {
    v.parse::<i64>().is_ok() || v == "true" || !would_be_typed(v)
}

fn to_o(n: &Node) -> O {
    match &n.kind {
        Kind::Null => O::Null,
        Kind::Scalar { value, .. } => O::Scalar(value.clone()),
        Kind::Map(e) => O::Map(e.iter().map(|x| (x.key.clone(), to_o(&x.value))).collect()),
        Kind::Seq { items, .. } => O::Seq(items.iter().map(to_o).collect()),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]

    #[test]
    fn oracle_reads_emitter_output_identically(doc in support::doc_strategy()) {
        let text = emit(&doc);
        let seen = oracle(&text, &plain_is_safe);
        prop_assert_eq!(seen, to_o(&doc), "text was {:?}", text);
    }

    #[test]
    fn own_parser_round_trips_emitter_output(doc in support::doc_strategy()) {
        let text = emit(&doc);
        let parsed = parse(text.as_bytes(), &Limits::default());
        prop_assert!(parsed.diagnostics.is_empty(), "{:?} for {:?}", parsed.diagnostics, text);
        prop_assert!(parsed.node.structure_eq(&doc), "text was {:?}", text);
        // Emitting what we parsed is a fixed point.
        prop_assert_eq!(emit(&parsed.node), text);
    }
}
