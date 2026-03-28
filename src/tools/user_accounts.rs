use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64, run_cmd};
use serde_json::Value;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition { name: "user_list".into(), description: "List system users".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "user_create".into(), description: "Create a new user".into(),
            input_schema: schema_object(vec![
                ("username", prop_string("Username")), ("password", prop_string("Password")),
                ("groups", prop_array("Groups", prop_string_item())),
            ], vec!["username"]) },
        ToolDefinition { name: "user_delete".into(), description: "Delete a user".into(),
            input_schema: schema_object(vec![("username", prop_string("Username"))], vec!["username"]) },
        ToolDefinition { name: "user_info".into(), description: "Get user details".into(),
            input_schema: schema_object(vec![("username", prop_string("Username"))], vec!["username"]) },
        ToolDefinition { name: "user_enable".into(), description: "Enable a user account".into(),
            input_schema: schema_object(vec![("username", prop_string("Username"))], vec!["username"]) },
        ToolDefinition { name: "user_disable".into(), description: "Disable a user account".into(),
            input_schema: schema_object(vec![("username", prop_string("Username"))], vec!["username"]) },
        ToolDefinition { name: "user_set_password".into(), description: "Set user password".into(),
            input_schema: schema_object(vec![
                ("username", prop_string("Username")), ("password", prop_string("New password")),
            ], vec!["username", "password"]) },
        ToolDefinition { name: "user_add_to_group".into(), description: "Add user to group".into(),
            input_schema: schema_object(vec![
                ("username", prop_string("Username")), ("group", prop_string("Group name")),
            ], vec!["username", "group"]) },
        ToolDefinition { name: "user_remove_from_group".into(), description: "Remove user from group".into(),
            input_schema: schema_object(vec![
                ("username", prop_string("Username")), ("group", prop_string("Group name")),
            ], vec!["username", "group"]) },
        ToolDefinition { name: "group_list".into(), description: "List groups".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "group_create".into(), description: "Create a group".into(),
            input_schema: schema_object(vec![("name", prop_string("Group name"))], vec!["name"]) },
        ToolDefinition { name: "group_delete".into(), description: "Delete a group".into(),
            input_schema: schema_object(vec![("name", prop_string("Group name"))], vec!["name"]) },
        ToolDefinition { name: "group_members".into(), description: "List group members".into(),
            input_schema: schema_object(vec![("name", prop_string("Group name"))], vec!["name"]) },
        ToolDefinition { name: "current_user".into(), description: "Get current user info".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "user_sessions".into(), description: "List active user sessions".into(),
            input_schema: schema_object(vec![], vec![]) },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "user_list" => Some(cmd_dispatch("user_list", args)),
        "user_create" => Some(user_create(args)),
        "user_delete" => Some(user_delete(args)),
        "user_info" => Some(user_info(args)),
        "user_enable" => Some(user_enable(args)),
        "user_disable" => Some(user_disable(args)),
        "user_set_password" => Some(user_set_password(args)),
        "user_add_to_group" => Some(user_add_to_group(args)),
        "user_remove_from_group" => Some(user_remove_from_group(args)),
        "group_list" => Some(cmd_dispatch("group_list", args)),
        "group_create" => Some(group_create(args)),
        "group_delete" => Some(group_delete(args)),
        "group_members" => Some(group_members(args)),
        "current_user" => Some(current_user(args)),
        "user_sessions" => Some(user_sessions(args)),
        _ => None,
    }
}

fn cmd_dispatch(cmd: &str, _args: &Value) -> CallToolResult {
    match cmd {
        "user_list" => {
            #[cfg(target_os = "linux")]
            { match std::fs::read_to_string("/etc/passwd") {
                Ok(c) => { let users: Vec<Value> = c.lines().filter(|l| !l.starts_with('#')).map(|l| {
                    let parts: Vec<&str> = l.split(':').collect();
                    serde_json::json!({"username": parts.first(), "uid": parts.get(2), "gid": parts.get(3), "home": parts.get(5), "shell": parts.get(6)})
                }).collect(); CallToolResult::text(serde_json::to_string_pretty(&users).unwrap_or_default()) }
                Err(e) => CallToolResult::error(format!("{}", e)) } }
            #[cfg(target_os = "windows")]
            { match run_cmd("net", &["user"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
            #[cfg(not(any(target_os = "linux", target_os = "windows")))]
            { CallToolResult::error("Not supported".into()) }
        }
        "group_list" => {
            #[cfg(target_os = "linux")]
            { match std::fs::read_to_string("/etc/group") {
                Ok(c) => { let groups: Vec<&str> = c.lines().filter(|l| !l.starts_with('#')).collect(); CallToolResult::text(groups.join("\n")) }
                Err(e) => CallToolResult::error(format!("{}", e)) } }
            #[cfg(target_os = "windows")]
            { match run_cmd("net", &["localgroup"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
            #[cfg(not(any(target_os = "linux", target_os = "windows")))]
            { CallToolResult::error("Not supported".into()) }
        }
        _ => CallToolResult::error("Unknown".into()),
    }
}

fn user_create(args: &Value) -> CallToolResult {
    let username = match arg_str(args, "username") { Ok(u) => u, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("useradd", &["-m", username]) { Ok(_) => CallToolResult::text(format!("Created user {}", username)), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { let password = arg_str_opt(args, "password").unwrap_or("*");
      match run_cmd("net", &["user", username, password, "/add"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn user_delete(args: &Value) -> CallToolResult {
    let username = match arg_str(args, "username") { Ok(u) => u, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("userdel", &["-r", username]) { Ok(_) => CallToolResult::text(format!("Deleted {}", username)), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("net", &["user", username, "/delete"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn user_info(args: &Value) -> CallToolResult {
    let username = match arg_str(args, "username") { Ok(u) => u, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("id", &[username]) { Ok(o) => CallToolResult::text(o.trim().into()), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("net", &["user", username]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn user_enable(args: &Value) -> CallToolResult {
    let username = match arg_str(args, "username") { Ok(u) => u, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("usermod", &["-U", username]) { Ok(_) => CallToolResult::text(format!("Enabled {}", username)), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("net", &["user", username, "/active:yes"]) { Ok(_) => CallToolResult::text(format!("Enabled {}", username)), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn user_disable(args: &Value) -> CallToolResult {
    let username = match arg_str(args, "username") { Ok(u) => u, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("usermod", &["-L", username]) { Ok(_) => CallToolResult::text(format!("Disabled {}", username)), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("net", &["user", username, "/active:no"]) { Ok(_) => CallToolResult::text(format!("Disabled {}", username)), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn user_set_password(args: &Value) -> CallToolResult {
    let username = match arg_str(args, "username") { Ok(u) => u, Err(e) => return CallToolResult::error(e) };
    let password = match arg_str(args, "password") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { use std::io::Write;
      match std::process::Command::new("chpasswd").stdin(std::process::Stdio::piped()).spawn() {
        Ok(mut child) => { if let Some(mut stdin) = child.stdin.take() { let _ = stdin.write_all(format!("{}:{}", username, password).as_bytes()); }
            let _ = child.wait(); CallToolResult::text(format!("Password set for {}", username)) }
        Err(e) => CallToolResult::error(format!("{}", e)) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("net", &["user", username, password]) { Ok(_) => CallToolResult::text(format!("Password set for {}", username)), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn user_add_to_group(args: &Value) -> CallToolResult {
    let username = match arg_str(args, "username") { Ok(u) => u, Err(e) => return CallToolResult::error(e) };
    let group = match arg_str(args, "group") { Ok(g) => g, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("usermod", &["-aG", group, username]) { Ok(_) => CallToolResult::text(format!("Added {} to {}", username, group)), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("net", &["localgroup", group, username, "/add"]) { Ok(_) => CallToolResult::text(format!("Added {} to {}", username, group)), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn user_remove_from_group(args: &Value) -> CallToolResult {
    let username = match arg_str(args, "username") { Ok(u) => u, Err(e) => return CallToolResult::error(e) };
    let group = match arg_str(args, "group") { Ok(g) => g, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("gpasswd", &["-d", username, group]) { Ok(_) => CallToolResult::text(format!("Removed {} from {}", username, group)), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("net", &["localgroup", group, username, "/delete"]) { Ok(_) => CallToolResult::text(format!("Removed {} from {}", username, group)), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn group_create(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("groupadd", &[name]) { Ok(_) => CallToolResult::text(format!("Created group {}", name)), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("net", &["localgroup", name, "/add"]) { Ok(_) => CallToolResult::text(format!("Created group {}", name)), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn group_delete(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("groupdel", &[name]) { Ok(_) => CallToolResult::text(format!("Deleted group {}", name)), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("net", &["localgroup", name, "/delete"]) { Ok(_) => CallToolResult::text(format!("Deleted group {}", name)), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn group_members(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("getent", &["group", name]) { Ok(o) => CallToolResult::text(o.trim().into()), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("net", &["localgroup", name]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn current_user(_args: &Value) -> CallToolResult {
    let user = std::env::var("USER").or_else(|_| std::env::var("USERNAME")).unwrap_or_default();
    let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_default();
    CallToolResult::text(serde_json::json!({"username": user, "home": home}).to_string())
}

fn user_sessions(_args: &Value) -> CallToolResult {
    match run_cmd("who", &[]) {
        Ok(o) => CallToolResult::text(o),
        Err(e) => {
            #[cfg(target_os = "windows")]
            { match run_cmd("query", &["user"]) { Ok(o) => return CallToolResult::text(o), Err(_) => {} } }
            CallToolResult::error(e)
        }
    }
}
