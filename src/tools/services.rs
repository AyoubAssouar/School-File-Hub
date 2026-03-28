use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64, run_cmd};
use serde_json::Value;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition { name: "svc_list".into(), description: "List system services".into(),
            input_schema: schema_object(vec![
                ("filter", prop_string("Filter by name")),
                ("state", prop_string_enum("Filter by state", &["all", "running", "stopped", "paused"])),
            ], vec![]),
        },
        ToolDefinition { name: "svc_status".into(), description: "Get service status and config".into(),
            input_schema: schema_object(vec![("name", prop_string("Service name"))], vec!["name"]),
        },
        ToolDefinition { name: "svc_start".into(), description: "Start a service".into(),
            input_schema: schema_object(vec![("name", prop_string("Service name"))], vec!["name"]),
        },
        ToolDefinition { name: "svc_stop".into(), description: "Stop a service".into(),
            input_schema: schema_object(vec![("name", prop_string("Service name"))], vec!["name"]),
        },
        ToolDefinition { name: "svc_restart".into(), description: "Restart a service".into(),
            input_schema: schema_object(vec![("name", prop_string("Service name"))], vec!["name"]),
        },
        ToolDefinition { name: "svc_enable".into(), description: "Enable a service (set to auto start)".into(),
            input_schema: schema_object(vec![("name", prop_string("Service name"))], vec!["name"]),
        },
        ToolDefinition { name: "svc_disable".into(), description: "Disable a service".into(),
            input_schema: schema_object(vec![("name", prop_string("Service name"))], vec!["name"]),
        },
        ToolDefinition { name: "svc_set_startup".into(), description: "Set service startup type".into(),
            input_schema: schema_object(vec![
                ("name", prop_string("Service name")),
                ("startup_type", prop_string_enum("Startup type", &["auto", "manual", "disabled", "delayed-auto"])),
            ], vec!["name", "startup_type"]),
        },
        ToolDefinition { name: "svc_create".into(), description: "Create a new service".into(),
            input_schema: schema_object(vec![
                ("name", prop_string("Service name")),
                ("display_name", prop_string("Display name")),
                ("binary_path", prop_string("Path to executable")),
                ("startup_type", prop_string_enum("Startup type", &["auto", "manual", "disabled"])),
                ("description", prop_string("Service description")),
            ], vec!["name", "binary_path"]),
        },
        ToolDefinition { name: "svc_delete".into(), description: "Delete a service".into(),
            input_schema: schema_object(vec![("name", prop_string("Service name"))], vec!["name"]),
        },
        ToolDefinition { name: "svc_description_get".into(), description: "Get service description".into(),
            input_schema: schema_object(vec![("name", prop_string("Service name"))], vec!["name"]),
        },
        ToolDefinition { name: "svc_description_set".into(), description: "Set service description".into(),
            input_schema: schema_object(vec![
                ("name", prop_string("Service name")),
                ("description", prop_string("Description text")),
            ], vec!["name", "description"]),
        },
        ToolDefinition { name: "svc_dependencies".into(), description: "List service dependencies".into(),
            input_schema: schema_object(vec![("name", prop_string("Service name"))], vec!["name"]),
        },
        ToolDefinition { name: "svc_dependents".into(), description: "List services that depend on this service".into(),
            input_schema: schema_object(vec![("name", prop_string("Service name"))], vec!["name"]),
        },
        ToolDefinition { name: "svc_failure_actions".into(), description: "Get/set service failure recovery actions".into(),
            input_schema: schema_object(vec![
                ("name", prop_string("Service name")),
                ("action", prop_string_enum("Failure action", &["restart", "reboot", "run_command", "none"])),
                ("delay_ms", prop_integer("Delay before action in milliseconds")),
            ], vec!["name"]),
        },
        ToolDefinition { name: "svc_credentials".into(), description: "Set service logon credentials".into(),
            input_schema: schema_object(vec![
                ("name", prop_string("Service name")),
                ("username", prop_string("Username (e.g., LocalSystem, .\\username)")),
                ("password", prop_string("Password")),
            ], vec!["name", "username"]),
        },
        ToolDefinition { name: "svc_is_running".into(), description: "Check if a service is running".into(),
            input_schema: schema_object(vec![("name", prop_string("Service name"))], vec!["name"]),
        },
        ToolDefinition { name: "svc_pid".into(), description: "Get PID of a running service".into(),
            input_schema: schema_object(vec![("name", prop_string("Service name"))], vec!["name"]),
        },
        ToolDefinition { name: "svc_logs".into(), description: "Get recent log entries for a service".into(),
            input_schema: schema_object(vec![
                ("name", prop_string("Service name")),
                ("lines", prop_integer("Number of log lines")),
            ], vec!["name"]),
        },
        ToolDefinition { name: "svc_config".into(), description: "Get full service configuration".into(),
            input_schema: schema_object(vec![("name", prop_string("Service name"))], vec!["name"]),
        },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "svc_list" => Some(svc_list(args)),
        "svc_status" => Some(svc_status(args)),
        "svc_start" => Some(svc_start(args)),
        "svc_stop" => Some(svc_stop(args)),
        "svc_restart" => Some(svc_restart(args)),
        "svc_enable" => Some(svc_enable(args)),
        "svc_disable" => Some(svc_disable(args)),
        "svc_set_startup" => Some(svc_set_startup(args)),
        "svc_create" => Some(svc_create(args)),
        "svc_delete" => Some(svc_delete(args)),
        "svc_description_get" => Some(svc_description_get(args)),
        "svc_description_set" => Some(svc_description_set(args)),
        "svc_dependencies" => Some(svc_dependencies(args)),
        "svc_dependents" => Some(svc_dependents(args)),
        "svc_failure_actions" => Some(svc_failure_actions(args)),
        "svc_credentials" => Some(svc_credentials(args)),
        "svc_is_running" => Some(svc_is_running(args)),
        "svc_pid" => Some(svc_pid(args)),
        "svc_logs" => Some(svc_logs(args)),
        "svc_config" => Some(svc_config(args)),
        _ => None,
    }
}

// Cross-platform service management using systemctl (Linux) or sc (Windows)

fn svc_cmd(args: &[&str]) -> Result<String, String> {
    #[cfg(target_os = "linux")]
    { run_cmd("systemctl", args) }
    #[cfg(target_os = "windows")]
    { run_cmd("sc", args) }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { Err("Service management not supported on this platform".into()) }
}

fn svc_list(args: &Value) -> CallToolResult {
    let state = arg_str_opt(args, "state").unwrap_or("all");
    let filter = arg_str_opt(args, "filter");

    #[cfg(target_os = "linux")]
    {
        let cmd_args = match state {
            "running" => vec!["list-units", "--type=service", "--state=running", "--no-pager", "--plain"],
            "stopped" => vec!["list-units", "--type=service", "--state=dead,inactive", "--no-pager", "--plain"],
            _ => vec!["list-units", "--type=service", "--all", "--no-pager", "--plain"],
        };
        match run_cmd("systemctl", &cmd_args) {
            Ok(output) => {
                let lines: Vec<&str> = if let Some(f) = filter {
                    output.lines().filter(|l| l.to_lowercase().contains(&f.to_lowercase())).collect()
                } else {
                    output.lines().collect()
                };
                CallToolResult::text(lines.join("\n"))
            }
            Err(e) => CallToolResult::error(e),
        }
    }
    #[cfg(target_os = "windows")]
    {
        let cmd_args = match state {
            "running" => vec!["query", "type=", "service", "state=", "active"],
            "stopped" => vec!["query", "type=", "service", "state=", "inactive"],
            _ => vec!["query", "type=", "service", "state=", "all"],
        };
        match run_cmd("sc", &cmd_args) {
            Ok(output) => {
                let lines: Vec<&str> = if let Some(f) = filter {
                    output.lines().filter(|l| l.to_lowercase().contains(&f.to_lowercase())).collect()
                } else {
                    output.lines().collect()
                };
                CallToolResult::text(lines.join("\n"))
            }
            Err(e) => CallToolResult::error(e),
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        CallToolResult::error("Service management not supported on this platform".into())
    }
}

fn svc_status(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("systemctl", &["status", name, "--no-pager"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("sc", &["query", name]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn svc_start(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("systemctl", &["start", name]) { Ok(_) => CallToolResult::text(format!("Started {}", name)), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("sc", &["start", name]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn svc_stop(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("systemctl", &["stop", name]) { Ok(_) => CallToolResult::text(format!("Stopped {}", name)), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("sc", &["stop", name]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn svc_restart(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("systemctl", &["restart", name]) { Ok(_) => CallToolResult::text(format!("Restarted {}", name)), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    {
        let _ = run_cmd("sc", &["stop", name]);
        std::thread::sleep(std::time::Duration::from_secs(2));
        match run_cmd("sc", &["start", name]) { Ok(o) => CallToolResult::text(format!("Restarted {}", name)), Err(e) => CallToolResult::error(e) }
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn svc_enable(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("systemctl", &["enable", name]) { Ok(_) => CallToolResult::text(format!("Enabled {}", name)), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("sc", &["config", name, "start=", "auto"]) { Ok(_) => CallToolResult::text(format!("Enabled {}", name)), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn svc_disable(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("systemctl", &["disable", name]) { Ok(_) => CallToolResult::text(format!("Disabled {}", name)), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("sc", &["config", name, "start=", "disabled"]) { Ok(_) => CallToolResult::text(format!("Disabled {}", name)), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn svc_set_startup(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    let startup_type = match arg_str(args, "startup_type") { Ok(s) => s, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    {
        match startup_type {
            "auto" => { let _ = run_cmd("systemctl", &["enable", name]); },
            "disabled" => { let _ = run_cmd("systemctl", &["disable", name]); },
            _ => {}
        }
        CallToolResult::text(format!("Set {} startup to {}", name, startup_type))
    }
    #[cfg(target_os = "windows")]
    {
        let sc_type = match startup_type {
            "auto" => "auto",
            "manual" => "demand",
            "disabled" => "disabled",
            "delayed-auto" => "delayed-auto",
            _ => return CallToolResult::error(format!("Unknown startup type: {}", startup_type)),
        };
        match run_cmd("sc", &["config", name, "start=", sc_type]) {
            Ok(_) => CallToolResult::text(format!("Set {} startup to {}", name, startup_type)),
            Err(e) => CallToolResult::error(e),
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn svc_create(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    let binary_path = match arg_str(args, "binary_path") { Ok(b) => b, Err(e) => return CallToolResult::error(e) };
    let display_name = arg_str_opt(args, "display_name").unwrap_or(name);
    #[cfg(target_os = "windows")]
    {
        let binpath_arg = format!("binPath= {}", binary_path);
        let display_arg = format!("DisplayName= {}", display_name);
        match run_cmd("sc", &["create", name, &binpath_arg, &display_arg]) {
            Ok(o) => CallToolResult::text(format!("Created service {}: {}", name, o.trim())),
            Err(e) => CallToolResult::error(e),
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        CallToolResult::text(format!("Service creation is Windows-specific. On Linux, create a systemd unit file at /etc/systemd/system/{}.service", name))
    }
}

fn svc_delete(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "windows")]
    { match run_cmd("sc", &["delete", name]) { Ok(o) => CallToolResult::text(format!("Deleted {}: {}", name, o.trim())), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    { CallToolResult::text(format!("On Linux, remove the unit file: rm /etc/systemd/system/{}.service && systemctl daemon-reload", name)) }
}

fn svc_description_get(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("systemctl", &["show", name, "--property=Description", "--no-pager"]) { Ok(o) => CallToolResult::text(o.trim().to_string()), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("sc", &["qdescription", name]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn svc_description_set(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    let desc = match arg_str(args, "description") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "windows")]
    { match run_cmd("sc", &["description", name, desc]) { Ok(_) => CallToolResult::text(format!("Set description for {}", name)), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    { CallToolResult::text("Description is set in the systemd unit file on Linux".into()) }
}

fn svc_dependencies(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("systemctl", &["show", name, "--property=Requires,Wants,After", "--no-pager"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("sc", &["enumdepend", name]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn svc_dependents(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("systemctl", &["list-dependencies", name, "--reverse", "--no-pager"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("sc", &["enumdepend", name]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn svc_failure_actions(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    let action = arg_str_opt(args, "action");
    if let Some(act) = action {
        #[cfg(target_os = "windows")]
        {
            let delay = arg_i64(args, "delay_ms").unwrap_or(60000).to_string();
            let sc_action = match act {
                "restart" => format!("restart/{}", delay),
                "reboot" => format!("reboot/{}", delay),
                "run_command" => format!("run/{}", delay),
                _ => format!("/{}", delay),
            };
            match run_cmd("sc", &["failure", name, "actions=", &sc_action, "reset=", "86400"]) {
                Ok(o) => CallToolResult::text(format!("Set failure action: {}", o.trim())),
                Err(e) => CallToolResult::error(e),
            }
        }
        #[cfg(not(target_os = "windows"))]
        { CallToolResult::text("Failure actions are configured in systemd unit file (Restart=, RestartSec=)".into()) }
    } else {
        #[cfg(target_os = "windows")]
        { match run_cmd("sc", &["qfailure", name]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
        #[cfg(target_os = "linux")]
        { match run_cmd("systemctl", &["show", name, "--property=Restart,RestartSec", "--no-pager"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        { CallToolResult::error("Not supported".into()) }
    }
}

fn svc_credentials(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    let username = match arg_str(args, "username") { Ok(u) => u, Err(e) => return CallToolResult::error(e) };
    let password = arg_str_opt(args, "password").unwrap_or("");
    #[cfg(target_os = "windows")]
    {
        let obj_arg = format!("obj= {}", username);
        let pass_arg = format!("password= {}", password);
        match run_cmd("sc", &["config", name, &obj_arg, &pass_arg]) {
            Ok(_) => CallToolResult::text(format!("Set credentials for {} to {}", name, username)),
            Err(e) => CallToolResult::error(e),
        }
    }
    #[cfg(not(target_os = "windows"))]
    { CallToolResult::text("Service credentials are configured in systemd unit file (User=, Group=)".into()) }
}

fn svc_is_running(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    {
        match run_cmd("systemctl", &["is-active", name]) {
            Ok(o) => {
                let running = o.trim() == "active";
                CallToolResult::text(serde_json::json!({"name": name, "running": running, "state": o.trim()}).to_string())
            }
            Err(_) => CallToolResult::text(serde_json::json!({"name": name, "running": false}).to_string()),
        }
    }
    #[cfg(target_os = "windows")]
    {
        match run_cmd("sc", &["query", name]) {
            Ok(o) => {
                let running = o.contains("RUNNING");
                CallToolResult::text(serde_json::json!({"name": name, "running": running}).to_string())
            }
            Err(e) => CallToolResult::error(e),
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn svc_pid(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("systemctl", &["show", name, "--property=MainPID", "--no-pager"]) { Ok(o) => CallToolResult::text(o.trim().to_string()), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("sc", &["queryex", name]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn svc_logs(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    let lines = arg_i64(args, "lines").unwrap_or(50).to_string();
    #[cfg(target_os = "linux")]
    { match run_cmd("journalctl", &["-u", name, "-n", &lines, "--no-pager"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("Service logs: use Event Viewer on Windows or journalctl on Linux".into()) }
}

fn svc_config(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("systemctl", &["show", name, "--no-pager"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("sc", &["qc", name]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}
