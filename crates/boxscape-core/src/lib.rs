//! Pure diagram logic for boxscape: model, validation, layout, rendering.
//!
//! This crate performs no I/O and reads no clock, environment, or RNG (INV-D2).

// `Diagnostic` is the error type throughout; boxing it everywhere would only add noise.
#![allow(clippy::result_large_err)]

pub mod canon;
pub mod diag;
pub mod limits;
pub mod model;
pub mod resolver;
pub mod schema;
pub mod theme;
pub mod validate;
pub mod value;
pub mod yaml;

pub use yaml::{Parsed, parse};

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
