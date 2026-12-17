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
    ("boxscape/default@1", 0x7e37_992d_48b4_41c0),
    ("boxscape/compact@1", 0x07e7_90b8_8ca5_e17e),
    ("boxscape/vivid@1", 0x7697_8cec_96eb_015f),
    ("boxscape/night@1", 0xe54f_f6ed_94ee_a23b),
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
            "{name} changed: edit the theme deliberately and refresh this hash (themes are edited in place while the product is in development)"
        );
    }
}
