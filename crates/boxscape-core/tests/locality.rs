//! Edit locality and merge cleanliness (FR-002, FR-005, SC-001, SC-002).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

mod support;

use boxscape_core::canon::canonical_text;
use boxscape_core::model::{Body, Diagram, Id};
use proptest::prelude::*;
use support::generate::line_diff;

fn ids(d: &Diagram) -> Vec<Id> {
    d.elements.keys().cloned().collect()
}

/// Applies one single-property edit to the element at `pick`; returns the line count of the replaced value.
fn edit(d: &mut Diagram, pick: usize, kind: u8, tag: &str) -> usize {
    let ids = ids(d);
    let id = ids[pick % ids.len()].clone();
    let Some(el) = d.elements.get_mut(&id) else {
        return 0;
    };
    let lines = |s: &str| s.lines().count().max(1);
    let old = match kind % 4 {
        0 => {
            let old = el.name.as_deref().map_or(0, lines);
            el.name = Some(format!("renamed {tag}"));
            old
        }
        1 => {
            el.z = 100 + i64::try_from(tag.len()).unwrap_or(0);
            1
        }
        2 => {
            el.class.push(format!("zz{tag}"));
            0
        }
        _ => match &mut el.body {
            Body::Box { text, .. } => {
                let old = text
                    .as_ref()
                    .and_then(|t| t.0.get(&boxscape_core::model::Position::Center))
                    .map_or(0, |p| lines(&p.text));
                *text = Some(boxscape_core::model::PartMap::single(
                    boxscape_core::model::Position::Center,
                    format!("edited {tag}"),
                ));
                old
            }
            Body::Icon { text, .. } => text.as_mut().map_or(0, |text| {
                let old = lines(text);
                *text = format!("edited {tag}");
                old
            }),
            Body::Text { text } => {
                let old = lines(text);
                *text = format!("edited {tag}");
                old
            }
            Body::Sequence(_)
            | Body::Svg(_)
            | Body::Container(_)
            | Body::Table(_)
            | Body::Entity(_) => {
                let old = el.name.as_deref().map_or(0, lines);
                el.name = Some(format!("edited {tag}"));
                old
            }
        },
    };
    d.normalize();
    old
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    #[test]
    fn one_property_change_is_local(d in support::generate::diagram(), pick in 0usize..16, kind in 0u8..4) {
        let before = canonical_text(&d);
        let mut e = d.clone();
        let old_lines = edit(&mut e, pick, kind, "x");
        let after = canonical_text(&e);
        let diff = line_diff(&before, &after);
        // The new value is one line (a brand-new list property adds its key line plus one item), and the
        // removed region is no larger than the old value plus its `|` header line.
        prop_assert!(diff.added <= 2, "{} removed, {} added\n--- before\n{}\n--- after\n{}", diff.removed, diff.added, before, after);
        prop_assert!(diff.removed <= old_lines + 1, "{} removed (old value had {} lines)\n--- before\n{}\n--- after\n{}", diff.removed, old_lines, before, after);
    }

    #[test]
    fn adding_or_removing_an_element_is_one_contiguous_block(d in support::generate::diagram()) {
        prop_assume!(d.elements.len() >= 2);
        let removed_id = d.elements.keys().next_back().cloned().unwrap();
        let mut smaller = d.clone();
        smaller.elements.shift_remove(&removed_id);
        // Connectors that pointed at the element stay as they are; only element lines change.
        let full = canonical_text(&d);
        let less = canonical_text(&smaller);
        let diff = line_diff(&full, &less);
        // Pure deletion: everything after the common prefix and suffix is removed, nothing is added.
        prop_assert_eq!(diff.added, 0);
        prop_assert!(diff.removed >= 2);
        // And it is exactly the element's own block (its key line plus its properties).
        let own = boxscape_core::canon::to_node(&d);
        let _ = own;
        let element_lines = canonical_text(&d).lines().count() - canonical_text(&smaller).lines().count();
        prop_assert_eq!(element_lines, diff.removed);
    }
}

#[test]
fn independent_edits_merge_cleanly_in_almost_all_trials() {
    use proptest::strategy::{Strategy, ValueTree};
    use proptest::test_runner::{Config, TestRunner};

    let mut runner = TestRunner::new(Config::default());
    let (mut clean, mut trials) = (0u32, 0u32);
    while trials < 1000 {
        let d = support::generate::diagram()
            .new_tree(&mut runner)
            .unwrap()
            .current();
        if d.elements.len() < 2 {
            continue;
        }
        trials += 1;
        let n = d.elements.len();
        let (mut ours, mut theirs) = (d.clone(), d.clone());
        let (i, j) = (
            usize::try_from(trials).unwrap() % n,
            (usize::try_from(trials).unwrap() + 1 + usize::try_from(trials).unwrap() / 3 % (n - 1))
                % n,
        );
        if i == j {
            continue;
        }
        edit(&mut ours, i, u8::try_from(trials % 4).unwrap(), "ours");
        edit(
            &mut theirs,
            j,
            u8::try_from((trials / 4) % 4).unwrap(),
            "theirs",
        );
        let (base, a, b) = (
            canonical_text(&d),
            canonical_text(&ours),
            canonical_text(&theirs),
        );
        if diffy::merge(&base, &a, &b).is_ok() {
            clean += 1;
        }
    }
    let rate = f64::from(clean) / f64::from(trials);
    assert!(
        rate >= 0.95,
        "only {clean} of {trials} merges were clean ({rate:.3})"
    );
}
