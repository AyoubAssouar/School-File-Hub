use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64, run_cmd};
use serde_json::Value;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition { name: "fw_list_rules".into(), description: "List firewall rules".into(),
            input_schema: schema_object(vec![
                ("filter", prop_string("Filter by name")),
                ("direction", prop_string_enum("Direction", &["in", "out", "all"])),
            ], vec![]) },
        ToolDefinition { name: "fw_add_rule".into(), description: "Add a firewall rule".into(),
            input_schema: schema_object(vec![
                ("name", prop_string("Rule name")),
                ("direction", prop_string_enum("Direction", &["in", "out"])),
                ("action", prop_string_enum("Action", &["allow", "block"])),
                ("protocol", prop_string_enum("Protocol", &["tcp", "udp", "any"])),
                ("port", prop_string("Port number or range")),
                ("program", prop_string("Program path")),
                ("remote_ip", prop_string("Remote IP/subnet")),
            ], vec!["name", "direction", "action"]) },
        ToolDefinition { name: "fw_delete_rule".into(), description: "Delete a firewall rule".into(),
            input_schema: schema_object(vec![("name", prop_string("Rule name"))], vec!["name"]) },
        ToolDefinition { name: "fw_enable".into(), description: "Enable the firewall".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "fw_disable".into(), description: "Disable the firewall".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "fw_status".into(), description: "Get firewall status".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "fw_reset".into(), description: "Reset firewall to defaults".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "fw_rule_exists".into(), description: "Check if a firewall rule exists".into(),
            input_schema: schema_object(vec![("name", prop_string("Rule name"))], vec!["name"]) },
        ToolDefinition { name: "fw_enable_rule".into(), description: "Enable a specific rule".into(),
            input_schema: schema_object(vec![("name", prop_string("Rule name"))], vec!["name"]) },
        ToolDefinition { name: "fw_disable_rule".into(), description: "Disable a specific rule".into(),
            input_schema: schema_object(vec![("name", prop_string("Rule name"))], vec!["name"]) },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "fw_list_rules" => Some(fw_list_rules(args)),
        "fw_add_rule" => Some(fw_add_rule(args)),
        "fw_delete_rule" => Some(fw_delete_rule(args)),
        "fw_enable" => Some(fw_enable(args)),
        "fw_disable" => Some(fw_disable(args)),
        "fw_status" => Some(fw_status(args)),
        "fw_reset" => Some(fw_reset(args)),
        "fw_rule_exists" => Some(fw_rule_exists(args)),
        "fw_enable_rule" => Some(fw_enable_rule(args)),
        "fw_disable_rule" => Some(fw_disable_rule(args)),
        _ => None,
    }
}

fn fw_list_rules(args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("iptables", &["-L", "-n", "--line-numbers"]) { Ok(o) => CallToolResult::text(o),
        Err(_) => match run_cmd("ufw", &["status", "numbered"]) { Ok(o) => CallToolResult::text(o),
        Err(_) => match run_cmd("nft", &["list", "ruleset"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } } } }
    #[cfg(target_os = "windows")]
    { match run_cmd("netsh", &["advfirewall", "firewall", "show", "rule", "name=all"]) { Ok(o) => {
        let filter = arg_str_opt(args, "filter");
        if let Some(f) = filter {
            let lines: Vec<&str> = o.lines().filter(|l| l.to_lowercase().contains(&f.to_lowercase())).collect();
            CallToolResult::text(lines.join("\n"))
        } else { CallToolResult::text(o) }
    } Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Firewall not supported".into()) }
}

fn fw_add_rule(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    let direction = match arg_str(args, "direction") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    let action = match arg_str(args, "action") { Ok(a) => a, Err(e) => return CallToolResult::error(e) };
    let port = arg_str_opt(args, "port");
    let protocol = arg_str_opt(args, "protocol").unwrap_or("tcp");

    #[cfg(target_os = "linux")]
    {
        if let Some(p) = port {
            let chain = if direction == "in" { "INPUT" } else { "OUTPUT" };
            let target = if action == "allow" { "ACCEPT" } else { "DROP" };
            match run_cmd("iptables", &["-A", chain, "-p", protocol, "--dport", p, "-j", target]) {
                Ok(_) => CallToolResult::text(format!("Added rule: {} {} port {} {}", direction, action, p, protocol)),
                Err(e) => CallToolResult::error(e),
            }
        } else {
            match run_cmd("ufw", &[action, direction]) {
                Ok(o) => CallToolResult::text(o),
                Err(e) => CallToolResult::error(e),
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        let dir = if direction == "in" { "in" } else { "out" };
        let act = if action == "allow" { "allow" } else { "block" };
        let mut cmd_args = vec!["advfirewall", "firewall", "add", "rule", &format!("name={}", name), &format!("dir={}", dir), &format!("action={}", act)];
        let proto_arg = format!("protocol={}", protocol);
        let port_arg;
        if protocol != "any" { cmd_args.push(&proto_arg); }
        if let Some(p) = port { port_arg = format!("localport={}", p); cmd_args.push(&port_arg); }
        match run_cmd("netsh", &cmd_args) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn fw_delete_rule(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "windows")]
    { match run_cmd("netsh", &["advfirewall", "firewall", "delete", "rule", &format!("name={}", name)]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "linux")]
    { match run_cmd("ufw", &["delete", name]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn fw_enable(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("ufw", &["--force", "enable"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("netsh", &["advfirewall", "set", "allprofiles", "state", "on"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn fw_disable(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("ufw", &["disable"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("netsh", &["advfirewall", "set", "allprofiles", "state", "off"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn fw_status(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("ufw", &["status", "verbose"]) { Ok(o) => CallToolResult::text(o),
        Err(_) => match run_cmd("iptables", &["-L", "-n"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } } }
    #[cfg(target_os = "windows")]
    { match run_cmd("netsh", &["advfirewall", "show", "allprofiles"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn fw_reset(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("ufw", &["--force", "reset"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("netsh", &["advfirewall", "reset"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn fw_rule_exists(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "windows")]
    { let exists = run_cmd("netsh", &["advfirewall", "firewall", "show", "rule", &format!("name={}", name)]).is_ok();
      CallToolResult::text(serde_json::json!({"name": name, "exists": exists}).to_string()) }
    #[cfg(not(target_os = "windows"))]
    { CallToolResult::text(serde_json::json!({"name": name, "note": "Use fw_list_rules to check"}).to_string()) }
}

fn fw_enable_rule(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "windows")]
    { match run_cmd("netsh", &["advfirewall", "firewall", "set", "rule", &format!("name={}", name), "new", "enable=yes"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    { CallToolResult::text(format!("Enable rule '{}': platform-specific", name)) }
}

fn fw_disable_rule(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "windows")]
    { match run_cmd("netsh", &["advfirewall", "firewall", "set", "rule", &format!("name={}", name), "new", "enable=no"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    { CallToolResult::text(format!("Disable rule '{}': platform-specific", name)) }
}
