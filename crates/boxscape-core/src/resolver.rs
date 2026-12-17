//! External lookups for the pure core: themes and assets are supplied by the caller (INV-D2, research R6).

use std::collections::BTreeMap;

/// Supplies external theme text and named assets. The core never touches the filesystem itself.
pub trait Resolver {
    /// The text of the theme document named by `reference` (a `./`-relative path), if available.
    fn theme(&self, reference: &str) -> Option<String>;

    /// The bytes of a named asset (for example a custom SVG), if available.
    fn asset(&self, name: &str) -> Option<Vec<u8>>;
}

/// A [`Resolver`] backed by maps held in memory (used by tests, the CLI after reading files, and MCP).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InMemoryResolver {
    themes: BTreeMap<String, String>,
    assets: BTreeMap<String, Vec<u8>>,
}

impl InMemoryResolver {
    /// An empty resolver.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds theme text under `reference`.
    #[must_use]
    pub fn with_theme(mut self, reference: impl Into<String>, text: impl Into<String>) -> Self {
        self.themes.insert(reference.into(), text.into());
        self
    }

    /// Adds an asset under `name`.
    #[must_use]
    pub fn with_asset(mut self, name: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self {
        self.assets.insert(name.into(), bytes.into());
        self
    }
}

impl Resolver for InMemoryResolver {
    fn theme(&self, reference: &str) -> Option<String> {
        self.themes.get(reference).cloned()
    }

    fn asset(&self, name: &str) -> Option<Vec<u8>> {
        self.assets.get(name).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_registered_names_only() {
        let r = InMemoryResolver::new()
            .with_theme("./acme.theme.yaml", "theme: acme\n")
            .with_asset("logo", b"<svg/>".to_vec());
        assert_eq!(
            r.theme("./acme.theme.yaml").as_deref(),
            Some("theme: acme\n")
        );
        assert_eq!(r.asset("logo").as_deref(), Some(&b"<svg/>"[..]));
        assert!(r.theme("./other.theme.yaml").is_none());
        assert!(r.asset("nope").is_none());
    }

    #[test]
    fn works_through_a_trait_object() {
        let r: Box<dyn Resolver> = Box::new(InMemoryResolver::new());
        assert!(r.theme("./x").is_none());
    }
}
