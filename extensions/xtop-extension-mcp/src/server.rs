//! JSON-RPC 2.0 stdio server loop and MCP method handlers.

use std::io::{self, BufRead, Write};

use xtop_extension_api::{ExtensionContext, ExtensionError};
use xtop_plugin_samurai::PLUGIN_ID;

use crate::params::build_params;
use crate::tools::{action_for_tool, tool_description, tool_input_schema, tool_name};

pub(super) const SERVER_NAME: &str = "xtop";
pub(super) const PROTOCOL_VERSION: &str = "2024-11-05";

pub(super) fn run_mcp_server(ctx: &mut ExtensionContext) -> Result<(), ExtensionError> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut stdout_lock = stdout.lock();

    for line in stdin.lock().lines() {
        let line = line.map_err(|e| ExtensionError::Fatal(format!("stdin read error: {e}")))?;
        if line.trim().is_empty() {
            continue;
        }

        let response = handle_line(&line, ctx)?;
        let response_line = serde_json::to_string(&response)
            .map_err(|e| ExtensionError::Fatal(format!("serialize error: {e}")))?;
        writeln!(stdout_lock, "{response_line}")
            .map_err(|e| ExtensionError::Fatal(format!("stdout write error: {e}")))?;
        stdout_lock
            .flush()
            .map_err(|e| ExtensionError::Fatal(format!("stdout flush error: {e}")))?;
    }

    Ok(())
}

/// Parse and answer one non-empty JSON-RPC line.
///
/// Mirrors the stdio loop's error behavior: malformed JSON yields
/// `ExtensionError::Recoverable` (the server stops with an error), while
/// every well-formed request yields a JSON-RPC response object.
pub(super) fn handle_line(
    line: &str,
    ctx: &mut ExtensionContext,
) -> Result<serde_json::Value, ExtensionError> {
    let parsed: serde_json::Value = serde_json::from_str(line)
        .map_err(|e| ExtensionError::Recoverable(format!("invalid JSON-RPC: {e}")))?;

    let id = parsed.get("id").cloned();
    let method = parsed.get("method").and_then(|m| m.as_str()).unwrap_or("");
    let params = parsed
        .get("params")
        .cloned()
        .unwrap_or(serde_json::Value::Null);

    Ok(match method {
        "initialize" => handle_initialize(id, &params),
        "tools/list" => handle_tools_list(id),
        "tools/call" => handle_tools_call(id, &params, ctx),
        _ => make_error(id, -32601, format!("Method not found: {method}")),
    })
}

// ---------------------------------------------------------------------------
// JSON-RPC helpers
// ---------------------------------------------------------------------------

fn make_result(id: Option<serde_json::Value>, result: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result
    })
}

fn make_error(id: Option<serde_json::Value>, code: i32, message: String) -> serde_json::Value {
    serde_json::json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message }
    })
}

// ---------------------------------------------------------------------------
// MCP: initialize
// ---------------------------------------------------------------------------

pub(super) fn handle_initialize(
    id: Option<serde_json::Value>,
    _params: &serde_json::Value,
) -> serde_json::Value {
    make_result(
        id,
        serde_json::json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": { "tools": {} },
            "serverInfo": { "name": SERVER_NAME, "version": env!("CARGO_PKG_VERSION") }
        }),
    )
}

// ---------------------------------------------------------------------------
// MCP: tools/list
// ---------------------------------------------------------------------------

fn handle_tools_list(id: Option<serde_json::Value>) -> serde_json::Value {
    let tools: Vec<serde_json::Value> = crate::tools::TOOL_ACTIONS
        .iter()
        .map(|action| {
            serde_json::json!({
                "name": tool_name(action),
                "description": tool_description(action),
                "inputSchema": tool_input_schema(action),
            })
        })
        .collect();

    make_result(id, serde_json::json!({ "tools": tools }))
}

// ---------------------------------------------------------------------------
// MCP: tools/call
// ---------------------------------------------------------------------------

pub(super) fn handle_tools_call(
    id: Option<serde_json::Value>,
    params: &serde_json::Value,
    ctx: &mut ExtensionContext,
) -> serde_json::Value {
    let name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or(serde_json::Value::Null);

    let action = match action_for_tool(name) {
        Some(action) => action,
        None => return make_error(id, -32601, format!("Tool not found: {name}")),
    };

    let params_str = match build_params(action, &args) {
        Ok(p) => p,
        Err(e) => return make_error(id, -32602, e),
    };

    // Tick to refresh data (also ticks plugins).
    ctx.tick();

    // Execute the action on the hosted plugin.
    match ctx.execute_plugin(PLUGIN_ID, action, &params_str) {
        Ok(json_str) => make_result(
            id,
            serde_json::json!({
                "content": [{"type": "text", "text": json_str}]
            }),
        ),
        Err(e) => make_error(id, -32000, e.to_string()),
    }
}
