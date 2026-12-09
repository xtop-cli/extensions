//! Tool table generated from the samurai plugin's exported action constants.
//!
//! Tool name = action with '.' replaced by '_' (system.summary ->
//! system_summary).

use xtop_plugin_samurai::actions;

/// The samurai actions exposed as MCP tools, in tools/list order.
pub(super) const TOOL_ACTIONS: [&str; 12] = [
    actions::SYSTEM_SUMMARY,
    actions::PROCESSES_TOP,
    actions::PROCESSES_SEARCH,
    actions::PROCESS_INFO,
    actions::PROCESS_KILL,
    actions::THRESHOLD_SET,
    actions::THRESHOLD_GET,
    actions::CONFIG_GET,
    actions::CONFIG_SET,
    actions::PROCESS_ALERTS,
    actions::ALERTS_STATUS,
    actions::PLUGIN_STATUS,
];

/// MCP tool name for a samurai action.
pub(crate) fn tool_name(action: &str) -> String {
    action.replace('.', "_")
}

/// Resolve an MCP tool name back to its samurai action constant.
pub(crate) fn action_for_tool(tool: &str) -> Option<&'static str> {
    TOOL_ACTIONS
        .iter()
        .copied()
        .find(|a| a.replace('.', "_") == tool)
}

pub(super) fn tool_description(action: &str) -> &'static str {
    match action {
        actions::SYSTEM_SUMMARY => {
            "Get a high-level system health summary (CPU, memory, disks, network, uptime, hostname)"
        }
        actions::PROCESSES_TOP => "Get top N processes by CPU usage, with optional regex filter",
        actions::PROCESSES_SEARCH => {
            "Search processes using regex. Fields: name, cmd, user, state, exe, cwd"
        }
        actions::PROCESS_INFO => {
            "Get detailed info about a process by PID (includes exe, ppid, threads, cwd)"
        }
        actions::PROCESS_KILL => "Terminate a process by PID",
        actions::THRESHOLD_SET => "Set alert thresholds for CPU, memory, and disk (percentages)",
        actions::THRESHOLD_GET => "Get current alert threshold values",
        actions::CONFIG_GET => "Get current xtop configuration",
        actions::CONFIG_SET => "Update configuration: interval_ms, theme, or layout",
        actions::PROCESS_ALERTS => {
            "Get all heuristic alerts as a JSON array (suspicious_exe_path, masquerading, known_threat, pipe_download, orphan, privilege_escalation, browser_child, thread_anomaly, fd_anomaly, spawn_storm)"
        }
        actions::ALERTS_STATUS => "Get alert summary with counts by severity (critical, warning, info)",
        actions::PLUGIN_STATUS => "Get Samurai plugin internal status",
        _ => "Execute a Samurai plugin action",
    }
}

pub(super) fn tool_input_schema(action: &str) -> serde_json::Value {
    match action {
        actions::SYSTEM_SUMMARY
        | actions::THRESHOLD_GET
        | actions::CONFIG_GET
        | actions::PROCESS_ALERTS
        | actions::ALERTS_STATUS
        | actions::PLUGIN_STATUS => {
            serde_json::json!({ "type": "object", "properties": {} })
        }
        actions::PROCESSES_TOP => serde_json::json!({
            "type": "object",
            "properties": {
                "count": { "type": "integer", "description": "Number of processes (default 10)", "default": 10 },
                "filter": { "type": "string", "description": "Optional regex to filter by name or command" }
            }
        }),
        actions::PROCESSES_SEARCH => serde_json::json!({
            "type": "object",
            "properties": {
                "pattern": { "type": "string", "description": "Regex pattern" },
                "fields": { "type": "string", "description": "Fields to search: name,cmd,user,state,exe,cwd (default: name)" }
            },
            "required": ["pattern"]
        }),
        actions::PROCESS_INFO | actions::PROCESS_KILL => serde_json::json!({
            "type": "object",
            "properties": {
                "pid": { "type": "integer", "description": "Process ID" }
            },
            "required": ["pid"]
        }),
        actions::THRESHOLD_SET => serde_json::json!({
            "type": "object",
            "properties": {
                "cpu": { "type": "number", "description": "CPU threshold" },
                "mem": { "type": "number", "description": "Memory threshold" },
                "disk": { "type": "number", "description": "Disk threshold" }
            },
            "required": ["cpu", "mem", "disk"]
        }),
        actions::CONFIG_SET => serde_json::json!({
            "type": "object",
            "properties": {
                "interval_ms": { "type": "integer", "description": "Update interval in milliseconds" },
                "theme": { "type": "string", "description": "Theme name" },
                "layout": { "type": "string", "description": "Layout name" }
            }
        }),
        _ => serde_json::json!({ "type": "object", "properties": {} }),
    }
}
