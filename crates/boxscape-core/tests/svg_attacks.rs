//! Security regressions for custom SVG (feature 010, INV-S3).
#![allow(clippy::unwrap_used, clippy::pedantic)]

use boxscape_core::svg::inspect;

fn art(body: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" viewBox=\"0 0 10 10\">{body}</svg>"
    )
}

fn refused(body: &str) -> bool {
    inspect(&art(body)).is_err()
}

#[test]
fn a_second_href_cannot_hide_a_use_of_a_use() {
    assert!(refused(
        "<defs><rect id=\"ok\" width=\"1\" height=\"1\"/><g id=\"bomb\"><use href=\"#ok\"/></g></defs><use xlink:href=\"#ok\" href=\"#bomb\"/>"
    ));
}

#[test]
fn an_xml_id_cannot_hide_a_use_of_a_use() {
    assert!(refused(
        "<defs><rect id=\"ok\" width=\"1\" height=\"1\"/><g xml:id=\"bomb\"><use href=\"#ok\"/></g></defs><use href=\"#bomb\"/>"
    ));
}

#[test]
fn filter_functions_are_refused() {
    assert!(refused(
        "<rect width=\"5\" height=\"5\" filter=\"blur(100000)\"/>"
    ));
    assert!(refused(
        "<rect width=\"5\" height=\"5\" style=\"filter: drop-shadow(1 1 9000)\"/>"
    ));
    assert!(refused(
        "<style>rect { filter: blur(9000) }</style><rect width=\"5\" height=\"5\"/>"
    ));
}

#[test]
fn honest_dashes_are_accepted() {
    for body in [
        "<path d=\"M0 0H10\" stroke=\"red\" stroke-dasharray=\"2 1\"/>",
        "<rect width=\"9\" height=\"9\" stroke=\"red\" style=\"stroke-dasharray: 1\"/>",
        "<style>path { stroke-dasharray: 3 2 }</style><path d=\"M0 5H10\" stroke=\"red\"/>",
    ] {
        assert!(!refused(body), "{body}");
    }
}

#[test]
fn too_many_dashes_are_refused_however_they_are_spelled() {
    let long = "<path d=\"M0 5H10\" stroke=\"red\"";
    let bodies = [
        format!("{long} stroke-dasharray=\"0.0001\"/>"),
        format!("{long} style=\"stroke-dasharray: 0.0001 0.0001\"/>"),
        format!("<style>path {{ stroke-dasharray: 0.0001 }}</style>{long}/>"),
        // Inherited from a group.
        format!("<g stroke-dasharray=\"0.0001\">{long}/></g>"),
        // Each fine alone, too many together.
        format!("{long} stroke-dasharray=\"0.002\"/>").repeat(10),
        // Repeated by `use`.
        format!(
            "<defs>{long} id=\"p\" stroke-dasharray=\"0.002\"/></defs>{}",
            "<use href=\"#p\"/>".repeat(10)
        ),
    ];
    for body in bodies {
        assert_eq!(
            inspect(&art(&body)).unwrap_err().code,
            "svg.too_large",
            "{body}"
        );
    }
}
