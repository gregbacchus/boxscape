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
fn dash_patterns_are_refused_but_none_is_not() {
    let path = "<path d=\"M0 0H9\" stroke=\"red\"";
    assert!(refused(&format!("{path} stroke-dasharray=\"0.001\"/>")));
    assert!(refused(&format!(
        "{path} style=\"Stroke-Dasharray: 0.001\"/>"
    )));
    assert!(refused("<style>path { stroke-dasharray: 1 }</style>"));
    assert!(!refused(&format!("{path} stroke-dasharray=\"none\"/>")));
}
