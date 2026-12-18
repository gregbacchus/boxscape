//! The effects behind `boxscape skills install` and `export`: reading what is on disk into a
//! [`TargetState`], then carrying out the pure plan from `boxscape-core` (research R6).
//!
//! Every skill is written into a sibling temp folder and moved into place, so a failure leaves
//! the previous folder (or nothing), never a half-written one.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use boxscape_core::skills::{
    self, MARKER_FILE, Skill, SkillsError,
    install::{Action, InstallMarker, Mode, Options, SkillPlan, TargetState, plan},
};
use clap::ValueEnum;
use serde_json::{Value, json};

/// Which host's skills directory `--user` means.
#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Host {
    /// `~/.claude/skills`.
    Claude,
    /// `~/.agents/skills`.
    Agents,
}

/// The resolved target of an install or export.
pub struct Target {
    /// The folder that holds one folder per skill.
    pub root: PathBuf,
}

fn io_error(path: &Path, err: &io::Error) -> SkillsError {
    SkillsError::Io {
        path: path.display().to_string(),
        message: err.to_string(),
    }
}

/// Resolves the install target from the command-line choices (research R11), creating the host's
/// skills folder below the existing user-named directory unless `dry_run`.
pub fn install_target(
    user: bool,
    host: Option<Host>,
    claude: Option<&Path>,
    agents: Option<&Path>,
    home: Option<PathBuf>,
    dry_run: bool,
) -> Result<Target, SkillsError> {
    let chosen = usize::from(user) + usize::from(claude.is_some()) + usize::from(agents.is_some());
    if chosen != 1 || (host.is_some() && !user) {
        return Err(SkillsError::TargetRequired);
    }
    let (base, dot): (PathBuf, &str) = if user {
        let host = host.ok_or(SkillsError::HostRequired)?;
        let home = home.ok_or(SkillsError::HomeUnknown)?;
        (
            home,
            match host {
                Host::Claude => ".claude",
                Host::Agents => ".agents",
            },
        )
    } else if let Some(dir) = claude {
        (dir.to_path_buf(), ".claude")
    } else if let Some(dir) = agents {
        (dir.to_path_buf(), ".agents")
    } else {
        return Err(SkillsError::TargetRequired);
    };
    match fs::metadata(&base) {
        Ok(m) if m.is_dir() => {}
        Ok(_) => {
            return Err(SkillsError::Io {
                path: base.display().to_string(),
                message: "not a directory".to_string(),
            });
        }
        Err(e) => return Err(io_error(&base, &e)),
    }
    let host_dir = base.join(dot);
    let root = host_dir.join("skills");
    // A symlinked `.claude` or `.agents` is refused; a symlinked `skills` folder the user made
    // on purpose is followed (we never follow links inside it).
    if fs::symlink_metadata(&host_dir).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(SkillsError::PathEscape {
            path: host_dir.display().to_string(),
        });
    }
    if !dry_run {
        fs::create_dir_all(&root).map_err(|e| io_error(&root, &e))?;
    }
    Ok(Target { root })
}

/// Resolves the export target: `<dir>` itself, created when its parent exists.
pub fn export_target(dir: &Path, dry_run: bool) -> Result<Target, SkillsError> {
    match fs::metadata(dir) {
        Ok(m) if m.is_dir() => {}
        Ok(_) => {
            return Err(SkillsError::Io {
                path: dir.display().to_string(),
                message: "not a directory".to_string(),
            });
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            if !dry_run {
                fs::create_dir(dir).map_err(|e| io_error(dir, &e))?;
            }
        }
        Err(e) => return Err(io_error(dir, &e)),
    }
    Ok(Target {
        root: dir.to_path_buf(),
    })
}

fn tmp_name(name: &str) -> String {
    format!(".{name}.boxscape-tmp")
}

fn bak_name(name: &str) -> String {
    format!(".{name}.boxscape-bak")
}

fn remove_any(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

/// Removes temp and backup folders an interrupted run left behind. A backup whose skill folder is
/// missing is the old folder of an interrupted replace, so it is moved back first.
pub fn clean_stale(root: &Path, names: &[&str]) -> Result<(), SkillsError> {
    for name in names {
        let bak = root.join(bak_name(name));
        let live = root.join(name);
        if fs::symlink_metadata(&bak).is_ok() {
            if fs::symlink_metadata(&live).is_err() {
                fs::rename(&bak, &live).map_err(|e| io_error(&bak, &e))?;
            } else {
                remove_any(&bak).map_err(|e| io_error(&bak, &e))?;
            }
        }
        let tmp = root.join(tmp_name(name));
        remove_any(&tmp).map_err(|e| io_error(&tmp, &e))?;
    }
    Ok(())
}

fn collect(dir: &Path, prefix: &str, out: &mut BTreeMap<String, String>) -> io::Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name().to_string_lossy().to_string();
        let rel = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        let kind = entry.file_type()?;
        if kind.is_dir() {
            collect(&entry.path(), &rel, out)?;
        } else if kind.is_file() {
            out.insert(rel, skills::digest(&fs::read(entry.path())?).to_string());
        } else {
            // A link or special file inside the folder can never match a shipped file.
            out.insert(rel, "not-a-regular-file".to_string());
        }
    }
    Ok(())
}

/// Reads what is at `<root>/<name>` without following links.
pub fn read_state(root: &Path, name: &str) -> Result<TargetState, SkillsError> {
    let path = root.join(name);
    let meta = match fs::symlink_metadata(&path) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(TargetState::Absent),
        Err(e) => return Err(io_error(&path, &e)),
    };
    if meta.file_type().is_symlink() {
        return Ok(TargetState::Present {
            marker: None,
            files: BTreeMap::new(),
            symlink: true,
        });
    }
    let mut files = BTreeMap::new();
    if meta.is_dir() {
        collect(&path, "", &mut files).map_err(|e| io_error(&path, &e))?;
    } else {
        files.insert(name.to_string(), "not-a-regular-file".to_string());
    }
    let marker = if files.remove(MARKER_FILE).is_some() {
        Some(
            fs::read(path.join(MARKER_FILE))
                .map_err(|e| e.to_string())
                .and_then(|bytes| InstallMarker::parse(&bytes)),
        )
    } else {
        None
    };
    Ok(TargetState::Present {
        marker,
        files,
        symlink: false,
    })
}

/// The steps of replacing a folder, so the sequence can be tested without a file system.
pub trait Fs {
    /// Renames a file or folder.
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()>;
    /// Removes a file or folder tree.
    fn remove(&mut self, path: &Path) -> io::Result<()>;
    /// Whether anything exists at the path (links are not followed).
    fn exists(&self, path: &Path) -> bool;
}

/// The real file system.
pub struct RealFs;

impl Fs for RealFs {
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        fs::rename(from, to)
    }
    fn remove(&mut self, path: &Path) -> io::Result<()> {
        remove_any(path)
    }
    fn exists(&self, path: &Path) -> bool {
        fs::symlink_metadata(path).is_ok()
    }
}

/// Moves the finished `tmp` folder to `live`, keeping the old one as `bak` until the new one is
/// in place (rename over an existing folder is not atomic everywhere). On failure the old folder
/// is put back.
pub fn swap_in(fsys: &mut dyn Fs, tmp: &Path, live: &Path, bak: &Path) -> io::Result<()> {
    let had_old = fsys.exists(live);
    if had_old {
        fsys.remove(bak)?;
        fsys.rename(live, bak)?;
    }
    if let Err(e) = fsys.rename(tmp, live) {
        if had_old {
            let _ = fsys.rename(bak, live);
        }
        return Err(e);
    }
    if had_old {
        // The new folder is live; a leftover backup is cleaned by the next run.
        let _ = fsys.remove(bak);
    }
    Ok(())
}

fn write_tree(
    skill: &Skill,
    plan: &SkillPlan,
    dir: &Path,
    version: &str,
    mode: Mode,
) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    for file in skill.files() {
        let rel = file.path().as_str();
        let target = dir.join(rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&target, file.bytes())?;
    }
    if mode == Mode::Install && plan.write.iter().any(|w| w == MARKER_FILE) {
        fs::write(
            dir.join(MARKER_FILE),
            InstallMarker::new(skill, version).to_bytes(),
        )?;
    }
    Ok(())
}

/// Carries out one create or update plan.
pub fn execute(
    skill: &Skill,
    plan: &SkillPlan,
    root: &Path,
    version: &str,
    mode: Mode,
) -> Result<(), SkillsError> {
    let name = skill.name().as_str();
    let tmp = root.join(tmp_name(name));
    let live = root.join(name);
    let bak = root.join(bak_name(name));
    remove_any(&tmp).map_err(|e| io_error(&tmp, &e))?;
    let result = write_tree(skill, plan, &tmp, version, mode)
        .and_then(|()| swap_in(&mut RealFs, &tmp, &live, &bak));
    if let Err(e) = result {
        let _ = remove_any(&tmp);
        return Err(io_error(&live, &e));
    }
    Ok(())
}

/// One skill's outcome.
pub struct Outcome {
    /// The plan that was made.
    pub plan: SkillPlan,
    /// The refusal as a structured error.
    pub error: Option<SkillsError>,
}

/// Plans (and unless `dry_run`, executes) install or export for the selected skills, in shipped order.
pub fn run_all(
    names: &[String],
    target: &Target,
    options: Options,
    dry_run: bool,
    version: &str,
) -> Result<Vec<Outcome>, SkillsError> {
    let selected = select(names)?;
    let shipped: Vec<&str> = selected.iter().map(|s| s.name().as_str()).collect();
    if !dry_run && options.mode == Mode::Install {
        clean_stale(&target.root, &shipped)?;
    }
    let mut out = Vec::new();
    for skill in selected {
        let state = if target.root.exists() {
            read_state(&target.root, skill.name().as_str())?
        } else {
            TargetState::Absent
        };
        let made = plan(skill, &state, &options, version);
        let error = match made.action {
            Action::Refuse(reason) => Some(reason.error(skill.name().as_str())),
            Action::Create | Action::Update if !dry_run => {
                execute(skill, &made, &target.root, version, options.mode)?;
                None
            }
            _ => None,
        };
        out.push(Outcome { plan: made, error });
    }
    Ok(out)
}

fn select(names: &[String]) -> Result<Vec<&'static Skill>, SkillsError> {
    if names.is_empty() {
        return Ok(skills::list().iter().collect());
    }
    for name in names {
        skills::get(name)?;
    }
    Ok(skills::list()
        .iter()
        .filter(|s| names.iter().any(|n| n == s.name().as_str()))
        .collect())
}

/// The result document of `contracts/cli.md`.
#[must_use]
pub fn result_value(
    target: &Target,
    outcomes: &[Outcome],
    dry_run: bool,
    marker: bool,
    version: &str,
) -> Value {
    let skills: Vec<Value> = outcomes
        .iter()
        .map(|o| {
            let mut entry = json!({
                "name": o.plan.skill.as_str(),
                "action": o.plan.action.as_str(),
                "files_written": if matches!(o.plan.action, Action::Create | Action::Update) { o.plan.write.len() } else { 0 },
                "files_removed": o.plan.remove.len(),
            });
            if let (Action::Refuse(reason), Some(map)) = (o.plan.action, entry.as_object_mut()) {
                map.insert("reason".into(), json!(reason.as_str()));
                if let Some(err) = &o.error {
                    map.insert("code".into(), json!(err.code()));
                    map.insert("hint".into(), json!(err.hint()));
                }
            }
            entry
        })
        .collect();
    json!({
        "schema_version": "1",
        "target": target.root.display().to_string(),
        "dry_run": dry_run,
        "marker": marker,
        "tool_version": version,
        "skills": skills,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A recording fake that can fail a chosen step.
    struct Fake {
        present: Vec<PathBuf>,
        log: Vec<String>,
        fail_on: Option<String>,
    }

    impl Fs for Fake {
        fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
            let step = format!("rename {} {}", from.display(), to.display());
            self.log.push(step.clone());
            if self.fail_on.as_deref() == Some(step.as_str()) {
                return Err(io::Error::other("injected"));
            }
            self.present.retain(|p| p != from);
            self.present.push(to.to_path_buf());
            Ok(())
        }
        fn remove(&mut self, path: &Path) -> io::Result<()> {
            self.log.push(format!("remove {}", path.display()));
            self.present.retain(|p| p != path);
            Ok(())
        }
        fn exists(&self, path: &Path) -> bool {
            self.present.iter().any(|p| p == path)
        }
    }

    fn paths() -> (PathBuf, PathBuf, PathBuf) {
        (
            PathBuf::from("tmp"),
            PathBuf::from("live"),
            PathBuf::from("bak"),
        )
    }

    #[test]
    fn replacing_moves_the_old_folder_aside_then_removes_it() {
        let (tmp, live, bak) = paths();
        let mut fake = Fake {
            present: vec![tmp.clone(), live.clone()],
            log: vec![],
            fail_on: None,
        };
        swap_in(&mut fake, &tmp, &live, &bak).unwrap();
        assert_eq!(
            fake.log,
            [
                "remove bak",
                "rename live bak",
                "rename tmp live",
                "remove bak"
            ]
        );
        assert!(fake.exists(&live) && !fake.exists(&bak) && !fake.exists(&tmp));
    }

    #[test]
    fn a_failed_swap_puts_the_old_folder_back() {
        let (tmp, live, bak) = paths();
        let mut fake = Fake {
            present: vec![tmp.clone(), live.clone()],
            log: vec![],
            fail_on: Some("rename tmp live".to_string()),
        };
        assert!(swap_in(&mut fake, &tmp, &live, &bak).is_err());
        assert!(fake.exists(&live), "the old folder is back");
        assert!(!fake.exists(&bak));
    }

    #[test]
    fn a_fresh_install_just_renames() {
        let (tmp, live, bak) = paths();
        let mut fake = Fake {
            present: vec![tmp.clone()],
            log: vec![],
            fail_on: None,
        };
        swap_in(&mut fake, &tmp, &live, &bak).unwrap();
        assert_eq!(fake.log, ["rename tmp live"]);
    }
}
