//! Feature 010, story 4: custom SVG objects.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::canon;
use boxscape_core::geom::resolve;
use boxscape_core::geom::result::Rect;
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Limits, Loaded, load};

const ART: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"10 10 100 50\" width=\"7\" height=\"7\"><rect x=\"10\" y=\"10\" width=\"100\" height=\"50\" fill=\"#ff0000\"/></svg>";

fn doc(elements: &str) -> String {
    format!("boxscape: \"0.1\"\ntitle: T\n\nelements:\n{elements}")
}

fn art(extra: &str) -> String {
    doc(&format!(
        "  a:\n    type: svg\n    source:\n      inline: |\n        {ART}\n{extra}"
    ))
}

fn read(text: &str) -> Loaded {
    load(
        text.as_bytes(),
        &Limits::default(),
        &InMemoryResolver::new(),
    )
}

fn first_code(body: &str) -> String {
    let text = doc(&format!(
        "  a:\n    type: svg\n    source:\n      inline: |\n        {body}\n"
    ));
    read(&text)
        .diagnostics
        .first()
        .map(|d| d.code.to_string())
        .unwrap_or_default()
}

fn r(r: Rect) -> [i64; 4] {
    [r.x, r.y, r.w, r.h].map(boxscape_core::value::Num::thousandths)
}

#[test]
fn the_view_box_gives_the_size_and_anchors_keep_their_place() {
    let text = art(
        "    size: [200, 200]\n    anchors:\n      port: [60, 60]\n  b:\n    type: svg\n    source:\n      file: ./x.svg\n    at: [400, 0]\nconnectors:\n  c:\n    from: a.port\n    to: b\n",
    );
    let resolver = InMemoryResolver::new().with_asset("./x.svg", ART.as_bytes().to_vec());
    let loaded = load(text.as_bytes(), &Limits::default(), &resolver);
    assert!(loaded.diagnostics.is_empty(), "{:?}", loaded.diagnostics);
    let g = resolve(&loaded, &Limits::default()).geometry.unwrap();
    let (a, b) = (r(g.elements["a"].abs), r(g.elements["b"].abs));
    assert_eq!([b[2], b[3]], [100_000, 50_000]);
    // Contain: 100 x 50 in 200 x 200 is scaled by 2 and centered, so it starts 50 down.
    let port = g.elements["a"].anchors["port"];
    assert_eq!(
        [port.x.thousandths() - a[0], port.y.thousandths() - a[1]],
        [100_000, 150_000]
    );
    assert_eq!(g.connectors["c"].start.point, port);
    let png =
        boxscape_core::render::png(text.as_bytes(), &Limits::default(), &resolver, false).unwrap();
    let image = tiny_skia::Pixmap::decode_png(&png.bytes).unwrap();
    assert!(
        image
            .pixels()
            .iter()
            .filter(|p| p.red() == 255 && p.green() == 0)
            .count()
            > 20_000
    );
}

#[test]
fn canonical_form_round_trips() {
    let text = art("    fit: stretch\n    anchors:\n      port: [60, 60]\n");
    let loaded = read(&text);
    assert!(loaded.diagnostics.is_empty(), "{:?}", loaded.diagnostics);
    assert_eq!(canon::canonicalize(&loaded).unwrap(), text);
}

#[test]
fn unsafe_and_unusable_art_is_rejected() {
    let open = "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:x=\"http://www.w3.org/1999/xlink\" viewBox=\"0 0 1 1\">";
    for body in [
        format!("{open}<script>1</script></svg>"),
        format!("{open}<rect onload=\"x\"/></svg>"),
        format!("{open}<image x:href=\"http://e/x.png\"/></svg>"),
        format!("{open}<rect fill=\"url(http://e/#a)\"/></svg>"),
        format!("{open}<style>@import 'x';</style></svg>"),
        format!("{open}<g id=\"a\"><use href=\"#b\"/></g><use href=\"#a\"/></svg>"),
        format!("{open}<text>hi</text></svg>"),
    ] {
        assert_eq!(first_code(&body), "svg.unsafe", "{body}");
    }
    assert_eq!(
        first_code("<svg xmlns=\"http://www.w3.org/2000/svg\"/>"),
        "svg.no_bounds"
    );
    assert_eq!(first_code("<svg"), "value.bad_form");
    assert_eq!(
        first_code("<!DOCTYPE svg [<!ENTITY a \"b\">]><svg/>"),
        "value.bad_form"
    );
    let deep = format!("{open}{}{}</svg>", "<g>".repeat(2000), "</g>".repeat(2000));
    assert_eq!(first_code(&deep), "svg.too_large");
}

#[test]
fn a_missing_file_and_a_reserved_anchor_name_are_errors() {
    let text = doc("  a:\n    type: svg\n    source:\n      file: ./no.svg\n");
    assert_eq!(read(&text).diagnostics[0].code, "ref.unresolved_external");
    let text = art("    anchors:\n      top: [0, 0]\n");
    assert_eq!(read(&text).diagnostics[0].code, "anchor.name_collision");
}

#[test]
fn depth_cannot_be_hidden_in_comments_or_attributes() {
    let open = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1 1\">";
    let level = "<g a=\"/>\"><!-- </g></g> -->";
    let deep = format!("{open}{}{}</svg>", level.repeat(600), "</g>".repeat(600));
    assert_eq!(first_code(&deep), "svg.too_large");
}
