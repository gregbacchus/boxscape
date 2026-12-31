//! The optional brand icon pack (feature 010): where it lives, and how it is installed.
//!
//! Brand logos are not built in. [`install`] takes one pinned release of `@thesvg/icons`, checks
//! its SHA-256, and writes the brand icons as a pack that the core reads through its resolver.

use std::fmt::Write;
use std::io::Read;
use std::path::{Path, PathBuf};

use boxscape_core::icons::{Icon, encode, from_module_on_light};
use sha2::{Digest, Sha256};

/// The release installed.
pub const VERSION: &str = "4.1.11";
/// Where it is downloaded from.
pub const URL: &str = "https://registry.npmjs.org/@thesvg/icons/-/icons-4.1.11.tgz";
const SHA256: &str = "b43144a1dc641093cfc932c0f1261092a6b0e337d52fc03fa368f5674e14d445";
/// The download is about 20 MB and unpacks to under 80 MB.
const MAX_DOWNLOAD: u64 = 40 << 20;
const MAX_UNPACKED: u64 = 200 << 20;
const MAX_MODULE: u64 = 1 << 20;
/// Built in already.
const VENDORS: [&str; 4] = ["aws-", "azure-", "gcp-", "k8s-"];

/// Why the pack could not be installed.
#[derive(Debug)]
pub struct Error {
    /// `icons.download`, `icons.checksum`, `icons.archive`, `icons.io` or `icons.home_unknown`.
    pub code: &'static str,
    /// What happened.
    pub message: String,
    /// What to do about it.
    pub hint: String,
}

impl Error {
    fn new(code: &'static str, message: impl Into<String>, hint: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            hint: hint.into(),
        }
    }

    fn io(path: &Path, error: &std::io::Error) -> Self {
        Self::new(
            "icons.io",
            format!("{}: {error}", path.display()),
            "Check the path and its permissions.",
        )
    }
}

/// An installed pack.
#[derive(Debug)]
pub struct Installed {
    /// The pack file.
    pub path: PathBuf,
    /// How many icons it holds.
    pub count: usize,
}

/// The icon folder: `BOXSCAPE_ICON_DIR`, else `boxscape/icons` in the user's data folder.
///
/// # Errors
/// `icons.home_unknown` when the environment names none of them.
pub fn dir() -> Result<PathBuf, Error> {
    let var = |name: &str| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if let Some(dir) = var("BOXSCAPE_ICON_DIR") {
        return Ok(dir);
    }
    var("XDG_DATA_HOME")
        .or_else(|| var("LOCALAPPDATA"))
        .or_else(|| var("HOME").map(|h| h.join(".local/share")))
        .map(|base| base.join("boxscape/icons"))
        .ok_or_else(|| {
            Error::new(
                "icons.home_unknown",
                "No home folder is set.",
                "Set BOXSCAPE_ICON_DIR.",
            )
        })
}

impl Installed {
    /// The JSON result, shared by the CLI and the MCP server.
    #[must_use]
    pub fn value(&self) -> serde_json::Value {
        serde_json::json!({
            "schema_version": "1", "pack": "brands", "version": VERSION,
            "count": self.count, "path": self.path,
        })
    }
}

impl Error {
    /// The JSON error, shared by the CLI and the MCP server.
    #[must_use]
    pub fn envelope(&self) -> serde_json::Value {
        serde_json::json!({
            "schema_version": "1",
            "error": {"code": self.code, "message": self.message, "hint": self.hint},
        })
    }
}

fn pack_path(dir: &Path) -> PathBuf {
    dir.join(format!("brands-{VERSION}.icons"))
}

/// The installed pack's bytes, if there is one in the icon folder.
#[must_use]
pub fn installed() -> Option<Vec<u8>> {
    let file = std::fs::File::open(pack_path(&dir().ok()?)).ok()?;
    let mut bytes = Vec::new();
    file.take(MAX_DOWNLOAD).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

/// Installs the pack into `dir`, from the release tarball at `from` or by downloading it.
///
/// # Errors
/// See [`Error::code`]. Nothing is written unless the tarball matches the pinned checksum.
pub fn install(from: Option<&Path>, dir: &Path) -> Result<Installed, Error> {
    let bytes = match from {
        Some(path) => {
            let file = std::fs::File::open(path).map_err(|e| Error::io(path, &e))?;
            let mut bytes = Vec::new();
            file.take(MAX_DOWNLOAD)
                .read_to_end(&mut bytes)
                .map_err(|e| Error::io(path, &e))?;
            bytes
        }
        None => download()?,
    };
    let digest = Sha256::digest(&bytes)
        .iter()
        .fold(String::new(), |mut hex, b| {
            let _ = write!(hex, "{b:02x}");
            hex
        });
    if digest != SHA256 {
        return Err(Error::new(
            "icons.checksum",
            format!("The file is not the {VERSION} release: its SHA-256 is {digest}."),
            format!("Download it from {URL}."),
        ));
    }
    let icons = convert(&bytes)?;
    let pack = encode(&icons).ok_or_else(|| archive("An icon holds a reserved byte."))?;
    std::fs::create_dir_all(dir).map_err(|e| Error::io(dir, &e))?;
    let path = pack_path(dir);
    // Written beside the pack and renamed, so that a reader never sees half of one.
    let partial = path.with_extension("partial");
    std::fs::write(&partial, pack).map_err(|e| Error::io(&partial, &e))?;
    std::fs::rename(&partial, &path).map_err(|e| Error::io(&path, &e))?;
    Ok(Installed {
        path,
        count: icons.len(),
    })
}

fn download() -> Result<Vec<u8>, Error> {
    let failed = |e: ureq::Error| {
        Error::new(
            "icons.download",
            format!("Could not download {URL}: {e}"),
            "Check the network, or download the file yourself and pass it with --from.",
        )
    };
    // The system's certificates, so that a proxy the machine trusts is trusted here.
    let tls = ureq::tls::TlsConfig::builder()
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .build()
        .new_agent()
        .get(URL)
        .call()
        .map_err(failed)?
        .body_mut()
        .with_config()
        .limit(MAX_DOWNLOAD)
        .read_to_vec()
        .map_err(failed)
}

fn archive(message: impl Into<String>) -> Error {
    Error::new("icons.archive", message, "Download the release again.")
}

/// The brand icons of a release tarball, by name. Nothing is extracted to disk.
fn convert(tarball: &[u8]) -> Result<Vec<Icon>, Error> {
    let unpacked = flate2::read::GzDecoder::new(tarball).take(MAX_UNPACKED);
    let mut reader = tar::Archive::new(unpacked);
    let mut icons = std::collections::BTreeMap::new();
    let bad = |e: std::io::Error| archive(format!("The archive is damaged: {e}"));
    for entry in reader.entries().map_err(bad)? {
        let entry = entry.map_err(bad)?;
        let name = entry
            .path()
            .ok()
            .and_then(|p| {
                p.strip_prefix("package/dist")
                    .ok()?
                    .to_str()?
                    .strip_suffix(".js")
                    .map(str::to_string)
            })
            .filter(|n| !n.contains('/') && !VENDORS.iter().any(|v| n.starts_with(v)));
        let Some(name) = name else { continue };
        let mut module = String::new();
        entry
            .take(MAX_MODULE)
            .read_to_string(&mut module)
            .map_err(bad)?;
        // The package's index and other modules hold no icon.
        if let Some(icon) = from_module_on_light(&name, &module) {
            icons.insert(name, icon);
        }
    }
    Ok(icons.into_values().collect())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn convert_keeps_brand_modules_only() {
        let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(
            Vec::new(),
            flate2::Compression::fast(),
        ));
        for (path, text) in [
            (
                "package/dist/acme.js",
                "  \"default\": `<svg/>`\nexport const title = \"Acme\";\n",
            ),
            ("package/dist/aws-x.js", "  \"default\": `<svg/>`\n"),
            ("package/dist/index.js", "export * from './acme';\n"),
        ] {
            let mut header = tar::Header::new_gnu();
            header.set_size(text.len() as u64);
            header.set_cksum();
            tar.append_data(&mut header, path, text.as_bytes()).unwrap();
        }
        let bytes = tar.into_inner().unwrap().finish().unwrap();
        let icons = convert(&bytes).unwrap();
        assert_eq!(icons.len(), 1);
        assert_eq!(icons.first().unwrap().keywords, "Acme");
    }

    #[test]
    fn a_file_that_is_not_the_release_writes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let from = dir.path().join("x.tgz");
        std::fs::write(&from, b"nope").unwrap();
        let out = dir.path().join("out");
        let e = install(Some(&from), &out).unwrap_err();
        assert_eq!(e.code, "icons.checksum");
        assert!(!out.exists());
    }
}
