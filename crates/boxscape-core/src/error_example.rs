//! Runs a documented error example: a deliberately invalid document plus the optional setup it needs
//! (tightened limits, in-memory theme files, trailing raw bytes).
//!
//! Used by the tests and by `cargo xtask docs`, so the errors reference page shows real, executed output.
//! The setup is a JSON object: `{"limits": {"elements": 2}, "themes": {"./t.theme.yaml": "..."},
//! "append_hex": "fffe", "crlf": true, "resolve": true}`. All keys are optional. `resolve` runs
//! geometry resolution after a document that validates, and adds its diagnostics (002).

use serde_json::Value;

use crate::limits::Limits;
use crate::resolver::InMemoryResolver;
use crate::{Loaded, load};

/// Parsed setup for one error example.
#[derive(Debug, Clone, Default)]
pub struct Setup {
    /// Limits in force (defaults with any overrides applied).
    pub limits: Limits,
    /// Theme files by `./` path.
    pub themes: Vec<(String, String)>,
    /// Raw bytes appended to the document (to build invalid UTF-8).
    pub append: Vec<u8>,
    /// Convert every `\n` in the text to `\r\n` before loading (git normalises line endings in files).
    pub crlf: bool,
    /// Run `geom::resolve` after a clean load and add its diagnostics (resolution-phase codes).
    pub resolve: bool,
    /// Human-readable notes describing the setup, for documentation.
    pub notes: Vec<String>,
}

impl Setup {
    /// Parses a setup JSON text; an empty string gives the default setup.
    ///
    /// # Errors
    /// A message when the JSON is malformed or names an unknown limit.
    pub fn parse(json: &str) -> Result<Self, String> {
        let mut s = Self::default();
        if json.trim().is_empty() {
            return Ok(s);
        }
        let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if let Some(Value::Object(m)) = v.get("limits") {
            for (k, n) in m {
                let n = n
                    .as_u64()
                    .ok_or_else(|| format!("limit '{k}' is not a number"))?;
                s.set_limit(k, n)?;
                s.notes.push(format!("limit `{k}` is {n}"));
            }
        }
        if let Some(Value::Object(m)) = v.get("themes") {
            for (k, t) in m {
                s.themes
                    .push((k.clone(), t.as_str().unwrap_or_default().to_string()));
            }
        }
        if v.get("crlf").and_then(Value::as_bool) == Some(true) {
            s.crlf = true;
            s.notes.push("every line ends with CRLF".to_string());
        }
        if v.get("resolve").and_then(Value::as_bool) == Some(true) {
            s.resolve = true;
            s.notes
                .push("geometry resolution runs after validation".to_string());
        }
        if let Some(h) = v.get("append_hex").and_then(Value::as_str) {
            s.append = (0..h.len())
                .step_by(2)
                .filter_map(|i| h.get(i..i + 2).and_then(|p| u8::from_str_radix(p, 16).ok()))
                .collect();
            s.notes
                .push(format!("the bytes `{h}` (hex) follow the text"));
        }
        Ok(s)
    }

    fn set_limit(&mut self, name: &str, n: u64) -> Result<(), String> {
        let u = usize::try_from(n).map_err(|e| e.to_string())?;
        let l = &mut self.limits;
        match name {
            "work" => l.work = n,
            "size_bytes" => l.size_bytes = u,
            "depth" => l.depth = u,
            "elements" => l.elements = u,
            "connectors" => l.connectors = u,
            "string_bytes" => l.string_bytes = u,
            "waypoints" => l.waypoints = u,
            "rules_per_layer" => l.rules_per_layer = u,
            "extends_depth" => l.extends_depth = u,
            "svg_bytes" => l.svg_bytes = u,
            "svg_total_bytes" => l.svg_total_bytes = u,
            "ref_depth" => l.ref_depth = u,
            other => return Err(format!("unknown limit '{other}'")),
        }
        Ok(())
    }
}

/// Loads `text` (plus any appended bytes) under `setup`.
#[must_use]
pub fn run(text: &str, setup: &Setup) -> Loaded {
    let mut bytes = if setup.crlf {
        text.replace('\n', "\r\n").into_bytes()
    } else {
        text.as_bytes().to_vec()
    };
    bytes.extend_from_slice(&setup.append);
    let mut r = InMemoryResolver::new();
    for (k, t) in &setup.themes {
        r = r.with_theme(k.clone(), t.clone());
    }
    let mut loaded = load(&bytes, &setup.limits, &r);
    if setup.resolve && loaded.is_valid() {
        let res = crate::geom::resolve(&loaded, &setup.limits);
        loaded.diagnostics.extend(res.diagnostics);
    }
    loaded
}
