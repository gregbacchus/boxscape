//! Result types serialize in the documented shape (data-model.md; INV-C3, INV-D1).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

use boxscape_core::geom::result::{
    Attachment, ConnectorGeometry, Hop, Point, Rect, Resolution, ResolvedGeometry, Segment,
};
use boxscape_core::model::connector::Side;
use boxscape_core::value::Num;

fn n(v: i64) -> Num {
    Num::from_thousandths(v * 1000)
}

#[test]
fn a_failed_resolution_has_diagnostics_and_no_geometry() {
    let r = Resolution::failed(Vec::new());
    let j = serde_json::to_string(&r).unwrap();
    assert_eq!(j, r#"{"schema_version":"1","diagnostics":[]}"#);
}

#[test]
fn geometry_comes_after_the_version_and_maps_are_ordered_by_id() {
    let rect = Rect {
        x: n(0),
        y: n(0),
        w: n(10),
        h: n(5),
    };
    let mut g = ResolvedGeometry::empty(rect);
    let att = |x| Attachment {
        point: Point { x: n(x), y: n(0) },
        side: Side::Right,
        fraction: Num::from_thousandths(500),
        spaced: false,
    };
    for id in ["b", "a"] {
        g.connectors.insert(
            id.to_string(),
            ConnectorGeometry {
                owner: "root".into(),
                start: att(0),
                end: att(5),
                path: vec![Segment {
                    from: Point { x: n(0), y: n(0) },
                    to: Point { x: n(5), y: n(0) },
                }],
                curve: None,
                hops: vec![Hop::new(0, n(1), n(2), n(6), "arc", false)],
                corners: Vec::new(),
                markers: Default::default(),
                labels: Vec::new(),
            },
        );
    }
    let j = serde_json::to_string(&Resolution::succeeded(g, Vec::new())).unwrap();
    assert!(j.starts_with(r#"{"schema_version":"1","geometry":{"canvas":{"x":0,"y":0,"w":10,"h":5},"elements":{},"connectors":{"a":"#), "{j}");
    assert!(j.find(r#""a":"#) < j.find(r#""b":"#));
    assert!(j.contains(r#""fraction":0.5,"spaced":false"#), "{j}");
    assert!(j.contains(r#""merged":false"#), "{j}");
    assert!(
        !j.contains("corners"),
        "an empty corners list is omitted: {j}"
    );
}
