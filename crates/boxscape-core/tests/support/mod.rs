//! Shared test helpers: random YAML node trees.
#![allow(dead_code)]

pub mod generate;
pub mod geom_oracle;
pub mod oracle;

use boxscape_core::yaml::{Entry, Node};
use proptest::prelude::*;

pub fn string_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        3 => "[ -~]{0,12}",
        2 => "[a-zA-Z0-9 :#,\\[\\]{}&*!|>'\"%@`~?-]{0,10}",
        1 => "[ -~\n\t\u{e9}\u{2028}\r\u{1}]{0,10}",
        2 => prop::sample::select(vec![
            "yes", "No", "on", "OFF", "null", "~", "1e3", "0777", "0x1F", ".5", "true", "12", "-1", "1.5", "",
            "a: b", "a #b", "- x", "2020-01-01", "1:30", ".inf", "-.NaN", "100% sure", "hello", "x.y",
        ]).prop_map(str::to_string),
    ]
}

pub fn key_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        4 => "[a-z][a-z0-9_-]{0,6}",
        1 => prop::sample::select(vec!["yes", "no", "on", "1", "a b", "a: b", "x.y", "n", "y", "true", "null"]).prop_map(str::to_string),
        1 => "[ -~]{1,6}".prop_filter("merge keys are rejected by the subset", |k| k != "<<"),
    ]
}

pub fn node_strategy() -> impl Strategy<Value = Node> {
    let leaf = prop_oneof![
        3 => string_strategy().prop_map(Node::string),
        2 => (-1000i32..1000).prop_map(|n| Node::raw(n.to_string())),
        1 => Just(Node::raw("true")),
        1 => Just(Node::null()),
        1 => Just(Node::map(vec![])),
        1 => Just(Node::seq(vec![])),
        1 => (0i32..99, 0i32..99).prop_map(|(a, b)| Node::flow(vec![Node::raw(a.to_string()), Node::raw(b.to_string())])),
    ];
    leaf.prop_recursive(4, 40, 5, |inner| {
        prop_oneof![
            prop::collection::vec((key_strategy(), inner.clone()), 1..5).prop_map(|kv| {
                let mut seen = std::collections::BTreeSet::new();
                Node::map(
                    kv.into_iter()
                        .filter(|(k, _)| seen.insert(k.clone()))
                        .map(|(k, v)| Entry::new(k, v))
                        .collect(),
                )
            }),
            prop::collection::vec(inner, 1..5).prop_map(Node::seq),
        ]
    })
}

pub fn doc_strategy() -> impl Strategy<Value = Node> {
    prop::collection::vec((key_strategy(), node_strategy()), 1..5).prop_map(|kv| {
        let mut seen = std::collections::BTreeSet::new();
        Node::map(
            kv.into_iter()
                .filter(|(k, _)| seen.insert(k.clone()))
                .map(|(k, v)| Entry::new(k, v))
                .collect(),
        )
    })
}
