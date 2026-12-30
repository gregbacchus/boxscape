//! Feature 010: icons.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::icons::{self, Icon, decode, encode};

#[test]
fn a_pack_round_trips_and_keeps_svg_bytes() {
    let list = vec![Icon {
        name: "a".into(),
        keywords: "one two".into(),
        svg: "<svg>\n \"x\" </svg>".into(),
    }];
    assert_eq!(decode(&encode(&list).unwrap()).unwrap(), list);
}

#[test]
fn bundled_libraries_resolve_names_without_their_prefix() {
    for name in [
        "aws:aws-lambda",
        "azure:entra-managed-identities",
        "lucide:globe",
        "gcp:cloud-run",
        "k8s:pod",
    ] {
        assert!(icons::find(name).is_ok(), "{name}");
    }
}

#[test]
fn an_unknown_name_suggests_close_ones() {
    let e = icons::find("lucide:glob").unwrap_err();
    assert!(e.suggestions.contains(&"lucide:globe".to_string()), "{e:?}");
    assert!(icons::find("nope:x").is_err());
    assert!(icons::find("globe").is_err());
}
