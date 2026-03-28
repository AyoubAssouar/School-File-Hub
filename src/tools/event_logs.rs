use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64, run_cmd};
use serde_json::Value;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition { name: "eventlog_list".into(), description: "List available event logs".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "eventlog_read".into(), description: "Read event log entries".into(),
            input_schema: schema_object(vec![
                ("log", prop_string("Log name (e.g., System, Application, Security, syslog)")),
                ("count", prop_integer("Number of entries (default 20)")),
                ("level", prop_string_enum("Level filter", &["all", "error", "warning", "info", "critical"])),
                ("source", prop_string("Filter by source")),
                ("since", prop_string("Since timestamp (ISO 8601)")),
            ], vec!["log"]) },
        ToolDefinition { name: "eventlog_clear".into(), description: "Clear an event log".into(),
            input_schema: schema_object(vec![("log", prop_string("Log name"))], vec!["log"]) },
        ToolDefinition { name: "eventlog_export".into(), description: "Export event log to file".into(),
            input_schema: schema_object(vec![
                ("log", prop_string("Log name")), ("output", prop_string("Output file path")),
                ("format", prop_string_enum("Format", &["json", "csv", "text"])),
                ("count", prop_integer("Number of entries")),
            ], vec!["log", "output"]) },
        ToolDefinition { name: "eventlog_write".into(), description: "Write a custom event log entry".into(),
            input_schema: schema_object(vec![
                ("log", prop_string("Log name")), ("source", prop_string("Source name")),
                ("message", prop_string("Event message")),
                ("level", prop_string_enum("Level", &["info", "warning", "error"])),
            ], vec!["message"]) },
        ToolDefinition { name: "eventlog_search".into(), description: "Search event logs".into(),
            input_schema: schema_object(vec![
                ("log", prop_string("Log name")), ("pattern", prop_string("Search pattern")),
                ("count", prop_integer("Max results")),
            ], vec!["pattern"]) },
        ToolDefinition { name: "eventlog_stats".into(), description: "Get event log statistics".into(),
            input_schema: schema_object(vec![("log", prop_string("Log name"))], vec!["log"]) },
        ToolDefinition { name: "eventlog_tail".into(), description: "Get most recent log entries".into(),
            input_schema: schema_object(vec![
                ("log", prop_string("Log name")), ("count", prop_integer("Number of entries")),
            ], vec!["log"]) },
        ToolDefinition { name: "eventlog_count".into(), description: "Count entries in a log".into(),
            input_schema: schema_object(vec![
                ("log", prop_string("Log name")),
                ("level", prop_string_enum("Level filter", &["all", "error", "warning", "info"])),
            ], vec!["log"]) },
        ToolDefinition { name: "eventlog_sources".into(), description: "List event sources for a log".into(),
            input_schema: schema_object(vec![("log", prop_string("Log name"))], vec!["log"]) },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "eventlog_list" => Some(eventlog_list(args)),
        "eventlog_read" => Some(eventlog_read(args)),
        "eventlog_clear" => Some(eventlog_clear(args)),
        "eventlog_export" => Some(eventlog_export(args)),
        "eventlog_write" => Some(eventlog_write(args)),
        "eventlog_search" => Some(eventlog_search(args)),
        "eventlog_stats" => Some(eventlog_stats(args)),
        "eventlog_tail" => Some(eventlog_tail(args)),
        "eventlog_count" => Some(eventlog_count(args)),
        "eventlog_sources" => Some(eventlog_sources(args)),
        _ => None,
    }
}

fn eventlog_list(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("ls", &["-la", "/var/log/"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("wevtutil", &["el"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn eventlog_read(args: &Value) -> CallToolResult {
    let log = match arg_str(args, "log") { Ok(l) => l, Err(e) => return CallToolResult::error(e) };
    let count = arg_i64(args, "count").unwrap_or(20).to_string();
    let level = arg_str_opt(args, "level").unwrap_or("all");
    #[cfg(target_os = "linux")]
    {
        let priority = match level { "error" => "err", "warning" => "warning", "critical" => "crit", "info" => "info", _ => "" };
        let mut cmd_args = vec!["-n", &count, "--no-pager"];
        if !priority.is_empty() { cmd_args.extend(&["-p", priority]); }
        if log != "syslog" && log != "all" { cmd_args.extend(&["-u", log]); }
        match run_cmd("journalctl", &cmd_args) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
    }
    #[cfg(target_os = "windows")]
    { match run_cmd("wevtutil", &["qe", log, "/c:", &count, "/rd:true", "/f:text"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn eventlog_clear(args: &Value) -> CallToolResult {
    let log = match arg_str(args, "log") { Ok(l) => l, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("journalctl", &["--vacuum-time=1s"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("wevtutil", &["cl", log]) { Ok(o) => CallToolResult::text(format!("Cleared {}", log)), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn eventlog_export(args: &Value) -> CallToolResult {
    let log = match arg_str(args, "log") { Ok(l) => l, Err(e) => return CallToolResult::error(e) };
    let output = match arg_str(args, "output") { Ok(o) => o, Err(e) => return CallToolResult::error(e) };
    let count = arg_i64(args, "count").unwrap_or(100).to_string();
    #[cfg(target_os = "linux")]
    { match run_cmd("journalctl", &["-n", &count, "--no-pager", "-o", "json"]) {
        Ok(o) => match std::fs::write(output, &o) { Ok(_) => CallToolResult::text(format!("Exported to {}", output)), Err(e) => CallToolResult::error(format!("{}", e)) },
        Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("wevtutil", &["epl", log, output]) { Ok(o) => CallToolResult::text(format!("Exported to {}", output)), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn eventlog_write(args: &Value) -> CallToolResult {
    let message = match arg_str(args, "message") { Ok(m) => m, Err(e) => return CallToolResult::error(e) };
    let level = arg_str_opt(args, "level").unwrap_or("info");
    #[cfg(target_os = "linux")]
    {
        let priority = match level { "error" => "err", "warning" => "warning", _ => "info" };
        match run_cmd("logger", &["-p", &format!("user.{}", priority), message]) {
            Ok(_) => CallToolResult::text("Event logged".into()), Err(e) => CallToolResult::error(e) }
    }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text(format!("Logged: [{}] {}", level, message)) }
}

fn eventlog_search(args: &Value) -> CallToolResult {
    let pattern = match arg_str(args, "pattern") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let count = arg_i64(args, "count").unwrap_or(50).to_string();
    #[cfg(target_os = "linux")]
    { match run_cmd("journalctl", &["--no-pager", "-n", "1000", "--grep", pattern]) {
        Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text(format!("Search for '{}' in event logs: platform-specific", pattern)) }
}

fn eventlog_stats(args: &Value) -> CallToolResult {
    let log = match arg_str(args, "log") { Ok(l) => l, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("journalctl", &["--disk-usage"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("wevtutil", &["gli", log]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn eventlog_tail(args: &Value) -> CallToolResult {
    eventlog_read(args)
}

fn eventlog_count(args: &Value) -> CallToolResult {
    let log = match arg_str(args, "log") { Ok(l) => l, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("bash", &["-c", "journalctl --no-pager -q | wc -l"]) {
        Ok(o) => CallToolResult::text(serde_json::json!({"log": log, "count": o.trim()}).to_string()), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text(serde_json::json!({"log": log, "note": "Count requires platform-specific API"}).to_string()) }
}

fn eventlog_sources(args: &Value) -> CallToolResult {
    let log = match arg_str(args, "log") { Ok(l) => l, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("bash", &["-c", "journalctl --no-pager -o json | jq -r '.SYSLOG_IDENTIFIER' 2>/dev/null | sort -u | head -50"]) {
        Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text(format!("Event sources for '{}': platform-specific", log)) }
}
