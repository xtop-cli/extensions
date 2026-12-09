//! MCP (Model Context Protocol) server extension for xtop.
//!
//! Runs on stdio transport and exposes xtop's plugins (the `samurai`
//! plugin) as MCP tools through the `xtop-extension-api` host contract.
//! Any MCP-compatible AI (Claude Desktop, Cline, etc.) can connect via:
//!
//! ```json
//! {
//!   "mcpServers": {
//!     "xtop": {
//!       "command": "xtop",
//!       "args": ["mcp"]
//!     }
//!   }
//! }
//! ```
//!
//! Protocol: JSON-RPC 2.0 over stdin/stdout (one JSON object per line).
//!
//! The extension is kernel-agnostic: every tool call is executed through
//! [`ExtensionContext`], which the kernel resolves against its hosted
//! plugins. It depends on `xtop-plugin-samurai` at compile time so the
//! plugin id (`PLUGIN_ID`) and the 12 action names (`actions::*`) are
//! single-sourced (DR-6): the MCP tool table is generated from those
//! constants instead of a hand-maintained string list.
//!
//! # Module layout
//!
//! [`tools`] generates the tool table from Samurai's action constants,
//! [`params`] maps typed MCP arguments to the plugin string syntax, and
//! [`server`] implements the JSON-RPC stdio loop.

mod params;
mod server;
mod tools;

#[cfg(test)]
mod tests;

use xtop_extension_api::{Extension, ExtensionContext, ExtensionError, ExtensionManifest};

use server::run_mcp_server;

/// The MCP extension: provides the `mcp` server.
#[derive(Debug, Default)]
pub struct McpExtension;

impl McpExtension {
    pub fn new() -> Self {
        Self
    }
}

impl Extension for McpExtension {
    fn manifest(&self) -> ExtensionManifest {
        ExtensionManifest {
            id: "mcp".to_string(),
            name: "xtop MCP server".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            description: "Exposes xtop system monitoring and its plugins as MCP tools".to_string(),
            servers: vec!["mcp".to_string()],
        }
    }

    fn run_server(
        &mut self,
        server_id: &str,
        ctx: &mut ExtensionContext,
    ) -> Result<(), ExtensionError> {
        if server_id != "mcp" {
            return Err(ExtensionError::Unknown(format!(
                "server '{server_id}' is not provided by this extension"
            )));
        }
        run_mcp_server(ctx)
    }
}
