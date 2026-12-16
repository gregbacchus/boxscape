//! Pure diagram logic for boxscape: model, validation, layout, rendering.
//!
//! This crate performs no I/O and reads no clock, environment, or RNG (INV-D2).

/// Crate version, exposed for `--version` and MCP server info.
#[must_use]
pub const fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_present() {
        assert_ne!(version(), "");
    }
}
