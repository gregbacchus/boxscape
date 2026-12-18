//! An unsized cylinder in an auto-layout parent resolves (regression: it raised `layout.cycle`
//! because its cap depends on its width, which came from the parent's arrangement).
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::pedantic)]

mod geom_common;

use geom_common::geo_raw;

#[test]
fn an_unsized_cylinder_in_the_root_row_resolves() {
    let g = geo_raw("elements:\n  db:\n    type: box\n    shape: cylinder\n    text: Database\n");
    let r = &g.elements["db"].abs;
    assert!(r.w.thousandths() > 0);
    assert!(r.h.thousandths() > 0);
}

#[test]
fn an_unsized_horizontal_cylinder_in_a_container_resolves() {
    let g = geo_raw(
        "elements:\n  g:\n    type: container\n    children:\n      q:\n        type: box\n        shape: cylinder-horizontal\n        text: Queue\n",
    );
    assert!(g.elements["q"].abs.w.thousandths() > 0);
}
