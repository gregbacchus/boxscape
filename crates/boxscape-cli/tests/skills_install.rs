//! `boxscape skills install` and `export` against real temp directories (contracts/cli.md, research R6/R11).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use std::{fs, path::Path};

use assert_cmd::Command;
use boxscape_core::skills;
use serde_json::Value;

fn bin() -> Command {
    let mut c = Command::cargo_bin("boxscape").unwrap();
    c.env_remove("HOME").env_remove("USERPROFILE");
    c
}

fn names() -> Vec<String> {
    skills::list()
        .iter()
        .map(|s| s.name().as_str().to_string())
        .collect()
}

fn json(cmd: &mut Command) -> (i32, Value) {
    let out = cmd.args(["--format", "json"]).output().unwrap();
    let code = out.status.code().unwrap();
    (
        code,
        serde_json::from_slice(&out.stdout).unwrap_or(Value::Null),
    )
}

fn skills_dir(project: &Path) -> std::path::PathBuf {
    project.join(".claude/skills")
}

fn mtimes(dir: &Path) -> Vec<(std::path::PathBuf, std::time::SystemTime)> {
    let mut out = Vec::new();
    for entry in walk(dir) {
        out.push((
            entry.clone(),
            fs::metadata(&entry).unwrap().modified().unwrap(),
        ));
    }
    out
}

fn walk(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            out.extend(walk(&p));
        }
        out.push(p);
    }
    out.sort();
    out
}

#[test]
fn claude_target_writes_every_skill_with_a_marker_and_creates_dot_claude() {
    let project = tempfile::tempdir().unwrap();
    let (code, v) = json(
        bin()
            .args(["skills", "install", "--claude"])
            .arg(project.path()),
    );
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["schema_version"], "1");
    assert_eq!(v["dry_run"], false);
    let root = skills_dir(project.path());
    for skill in skills::list() {
        let name = skill.name().as_str();
        assert!(
            root.join(name).join(".boxscape-skill.json").is_file(),
            "{name}"
        );
        for file in skill.files() {
            let on_disk = fs::read(root.join(name).join(file.path().as_str())).unwrap();
            assert_eq!(on_disk, file.bytes(), "{name}/{}", file.path().as_str());
        }
    }
    let listed: Vec<&str> = v["skills"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["action"].as_str().unwrap())
        .collect();
    assert!(listed.iter().all(|a| *a == "create"), "{listed:?}");
    let order: Vec<&str> = v["skills"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert_eq!(order, names());
}

#[test]
fn a_missing_named_directory_is_an_io_error_with_a_hint() {
    let project = tempfile::tempdir().unwrap();
    let missing = project.path().join("nope");
    let out = bin()
        .args(["skills", "install", "--claude"])
        .arg(&missing)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(4));
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains("error[skills.io]"), "{err}");
    assert!(err.contains("hint:"), "{err}");
    assert!(!missing.exists());
}

#[test]
fn agents_target_writes_dot_agents_skills() {
    let project = tempfile::tempdir().unwrap();
    bin()
        .args(["skills", "install", "--agents"])
        .arg(project.path())
        .assert()
        .success();
    assert!(
        project
            .path()
            .join(".agents/skills/draw-diagram/SKILL.md")
            .is_file()
    );
    assert!(!project.path().join(".claude").exists());
}

#[test]
fn user_target_uses_the_home_directory_and_a_host() {
    let home = tempfile::tempdir().unwrap();
    bin()
        .env("HOME", home.path())
        .args(["skills", "install", "--user", "--host", "claude"])
        .assert()
        .success();
    assert!(
        home.path()
            .join(".claude/skills/draw-diagram/SKILL.md")
            .is_file()
    );
    bin()
        .env("HOME", home.path())
        .args(["skills", "install", "--user", "--host", "agents"])
        .assert()
        .success();
    assert!(
        home.path()
            .join(".agents/skills/draw-diagram/SKILL.md")
            .is_file()
    );
}

#[test]
fn target_errors_are_usage_errors_with_codes() {
    let home = tempfile::tempdir().unwrap();
    let out = bin()
        .env("HOME", home.path())
        .args(["skills", "install", "--user"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("error[skills.host_required]")
    );
    let out = bin().args(["skills", "install"]).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("error[skills.target_required]")
    );
    let out = bin()
        .args(["skills", "install", "--claude"])
        .arg(home.path())
        .args(["--agents"])
        .arg(home.path())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("error[skills.target_required]")
    );
    let out = bin()
        .args(["skills", "install", "--user", "--host", "claude"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(4));
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("error[skills.home_unknown]")
    );
}

#[test]
fn a_second_run_is_unchanged_and_touches_nothing() {
    let project = tempfile::tempdir().unwrap();
    bin()
        .args(["skills", "install", "--claude"])
        .arg(project.path())
        .assert()
        .success();
    let before = mtimes(&skills_dir(project.path()));
    std::thread::sleep(std::time::Duration::from_millis(30));
    let (code, v) = json(
        bin()
            .args(["skills", "install", "--claude"])
            .arg(project.path()),
    );
    assert_eq!(code, 0);
    assert!(
        v["skills"]
            .as_array()
            .unwrap()
            .iter()
            .all(|s| s["action"] == "unchanged")
    );
    assert_eq!(mtimes(&skills_dir(project.path())), before);
}

#[test]
fn an_edited_skill_is_refused_alone_and_force_replaces_it() {
    let project = tempfile::tempdir().unwrap();
    bin()
        .args(["skills", "install", "--claude"])
        .arg(project.path())
        .assert()
        .success();
    let root = skills_dir(project.path());
    let edited = root.join("draw-diagram/SKILL.md");
    fs::write(&edited, "my edits\n").unwrap();
    let out = bin()
        .args(["skills", "install", "--claude"])
        .arg(project.path())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(3));
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains("error[skills.modified]"), "{err}");
    assert_eq!(
        fs::read_to_string(&edited).unwrap(),
        "my edits\n",
        "the edit survives"
    );
    let (code, v) = json(
        bin()
            .args(["skills", "install", "--claude"])
            .arg(project.path()),
    );
    assert_eq!(code, 3);
    let first = &v["skills"][0];
    assert_eq!(first["action"], "refuse");
    assert_eq!(first["reason"], "modified");
    assert!(first["hint"].as_str().unwrap().contains("--force"));
    bin()
        .args(["skills", "install", "--force", "--claude"])
        .arg(project.path())
        .assert()
        .success();
    assert_eq!(
        fs::read(&edited).unwrap(),
        skills::file("draw-diagram", "SKILL.md").unwrap().bytes()
    );
}

#[test]
fn an_unmanaged_folder_is_refused_without_force_and_other_folders_are_untouched() {
    let project = tempfile::tempdir().unwrap();
    let root = skills_dir(project.path());
    fs::create_dir_all(root.join("draw-diagram")).unwrap();
    fs::write(root.join("draw-diagram/mine.md"), "mine\n").unwrap();
    fs::create_dir_all(root.join("my-own-skill")).unwrap();
    fs::write(root.join("my-own-skill/SKILL.md"), "keep\n").unwrap();
    let out = bin()
        .args(["skills", "install", "--claude"])
        .arg(project.path())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(3));
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("error[skills.unmanaged]")
    );
    assert!(root.join("draw-diagram/mine.md").is_file());
    bin()
        .args(["skills", "install", "--force", "--claude"])
        .arg(project.path())
        .assert()
        .success();
    assert!(!root.join("draw-diagram/mine.md").exists());
    assert!(root.join("draw-diagram/SKILL.md").is_file());
    assert_eq!(
        fs::read_to_string(root.join("my-own-skill/SKILL.md")).unwrap(),
        "keep\n"
    );
}

#[test]
fn dry_run_writes_nothing_and_reports_the_same_actions() {
    let project = tempfile::tempdir().unwrap();
    let (code, dry) = json(
        bin()
            .args(["skills", "install", "--dry-run", "--claude"])
            .arg(project.path()),
    );
    assert_eq!(code, 0);
    assert_eq!(dry["dry_run"], true);
    assert!(!project.path().join(".claude").exists(), "nothing written");
    let (_, real) = json(
        bin()
            .args(["skills", "install", "--claude"])
            .arg(project.path()),
    );
    let actions = |v: &Value| {
        v["skills"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| (s["name"].clone(), s["action"].clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(actions(&dry), actions(&real));
}

#[test]
fn the_skill_filter_installs_only_the_named_skills() {
    let project = tempfile::tempdir().unwrap();
    bin()
        .args(["skills", "install", "--skill", "draw-diagram", "--claude"])
        .arg(project.path())
        .assert()
        .success();
    let installed: Vec<_> = fs::read_dir(skills_dir(project.path()))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(installed, vec!["draw-diagram".to_string()]);
    let out = bin()
        .args(["skills", "install", "--skill", "nope", "--claude"])
        .arg(project.path())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(3));
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("error[skills.not_found]")
    );
}

#[test]
fn stale_temp_and_backup_folders_are_removed_and_never_count_as_unmanaged() {
    let project = tempfile::tempdir().unwrap();
    let root = skills_dir(project.path());
    fs::create_dir_all(root.join(".draw-diagram.boxscape-tmp/partial")).unwrap();
    fs::create_dir_all(root.join(".draw-diagram.boxscape-bak")).unwrap();
    bin()
        .args(["skills", "install", "--claude"])
        .arg(project.path())
        .assert()
        .success();
    assert!(!root.join(".draw-diagram.boxscape-tmp").exists());
    assert!(!root.join(".draw-diagram.boxscape-bak").exists());
}

#[cfg(unix)]
#[test]
fn a_symlinked_skill_folder_is_refused_and_a_symlinked_root_is_followed() {
    use std::os::unix::fs::symlink;
    let project = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let root = skills_dir(project.path());
    fs::create_dir_all(&root).unwrap();
    symlink(elsewhere.path(), root.join("draw-diagram")).unwrap();
    let out = bin()
        .args(["skills", "install", "--force", "--claude"])
        .arg(project.path())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(3));
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("error[skills.path_escape]")
    );
    assert_eq!(
        fs::read_dir(elsewhere.path()).unwrap().count(),
        0,
        "nothing written through the link"
    );

    let project = tempfile::tempdir().unwrap();
    let real = tempfile::tempdir().unwrap();
    fs::create_dir_all(project.path().join(".claude")).unwrap();
    symlink(real.path(), project.path().join(".claude/skills")).unwrap();
    bin()
        .args(["skills", "install", "--claude"])
        .arg(project.path())
        .assert()
        .success();
    assert!(real.path().join("draw-diagram/SKILL.md").is_file());
}

#[cfg(unix)]
#[test]
fn a_write_failure_leaves_the_previous_folder_and_no_temp_folder() {
    use std::os::unix::fs::PermissionsExt;
    let project = tempfile::tempdir().unwrap();
    bin()
        .args(["skills", "install", "--claude"])
        .arg(project.path())
        .assert()
        .success();
    let root = skills_dir(project.path());
    let skill_md = root.join("draw-diagram/SKILL.md");
    let marker = root.join("draw-diagram/.boxscape-skill.json");
    // Pretend the installed copy is older so an update is needed.
    let text = fs::read_to_string(&marker).unwrap();
    let digest = boxscape_core::skills::digest(b"x").to_string();
    let first_digest = text
        .split("\"SKILL.md\": \"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .to_string();
    fs::write(&marker, text.replace(&first_digest, &digest)).unwrap();
    let before = fs::read(&skill_md).unwrap();
    fs::set_permissions(&root, fs::Permissions::from_mode(0o555)).unwrap();
    let probe = fs::create_dir(root.join(".probe"));
    if probe.is_ok() {
        // Running as a user the permission bits do not bind (for example root): nothing to test.
        fs::remove_dir(root.join(".probe")).unwrap();
        fs::set_permissions(&root, fs::Permissions::from_mode(0o755)).unwrap();
        return;
    }
    let out = bin()
        .args(["skills", "install", "--force", "--claude"])
        .arg(project.path())
        .output()
        .unwrap();
    fs::set_permissions(&root, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        out.status.code(),
        Some(4),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("error[skills.io]")
    );
    assert_eq!(fs::read(&skill_md).unwrap(), before);
    let leftovers: Vec<_> = fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .filter(|n| n.starts_with('.'))
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
}

#[test]
fn export_writes_plain_folders_without_a_marker_and_refuses_non_empty_ones() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("out");
    let (code, v) = json(bin().args(["skills", "export"]).arg(&target));
    assert_eq!(code, 0, "{v}");
    assert_eq!(v["marker"], false);
    for skill in skills::list() {
        let name = skill.name().as_str();
        assert!(target.join(name).join("SKILL.md").is_file());
        assert!(!target.join(name).join(".boxscape-skill.json").exists());
    }
    let out = bin()
        .args(["skills", "export"])
        .arg(&target)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(3));
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("error[skills.not_empty]")
    );
    bin()
        .args(["skills", "export", "--force"])
        .arg(&target)
        .assert()
        .success();
}
