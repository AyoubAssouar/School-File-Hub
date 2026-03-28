pub mod filesystem;
pub mod processes;
pub mod services;
pub mod network;
pub mod registry;
pub mod system;
pub mod ui_automation;
pub mod user_accounts;
pub mod firewall;
pub mod scheduled_tasks;
pub mod event_logs;
pub mod compression;
pub mod crypto;
pub mod database;
pub mod git;
pub mod package_managers;
pub mod hardware;
pub mod media;
pub mod automation;
pub mod utilities;

use crate::protocol::{CallToolResult, ToolDefinition};
use serde_json::Value;

/// Collect all tool definitions from every module
pub fn all_tool_definitions() -> Vec<ToolDefinition> {
    let mut tools = Vec::with_capacity(600);
    tools.extend(filesystem::definitions());
    tools.extend(processes::definitions());
    tools.extend(services::definitions());
    tools.extend(network::definitions());
    tools.extend(registry::definitions());
    tools.extend(system::definitions());
    tools.extend(ui_automation::definitions());
    tools.extend(user_accounts::definitions());
    tools.extend(firewall::definitions());
    tools.extend(scheduled_tasks::definitions());
    tools.extend(event_logs::definitions());
    tools.extend(compression::definitions());
    tools.extend(crypto::definitions());
    tools.extend(database::definitions());
    tools.extend(git::definitions());
    tools.extend(package_managers::definitions());
    tools.extend(hardware::definitions());
    tools.extend(media::definitions());
    tools.extend(automation::definitions());
    tools.extend(utilities::definitions());
    tools
}

/// Dispatch a tool call to the appropriate handler
pub fn dispatch(name: &str, args: &Value) -> CallToolResult {
    // Route by prefix
    if let Some(result) = filesystem::dispatch(name, args) { return result; }
    if let Some(result) = processes::dispatch(name, args) { return result; }
    if let Some(result) = services::dispatch(name, args) { return result; }
    if let Some(result) = network::dispatch(name, args) { return result; }
    if let Some(result) = registry::dispatch(name, args) { return result; }
    if let Some(result) = system::dispatch(name, args) { return result; }
    if let Some(result) = ui_automation::dispatch(name, args) { return result; }
    if let Some(result) = user_accounts::dispatch(name, args) { return result; }
    if let Some(result) = firewall::dispatch(name, args) { return result; }
    if let Some(result) = scheduled_tasks::dispatch(name, args) { return result; }
    if let Some(result) = event_logs::dispatch(name, args) { return result; }
    if let Some(result) = compression::dispatch(name, args) { return result; }
    if let Some(result) = crypto::dispatch(name, args) { return result; }
    if let Some(result) = database::dispatch(name, args) { return result; }
    if let Some(result) = git::dispatch(name, args) { return result; }
    if let Some(result) = package_managers::dispatch(name, args) { return result; }
    if let Some(result) = hardware::dispatch(name, args) { return result; }
    if let Some(result) = media::dispatch(name, args) { return result; }
    if let Some(result) = automation::dispatch(name, args) { return result; }
    if let Some(result) = utilities::dispatch(name, args) { return result; }

    CallToolResult::error(format!("Unknown tool: {}", name))
}

/// Helper: get a string arg or return an error
pub fn arg_str<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .ok_or_else(|| format!("Missing required argument: {}", key))
}

/// Helper: get an optional string arg
pub fn arg_str_opt<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(|v| v.as_str())
}

/// Helper: get a boolean arg with default
pub fn arg_bool(args: &Value, key: &str, default: bool) -> bool {
    args.get(key).and_then(|v| v.as_bool()).unwrap_or(default)
}

/// Helper: get an integer arg
pub fn arg_i64(args: &Value, key: &str) -> Option<i64> {
    args.get(key).and_then(|v| v.as_i64())
}

/// Helper: get a u64 arg
pub fn arg_u64(args: &Value, key: &str) -> Option<u64> {
    args.get(key).and_then(|v| v.as_u64())
}

/// Helper: get a float arg
pub fn arg_f64(args: &Value, key: &str) -> Option<f64> {
    args.get(key).and_then(|v| v.as_f64())
}

/// Helper: run a system command and return output
pub fn run_cmd(program: &str, args: &[&str]) -> Result<String, String> {
    match std::process::Command::new(program).args(args).output() {
        Ok(output) => {
            if output.status.success() {
                Ok(String::from_utf8_lossy(&output.stdout).to_string())
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr);
                let stdout = String::from_utf8_lossy(&output.stdout);
                Err(format!("Command failed (exit {}): {} {}", 
                    output.status.code().unwrap_or(-1), stderr, stdout))
            }
        }
        Err(e) => Err(format!("Failed to execute {}: {}", program, e)),
    }
}

/// Helper: run a command with full string args
pub fn run_cmd_string(program: &str, args: &[String]) -> Result<String, String> {
    let args_ref: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    run_cmd(program, &args_ref)
}
