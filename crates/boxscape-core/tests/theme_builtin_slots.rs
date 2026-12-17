//! Built-in themes define a layout for every slot of every container kind, and only for valid slots.
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::limits::Limits;
use boxscape_core::model::ContainerKind;
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::theme::BUILTIN;

#[test]
fn builtin_themes_cover_every_slot_exactly() {
    for (name, _) in BUILTIN {
        let doc = format!("boxscape: \"0.1\"\ntitle: T\ntheme:\n  - {name}\n");
        let l = boxscape_core::load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
        assert!(l.diagnostics.is_empty(), "{name}: {:?}", l.diagnostics);
        let theme = l
            .themes
            .themes
            .iter()
            .find(|t| t.reference == *name)
            .unwrap();
        if !name.starts_with("boxscape/default@") {
            // Overrides are token-only (contracts/builtin-themes.md rule 3).
            assert!(theme.doc.containers.is_empty(), "{name}");
            continue;
        }
        for kind in ContainerKind::ALL {
            let slots = theme
                .doc
                .containers
                .get(kind.as_str())
                .unwrap_or_else(|| panic!("{name} lacks {}", kind.as_str()));
            let mut have: Vec<&str> = slots.keys().map(String::as_str).collect();
            have.sort_unstable();
            let mut want: Vec<&str> = kind.slots().to_vec();
            want.sort_unstable();
            assert_eq!(have, want, "{name} {}", kind.as_str());
        }
        assert_eq!(theme.doc.containers.len(), ContainerKind::ALL.len());
    }
}
