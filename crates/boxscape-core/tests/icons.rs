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
    let found = icons::search("aws lambda", None, 5, None);
    assert_eq!(
        found.first().map(String::as_str),
        Some("aws:aws-lambda"),
        "{found:?}"
    );
    assert!(icons::search("pdf", Some("file"), 5, None).contains(&"file:pdf".to_string()));
    assert!(
        icons::search("managed identity", None, 20, None)
            .iter()
            .any(|n| n.contains("managed-identit"))
    );
    assert!(icons::search("zzzzqq", None, 5, None).is_empty());
    assert!(icons::search("", None, 5, None).is_empty());
}

#[test]
fn a_brand_icon_needs_the_installed_pack_which_the_resolver_supplies() {
    use boxscape_core::resolver::InMemoryResolver;
    use boxscape_core::{Limits, load};
    let text =
        b"boxscape: \"0.1\"\ntitle: T\n\nelements:\n  a:\n    type: icon\n    icon: brand:acme\n";
    let without = load(text, &Limits::default(), &InMemoryResolver::new());
    let d = &without.diagnostics[0];
    assert_eq!(d.code, "icon.pack_not_installed", "{d:?}");
    assert!(
        d.hint
            .as_deref()
            .unwrap()
            .contains("boxscape icons install brands")
    );

    let pack = encode(&[Icon {
        name: "acme".into(),
        keywords: String::new(),
        svg: "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1 1\"><path d=\"M0 0h1v1H0z\" fill=\"#f00\"/></svg>".into(),
    }])
    .unwrap();
    let resolver = InMemoryResolver::new().with_asset(icons::BRAND_ASSET, pack);
    let with = load(text, &Limits::default(), &resolver);
    assert!(with.diagnostics.is_empty(), "{:?}", with.diagnostics);
    let png = boxscape_core::render::png(text, &Limits::default(), &resolver, false).unwrap();
    let image = tiny_skia::Pixmap::decode_png(&png.bytes).unwrap();
    assert!(
        image
            .pixels()
            .iter()
            .any(|p| p.red() == 255 && p.green() == 0)
    );
}

#[test]
fn a_brand_drawn_in_white_falls_back_to_a_variant_that_shows() {
    let module =
        "  \"default\": `<svg><path fill=\"#fff\"/></svg>`,\n  \"mono\": `<svg><path/></svg>`\n";
    let icon = icons::from_module_on_light("a", module).unwrap();
    assert_eq!(icon.svg, "<svg><path/></svg>");
}
