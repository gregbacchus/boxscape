//! The pure install planner (research R6; INV-K6, INV-K7).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use std::collections::BTreeMap;

use boxscape_core::skills::{
    self, MARKER_FILE, Skill,
    install::{Action, InstallMarker, Mode, Options, Reason, TargetState, apply_plan, plan},
};
use proptest::prelude::*;

const VERSION: &str = "9.9.9";

fn skill() -> &'static Skill {
    skills::get("draw-diagram").unwrap()
}

fn shipped() -> BTreeMap<String, String> {
    skill()
        .files()
        .iter()
        .map(|f| (f.path().as_str().to_string(), f.digest().to_string()))
        .collect()
}

fn pristine() -> TargetState {
    TargetState::Present {
        marker: Some(Ok(InstallMarker::new(skill(), VERSION))),
        files: shipped(),
        symlink: false,
    }
}

fn opts(force: bool) -> Options {
    Options {
        force,
        mode: Mode::Install,
    }
}

fn action(state: &TargetState, force: bool) -> Action {
    plan(skill(), state, &opts(force), VERSION).action
}

#[test]
fn absent_is_created_with_every_file_and_the_marker() {
    let p = plan(skill(), &TargetState::Absent, &opts(false), VERSION);
    assert_eq!(p.action, Action::Create);
    assert_eq!(p.write.len(), skill().files().len() + 1);
    assert!(p.write.iter().any(|w| w == MARKER_FILE));
    assert!(p.remove.is_empty());
}

#[test]
fn pristine_and_equal_is_unchanged_and_writes_nothing() {
    let p = plan(skill(), &pristine(), &opts(false), VERSION);
    assert_eq!(p.action, Action::Unchanged);
    assert!(p.write.is_empty() && p.remove.is_empty());
}

#[test]
fn pristine_but_older_updates_and_removes_files_no_longer_shipped() {
    let mut old = shipped();
    old.insert(
        "references/retired.md".into(),
        skills::digest(b"old").to_string(),
    );
    old.insert("SKILL.md".into(), skills::digest(b"older").to_string());
    let marker = InstallMarker::from_files(skill().name().as_str(), "0.0.1", old.clone());
    let state = TargetState::Present {
        marker: Some(Ok(marker)),
        files: old,
        symlink: false,
    };
    let p = plan(skill(), &state, &opts(false), VERSION);
    assert_eq!(p.action, Action::Update);
    assert_eq!(p.remove, vec!["references/retired.md".to_string()]);
    assert!(p.write.iter().any(|w| w == "SKILL.md"));
}

#[test]
fn no_marker_is_unmanaged() {
    let state = TargetState::Present {
        marker: None,
        files: shipped(),
        symlink: false,
    };
    assert_eq!(action(&state, false), Action::Refuse(Reason::Unmanaged));
}

#[test]
fn an_empty_folder_without_a_marker_is_installed_into() {
    let empty = TargetState::Present {
        marker: None,
        files: BTreeMap::new(),
        symlink: false,
    };
    assert_eq!(action(&empty, false), Action::Create);
}

#[test]
fn edited_extra_or_missing_files_are_modified() {
    let mut edited = shipped();
    edited.insert("SKILL.md".into(), skills::digest(b"mine").to_string());
    let mut extra = shipped();
    extra.insert("notes.md".into(), skills::digest(b"mine").to_string());
    let mut missing = shipped();
    missing.remove("SKILL.md");
    for files in [edited, extra, missing] {
        let state = TargetState::Present {
            marker: Some(Ok(InstallMarker::new(skill(), VERSION))),
            files,
            symlink: false,
        };
        assert_eq!(action(&state, false), Action::Refuse(Reason::Modified));
    }
}

#[test]
fn a_bad_marker_is_refused() {
    let wrong_skill = InstallMarker::from_files("draw-flowchart", VERSION, shipped());
    for marker in [Err("not json".to_string()), Ok(wrong_skill)] {
        let state = TargetState::Present {
            marker: Some(marker),
            files: shipped(),
            symlink: false,
        };
        assert_eq!(action(&state, false), Action::Refuse(Reason::BadMarker));
    }
}

#[test]
fn force_replaces_everything_but_a_symlink() {
    let unmanaged = TargetState::Present {
        marker: None,
        files: BTreeMap::from([("mine.md".to_string(), skills::digest(b"x").to_string())]),
        symlink: false,
    };
    let p = plan(skill(), &unmanaged, &opts(true), VERSION);
    assert_eq!(p.action, Action::Update);
    assert_eq!(p.remove, vec!["mine.md".to_string()]);
    let link = TargetState::Present {
        marker: None,
        files: BTreeMap::new(),
        symlink: true,
    };
    assert_eq!(action(&link, true), Action::Refuse(Reason::Symlink));
    assert_eq!(action(&link, false), Action::Refuse(Reason::Symlink));
}

#[test]
fn marker_bytes_are_stable_sorted_and_timeless() {
    let a = InstallMarker::new(skill(), VERSION).to_bytes();
    let b = InstallMarker::new(skill(), VERSION).to_bytes();
    assert_eq!(a, b);
    let text = String::from_utf8(a.clone()).unwrap();
    assert!(text.ends_with("}\n"), "{text}");
    assert!(text.contains("\"tool_version\": \"9.9.9\""));
    let keys: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("    \""))
        .map(|l| l.trim().split('"').nth(1).unwrap())
        .collect();
    let mut sorted = keys.clone();
    sorted.sort_unstable();
    assert_eq!(keys, sorted);
    assert!(!text.contains("time") && !text.contains("date"));
    assert_eq!(
        InstallMarker::parse(&a).unwrap(),
        InstallMarker::new(skill(), VERSION)
    );
    assert!(InstallMarker::parse(b"{}").is_err());
}

#[test]
fn export_creates_without_a_marker_and_refuses_non_empty_folders() {
    let export = Options {
        force: false,
        mode: Mode::Export,
    };
    let p = plan(skill(), &TargetState::Absent, &export, VERSION);
    assert_eq!(p.action, Action::Create);
    assert!(!p.write.iter().any(|w| w == MARKER_FILE));
    let empty = TargetState::Present {
        marker: None,
        files: BTreeMap::new(),
        symlink: false,
    };
    assert_eq!(
        plan(skill(), &empty, &export, VERSION).action,
        Action::Create
    );
    let full = TargetState::Present {
        marker: None,
        files: shipped(),
        symlink: false,
    };
    assert_eq!(
        plan(skill(), &full, &export, VERSION).action,
        Action::Refuse(Reason::NotEmpty)
    );
    let forced = Options {
        force: true,
        mode: Mode::Export,
    };
    assert_eq!(
        plan(skill(), &full, &forced, VERSION).action,
        Action::Update
    );
}

fn arbitrary_state() -> impl Strategy<Value = TargetState> {
    let names = prop::sample::select(vec![
        "SKILL.md",
        "notes.md",
        "references/format-primer.md",
        "x/y.md",
    ]);
    let files = prop::collection::btree_map(names.prop_map(String::from), "[a-z]{0,6}", 0..5)
        .prop_map(|m| {
            m.into_iter()
                .map(|(k, v)| (k, skills::digest(v.as_bytes()).to_string()))
                .collect::<BTreeMap<_, _>>()
        });
    (files, any::<bool>(), any::<bool>(), any::<bool>()).prop_map(
        |(files, has_marker, symlink, absent)| {
            if absent {
                TargetState::Absent
            } else {
                TargetState::Present {
                    marker: has_marker.then(|| {
                        Ok(InstallMarker::from_files(
                            "draw-diagram",
                            "0.0.1",
                            files.clone(),
                        ))
                    }),
                    files,
                    symlink,
                }
            }
        },
    )
}

proptest! {
    #[test]
    fn planning_is_idempotent_and_writes_only_inside_the_skill(state in arbitrary_state(), force in any::<bool>()) {
        let first = plan(skill(), &state, &opts(force), VERSION);
        let allowed: Vec<String> = skill().files().iter().map(|f| f.path().as_str().to_string())
            .chain(std::iter::once(MARKER_FILE.to_string())).collect();
        for w in &first.write {
            prop_assert!(allowed.contains(w), "{w}");
        }
        for r in &first.remove {
            prop_assert!(!r.contains("..") && !r.starts_with('/') && !r.contains('\\'), "{r}");
        }
        if matches!(first.action, Action::Create | Action::Update) {
            let after = apply_plan(skill(), &first, VERSION, Mode::Install).unwrap();
            let second = plan(skill(), &after, &opts(false), VERSION);
            prop_assert_eq!(second.action, Action::Unchanged);
            prop_assert!(second.write.is_empty() && second.remove.is_empty());
        }
    }
}
