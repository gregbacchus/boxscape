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
        "ai:agent",
        "ai:mcp-server",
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

#[test]
fn a_file_type_resolves_and_an_extension_suggests_it() {
    assert!(icons::find("file:pdf").is_ok());
    assert!(icons::find("file:typescript").is_ok());
    for (wrong, right) in [("file:rs", "file:rust"), ("file:ts", "file:typescript")] {
        let e = icons::find(wrong).unwrap_err();
        assert_eq!(
            e.suggestions.first().map(String::as_str),
            Some(right),
            "{e:?}"
        );
    }
}

#[test]
fn search_matches_names_and_keywords_best_first() {
    let found = icons::search("aws lambda", None, 5);
    assert_eq!(
        found.first().map(String::as_str),
        Some("aws:aws-lambda"),
        "{found:?}"
    );
    assert!(icons::search("pdf", Some("file"), 5).contains(&"file:pdf".to_string()));
    assert!(
        icons::search("managed identity", None, 20)
            .iter()
            .any(|n| n.contains("managed-identit"))
    );
    assert!(icons::search("zzzzqq", None, 5).is_empty());
    assert!(icons::search("", None, 5).is_empty());
}
