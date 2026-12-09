//! Typed MCP arguments → plugin string-params syntax.

use xtop_plugin_samurai::actions;

/// Translate typed MCP arguments into the plugin's string params syntax.
/// Returns the params string, or a JSON-RPC error message for bad arguments.
pub(super) fn build_params(action: &str, args: &serde_json::Value) -> Result<String, String> {
    match action {
        actions::PROCESSES_TOP => {
            let count = args.get("count").and_then(|c| c.as_i64()).unwrap_or(10);
            let filter = args.get("filter").and_then(|f| f.as_str());
            Ok(match filter {
                Some(f) => format!("{count},filter={f}"),
                None => count.to_string(),
            })
        }

        actions::PROCESSES_SEARCH => {
            let pattern = args.get("pattern").and_then(|p| p.as_str()).unwrap_or("");
            let fields = args.get("fields").and_then(|f| f.as_str());
            Ok(match fields {
                Some(f) => format!("{pattern},fields={f}"),
                None => pattern.to_string(),
            })
        }

        actions::PROCESS_INFO | actions::PROCESS_KILL => {
            match args.get("pid").and_then(|p| p.as_i64()) {
                Some(pid) => Ok(pid.to_string()),
                None => Err("missing required argument: pid".to_string()),
            }
        }

        actions::THRESHOLD_SET => {
            let cpu = match args.get("cpu").and_then(|c| c.as_f64()) {
                Some(v) => v,
                None => return Err("missing required argument: cpu".to_string()),
            };
            let mem = match args.get("mem").and_then(|m| m.as_f64()) {
                Some(v) => v,
                None => return Err("missing required argument: mem".to_string()),
            };
            let disk = match args.get("disk").and_then(|d| d.as_f64()) {
                Some(v) => v,
                None => return Err("missing required argument: disk".to_string()),
            };
            Ok(format!("{cpu},{mem},{disk}"))
        }

        actions::CONFIG_SET => {
            if let Some(ms) = args.get("interval_ms").and_then(|v| v.as_i64()) {
                Ok(format!("interval_ms={ms}"))
            } else if let Some(theme) = args.get("theme").and_then(|v| v.as_str()) {
                Ok(format!("theme={theme}"))
            } else if let Some(layout) = args.get("layout").and_then(|v| v.as_str()) {
                Ok(format!("layout={layout}"))
            } else {
                Err("expected interval_ms, theme, or layout".to_string())
            }
        }

        actions::SYSTEM_SUMMARY
        | actions::THRESHOLD_GET
        | actions::CONFIG_GET
        | actions::PROCESS_ALERTS
        | actions::ALERTS_STATUS
        | actions::PLUGIN_STATUS => Ok(String::new()),

        _ => Err(format!("no parameter mapping for action: {action}")),
    }
}
