//! Built-in themes are immutable per version (FR-020a): any change to their text must fail here.
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::theme::BUILTIN;

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

const PINNED: &[(&str, u64)] = &[
    ("boxscape/default@1", 0x0cf8_c1cc_7496_cd9a),
    ("boxscape/compact@1", 0xe549_be15_b55e_dbdc),
    ("boxscape/default@2", 0xdbd9_95b1_cb70_5053),
    ("boxscape/compact@2", 0x43ca_a1a2_93fb_6934),
    ("boxscape/vivid@1", 0x070f_8620_10f8_bfff),
    ("boxscape/night@1", 0x45b5_e5f9_64b8_1c83),
];

#[test]
fn builtin_theme_text_never_changes() {
    assert_eq!(BUILTIN.len(), PINNED.len());
    for (name, text) in BUILTIN {
        let pinned = PINNED
            .iter()
            .find(|(n, _)| n == name)
            .unwrap_or_else(|| panic!("{name} is not pinned"))
            .1;
        assert_eq!(
            fnv1a(text.as_bytes()),
            pinned,
            "{name} changed: publish a new @N instead of editing @1"
        );
    }
}
