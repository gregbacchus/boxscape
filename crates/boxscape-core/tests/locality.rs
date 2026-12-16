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

/// Applies one single-property edit to the element at `pick`.
fn edit(d: &mut Diagram, pick: usize, kind: u8, tag: &str) {
    let ids = ids(d);
    let id = ids[pick % ids.len()].clone();
    let Some(el) = d.elements.get_mut(&id) else {
        return;
    };
    match kind % 4 {
        0 => el.name = Some(format!("renamed {tag}")),
        1 => el.z = 100 + i64::try_from(tag.len()).unwrap_or(0),
        2 => el.class.push(format!("zz{tag}")),
        _ => match &mut el.body {
            Body::Box { text, .. } => *text = Some(format!("edited {tag}")),
            Body::Text { text } => *text = format!("edited {tag}"),
        },
    }
    d.normalize();
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    #[test]
    fn one_property_change_touches_at_most_three_lines(d in support::generate::diagram(), pick in 0usize..16, kind in 0u8..4) {
        let before = canonical_text(&d);
        let mut e = d.clone();
        edit(&mut e, pick, kind, "x");
        let after = canonical_text(&e);
        let diff = line_diff(&before, &after);
        prop_assert!(diff.removed + diff.added <= 3, "{} removed, {} added\n--- before\n{}\n--- after\n{}", diff.removed, diff.added, before, after);
        prop_assert!(diff.groups <= 1, "one contiguous change expected, got {}", diff.groups);
    }

    #[test]
    fn adding_or_removing_an_element_is_one_contiguous_block(d in support::generate::diagram()) {
        prop_assume!(d.elements.len() >= 2);
        let removed_id = d.elements.keys().next_back().cloned().unwrap();
        let mut smaller = d.clone();
        smaller.elements.remove(&removed_id);
        // Connectors that pointed at the element stay as they are; only element lines are compared.
        let full = canonical_text(&d);
        let less = canonical_text(&smaller);
        let diff = line_diff(&full, &less);
        prop_assert_eq!(diff.added, 0);
        prop_assert_eq!(diff.groups, 1);
        prop_assert!(diff.removed >= 2);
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
