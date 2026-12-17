//! Comments survive canonicalisation, attached to their node; comments of deleted nodes are dropped (FR-001b).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::canon::canonicalize;
use boxscape_core::limits::Limits;
use boxscape_core::load;
use boxscape_core::resolver::InMemoryResolver;

fn canon(src: &str) -> String {
    let l = load(src.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    canonicalize(&l).unwrap()
}

#[test]
fn leading_and_trailing_comments_move_with_their_node() {
    let src = "\
# The document
boxscape: \"0.1\"
title: T # trailing on title

elements:
  # Second by id, first in the file
  web:
    type: box
    text: Web  # the web tier
  # About api
  api:
    type: box
    z: 2 # on top
";
    let out = canon(src);
    let want = "\
# The document
boxscape: \"0.1\"
title: T # trailing on title

elements:
  # About api
  api:
    type: box
    z: 2 # on top
  # Second by id, first in the file
  web:
    type: box
    text: Web # the web tier
";
    assert_eq!(out, want);
}

#[test]
fn comment_text_is_never_altered() {
    let src = "boxscape: \"0.1\"\ntitle: T\n#   spaced   and  odd #  text \nelements:\n  a:\n    type: box\n";
    let out = canon(src);
    assert!(out.contains("#   spaced   and  odd #  text"), "{out}");
}

#[test]
fn comments_of_deleted_nodes_are_dropped() {
    // The second element is invalid-free but a comment above a *removed* property has no node to follow.
    let src = "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n    # about order\n    order: 0\n";
    let out = canon(src);
    // `order: 0` is the default, so the property is not written and its comment goes with it.
    assert!(!out.contains("about order"), "{out}");
}

#[test]
fn comments_on_sorted_list_items_follow_the_item() {
    let src = "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n    class:\n      # about zed\n      - zed\n      # about alpha\n      - alpha\n";
    let out = canon(src);
    let alpha = out.find("about alpha").unwrap();
    let zed = out.find("about zed").unwrap();
    assert!(alpha < zed, "{out}");
    assert!(out.contains("# about alpha\n      - alpha"), "{out}");
}

#[test]
fn trailing_document_comments_are_kept() {
    let out = canon("boxscape: \"0.1\"\ntitle: T\n# the end\n");
    assert!(out.ends_with("# the end\n"), "{out}");
}
