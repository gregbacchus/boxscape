//! Embeds the shipped skills (`<workspace>/skills`) into a static table (research R3).
//!
//! Output is sorted and uses forward slashes, so the table is deterministic.
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn collect(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    entries.sort();
    println!("cargo:rerun-if-changed={}", dir.display());
    for path in entries {
        if path.is_dir() {
            collect(&path, base, out)?;
        } else {
            let rel = path
                .strip_prefix(base)
                .map_err(|e| e.to_string())?
                .components()
                .map(|c| c.as_os_str().to_str().map(str::to_owned))
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| format!("non UTF-8 path {}", path.display()))?
                .join("/");
            if !rel
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'/'))
            {
                return Err(format!("unsupported characters in skill path {rel}"));
            }
            println!("cargo:rerun-if-changed={}", path.display());
            out.push((rel, path));
        }
    }
    Ok(())
}

fn generate() -> Result<(), String> {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").map_err(|e| e.to_string())?);
    let skills = manifest.join("../../skills");
    let mut files = Vec::new();
    if skills.is_dir() {
        collect(&skills, &skills, &mut files)?;
    }
    files.sort();
    let mut code = String::from("pub(crate) static EMBEDDED: &[(&str, &[u8])] = &[\n");
    for (rel, path) in &files {
        let abs = path.canonicalize().map_err(|e| e.to_string())?;
        let abs = abs.to_str().ok_or("non UTF-8 path")?.replace('\\', "/");
        writeln!(code, "    ({rel:?}, include_bytes!({abs:?})),").map_err(|e| e.to_string())?;
    }
    code.push_str("];\n");
    let out = PathBuf::from(std::env::var("OUT_DIR").map_err(|e| e.to_string())?);
    std::fs::write(out.join("skills_embedded.rs"), code).map_err(|e| e.to_string())
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if let Err(e) = generate() {
        println!("cargo::error=embedding skills failed: {e}");
    }
}
