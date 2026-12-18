//! MCP server for boxscape (stdio transport). stdout is the protocol channel (INV-I2).

pub mod skills;

/// Name advertised in MCP server info.
pub const SERVER_NAME: &str = "boxscape";
