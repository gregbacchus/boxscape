//! SC-006: skills lookups are fast. Ignored by default; run with
//! `cargo test --release -p boxscape-core --test skills_perf -- --ignored`.
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use std::time::{Duration, Instant};

use boxscape_core::skills::{
    self,
    examples::{FindOptions, find},
    install::{Mode, Options, TargetState, plan},
};

fn under(limit: Duration, what: &str, f: impl FnOnce()) {
    let start = Instant::now();
    f();
    let took = start.elapsed();
    assert!(took < limit, "{what} took {took:?}, limit {limit:?}");
}

#[test]
#[ignore = "performance check; run in release mode"]
fn list_get_and_find_are_fast() {
    let ms50 = Duration::from_millis(50);
    under(ms50, "list", || {
        assert!(!skills::list().is_empty());
    });
    under(ms50, "get", || {
        skills::get("draw-diagram").unwrap();
    });
    under(ms50, "first find", || {
        find("decision diamond", &FindOptions::default()).unwrap();
    });
    under(ms50, "repeated find", || {
        for _ in 0..20 {
            find("labeled connector", &FindOptions::default()).unwrap();
        }
    });
}

#[test]
#[ignore = "performance check; run in release mode"]
fn planning_every_skill_is_fast() {
    under(Duration::from_millis(200), "install plan", || {
        let options = Options {
            force: false,
            mode: Mode::Install,
        };
        for skill in skills::list() {
            let _ = plan(skill, &TargetState::Absent, &options, "0.0.0");
        }
    });
}

#[test]
fn embedded_content_stays_small() {
    let total: usize = skills::embedded_files().iter().map(|(_, b)| b.len()).sum();
    assert!(total < 400 * 1024, "embedded skills are {total} bytes");
}
