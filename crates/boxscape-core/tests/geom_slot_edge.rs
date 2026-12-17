//! Slot bands sit against the container edge (feature 005, FR-060, contracts/swim-lanes.md S5).
//! Values derived by hand: a mono glyph is 6 wide at size 10, a line 12.5 high; the test theme's `group`
//! title is `top-left` with padding 3, so its band is 12.5 + 2 x 3 = 18.5 thick.
#![allow(clippy::unwrap_used, clippy::pedantic)]

mod geom_common;

use boxscape_core::geom::resolve;
use boxscape_core::limits::Limits;
use boxscape_core::load;
use boxscape_core::resolver::InMemoryResolver;
use geom_common::THEME;

fn padded(padding: i64) -> String {
    format!(
        "theme: p\nversion: 1\nrules:\n  - select: container\n    set:\n      padding: {padding}\n"
    )
}

fn geometry(
    padding: i64,
    size: &str,
    title: &str,
) -> boxscape_core::geom::result::ResolvedGeometry {
    let doc = format!(
        "boxscape: \"0.1\"\ntitle: T\ntheme:\n  - ./t.theme.yaml\n  - ./p.theme.yaml\nelements:\n  c:\n    type: container\n    at: [0, 0]\n    anchor: [start, start]\n    size: {size}\n    slots:\n      title: {title}\n    children:\n      b:\n        type: box\n        at: [0, 0]\n        anchor: [start, start]\n        size: [10, 10]\n"
    );
    let r = InMemoryResolver::new()
        .with_theme("./t.theme.yaml", THEME)
        .with_theme("./p.theme.yaml", padded(padding));
    let l = load(doc.as_bytes(), &Limits::default(), &r);
    assert!(l.is_valid(), "{:#?}", l.diagnostics);
    resolve(&l, &Limits::default()).geometry.unwrap()
}

fn t(r: &boxscape_core::geom::result::Rect) -> (i64, i64, i64, i64) {
    (
        r.x.thousandths(),
        r.y.thousandths(),
        r.w.thousandths(),
        r.h.thousandths(),
    )
}

#[test]
fn the_title_band_starts_at_the_container_edge() {
    // padding 20: the band is (0, 0, 200, 18.5), not inside the padding; its text sits 3 in from
    // the left (padding 3) and (18.5 - 12.5) / 2 = 3 down.
    let g = geometry(20, "[200, 100]", "Hi");
    let c = &g.elements["c"];
    assert_eq!(t(&c.slots["title"].r#box), (0, 0, 200_000, 18_500));
    let text = c.slots["title"].text.as_ref().unwrap();
    assert_eq!(
        (text.at.x.thousandths(), text.at.y.thousandths()),
        (3_000, 3_000)
    );
}

#[test]
fn the_content_box_starts_at_the_larger_of_padding_and_the_band() {
    // padding 20 > band 18.5: content top 20; the other edges take the padding (20): (20, 20, 160, 60).
    let g = geometry(20, "[200, 100]", "Hi");
    assert_eq!(
        t(&g.elements["c"].content),
        (20_000, 20_000, 160_000, 60_000)
    );
    // padding 10 < band 18.5: content top 18.5, sides and bottom 10: (10, 18.5, 180, 71.5).
    let g = geometry(10, "[200, 100]", "Hi");
    assert_eq!(
        t(&g.elements["c"].content),
        (10_000, 18_500, 180_000, 71_500)
    );
}

#[test]
fn zero_padding_leaves_the_numbers_unchanged() {
    let g = geometry(0, "[200, 100]", "Hi");
    assert_eq!(
        t(&g.elements["c"].slots["title"].r#box),
        (0, 0, 200_000, 18_500)
    );
    assert_eq!(t(&g.elements["c"].content), (0, 18_500, 200_000, 81_500));
}

#[test]
fn a_fit_container_is_as_wide_as_its_title_needs_without_the_padding() {
    // "Hello world!!" is 13 glyphs = 78 wide + title padding 3 x 2 = 84; the 10-wide child plus padding
    // 20 x 2 needs only 50, so the width is 84 (not 84 + 40).
    let g = geometry(20, "[fit, fit]", "Hello world!!");
    assert_eq!(g.elements["c"].r#box.w.thousandths(), 84_000);
}
