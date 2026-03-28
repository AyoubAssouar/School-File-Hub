use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64, run_cmd};
use serde_json::Value;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition { name: "reg_read".into(), description: "Read a registry value (Windows) or config value".into(),
            input_schema: schema_object(vec![
                ("key", prop_string("Registry key path (e.g., HKLM\\SOFTWARE\\Microsoft)")),
                ("value", prop_string("Value name (empty for default)")),
            ], vec!["key"]),
        },
        ToolDefinition { name: "reg_write".into(), description: "Write a registry value".into(),
            input_schema: schema_object(vec![
                ("key", prop_string("Registry key path")),
                ("value", prop_string("Value name")),
                ("data", prop_string("Data to write")),
                ("reg_type", prop_string_enum("Registry type", &["REG_SZ", "REG_DWORD", "REG_BINARY", "REG_MULTI_SZ", "REG_EXPAND_SZ", "REG_QWORD"])),
            ], vec!["key", "value", "data"]),
        },
        ToolDefinition { name: "reg_delete".into(), description: "Delete a registry key or value".into(),
            input_schema: schema_object(vec![
                ("key", prop_string("Registry key path")),
                ("value", prop_string("Value name (omit to delete key)")),
            ], vec!["key"]),
        },
        ToolDefinition { name: "reg_create_key".into(), description: "Create a registry key".into(),
            input_schema: schema_object(vec![("key", prop_string("Registry key path"))], vec!["key"]),
        },
        ToolDefinition { name: "reg_list_keys".into(), description: "List subkeys of a registry key".into(),
            input_schema: schema_object(vec![
                ("key", prop_string("Registry key path")),
                ("recursive", prop_boolean("List recursively")),
                ("max_depth", prop_integer("Max recursion depth")),
            ], vec!["key"]),
        },
        ToolDefinition { name: "reg_list_values".into(), description: "List values in a registry key".into(),
            input_schema: schema_object(vec![("key", prop_string("Registry key path"))], vec!["key"]),
        },
        ToolDefinition { name: "reg_search".into(), description: "Search registry for a string".into(),
            input_schema: schema_object(vec![
                ("key", prop_string("Starting key path")),
                ("pattern", prop_string("Search pattern")),
                ("search_keys", prop_boolean("Search key names")),
                ("search_values", prop_boolean("Search value names")),
                ("search_data", prop_boolean("Search value data")),
                ("max_results", prop_integer("Max results")),
            ], vec!["key", "pattern"]),
        },
        ToolDefinition { name: "reg_export".into(), description: "Export registry key to .reg file".into(),
            input_schema: schema_object(vec![
                ("key", prop_string("Registry key path")),
                ("output", prop_string("Output .reg file path")),
            ], vec!["key", "output"]),
        },
        ToolDefinition { name: "reg_import".into(), description: "Import a .reg file".into(),
            input_schema: schema_object(vec![("file", prop_string(".reg file path"))], vec!["file"]),
        },
        ToolDefinition { name: "reg_backup".into(), description: "Backup a registry key to file".into(),
            input_schema: schema_object(vec![
                ("key", prop_string("Registry key path")),
                ("output", prop_string("Backup file path")),
            ], vec!["key", "output"]),
        },
        ToolDefinition { name: "reg_restore".into(), description: "Restore registry from backup".into(),
            input_schema: schema_object(vec![
                ("key", prop_string("Registry key path")),
                ("file", prop_string("Backup file path")),
            ], vec!["key", "file"]),
        },
        ToolDefinition { name: "reg_copy".into(), description: "Copy a registry key to another location".into(),
            input_schema: schema_object(vec![
                ("source", prop_string("Source key path")),
                ("destination", prop_string("Destination key path")),
            ], vec!["source", "destination"]),
        },
        ToolDefinition { name: "reg_permissions".into(), description: "Get or set registry key permissions".into(),
            input_schema: schema_object(vec![
                ("key", prop_string("Registry key path")),
                ("user", prop_string("Username")),
                ("access", prop_string_enum("Access level", &["read", "full", "deny"])),
            ], vec!["key"]),
        },
        ToolDefinition { name: "reg_key_exists".into(), description: "Check if a registry key exists".into(),
            input_schema: schema_object(vec![("key", prop_string("Registry key path"))], vec!["key"]),
        },
        ToolDefinition { name: "reg_value_exists".into(), description: "Check if a registry value exists".into(),
            input_schema: schema_object(vec![
                ("key", prop_string("Registry key path")),
                ("value", prop_string("Value name")),
            ], vec!["key", "value"]),
        },
        ToolDefinition { name: "reg_key_info".into(), description: "Get info about a registry key (subkey count, value count, last modified)".into(),
            input_schema: schema_object(vec![("key", prop_string("Registry key path"))], vec!["key"]),
        },
        ToolDefinition { name: "reg_compare".into(), description: "Compare two registry keys".into(),
            input_schema: schema_object(vec![
                ("key1", prop_string("First key path")),
                ("key2", prop_string("Second key path")),
            ], vec!["key1", "key2"]),
        },
        ToolDefinition { name: "reg_tree".into(), description: "Display registry key tree".into(),
            input_schema: schema_object(vec![
                ("key", prop_string("Registry key path")),
                ("max_depth", prop_integer("Max depth")),
            ], vec!["key"]),
        },
        ToolDefinition { name: "reg_watch".into(), description: "Watch a registry key for changes".into(),
            input_schema: schema_object(vec![("key", prop_string("Registry key path"))], vec!["key"]),
        },
        ToolDefinition { name: "reg_find_value".into(), description: "Find all keys containing a specific value name".into(),
            input_schema: schema_object(vec![
                ("key", prop_string("Starting key path")),
                ("value_name", prop_string("Value name to find")),
            ], vec!["key", "value_name"]),
        },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "reg_read" => Some(reg_read(args)),
        "reg_write" => Some(reg_write(args)),
        "reg_delete" => Some(reg_delete(args)),
        "reg_create_key" => Some(reg_create_key(args)),
        "reg_list_keys" => Some(reg_list_keys(args)),
        "reg_list_values" => Some(reg_list_values(args)),
        "reg_search" => Some(reg_search(args)),
        "reg_export" => Some(reg_export(args)),
        "reg_import" => Some(reg_import(args)),
        "reg_backup" => Some(reg_backup(args)),
        "reg_restore" => Some(reg_restore(args)),
        "reg_copy" => Some(reg_copy(args)),
        "reg_permissions" => Some(reg_permissions(args)),
        "reg_key_exists" => Some(reg_key_exists(args)),
        "reg_value_exists" => Some(reg_value_exists(args)),
        "reg_key_info" => Some(reg_key_info(args)),
        "reg_compare" => Some(reg_compare(args)),
        "reg_tree" => Some(reg_tree(args)),
        "reg_watch" => Some(reg_watch(args)),
        "reg_find_value" => Some(reg_find_value(args)),
        _ => None,
    }
}

// Registry operations use `reg` command on Windows, or simulate with config files on Linux

fn reg_cmd(args: &[&str]) -> Result<String, String> {
    #[cfg(target_os = "windows")]
    { run_cmd("reg", args) }
    #[cfg(not(target_os = "windows"))]
    { Err("Registry operations are Windows-specific. Use config file tools on Linux.".into()) }
}

fn reg_read(args: &Value) -> CallToolResult {
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    let value = arg_str_opt(args, "value");
    match value {
        Some(v) => match reg_cmd(&["query", key, "/v", v]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) },
        None => match reg_cmd(&["query", key]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) },
    }
}

fn reg_write(args: &Value) -> CallToolResult {
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    let value = match arg_str(args, "value") { Ok(v) => v, Err(e) => return CallToolResult::error(e) };
    let data = match arg_str(args, "data") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    let reg_type = arg_str_opt(args, "reg_type").unwrap_or("REG_SZ");
    match reg_cmd(&["add", key, "/v", value, "/t", reg_type, "/d", data, "/f"]) {
        Ok(o) => CallToolResult::text(format!("Set {}\\{} = {} ({}): {}", key, value, data, reg_type, o.trim())),
        Err(e) => CallToolResult::error(e),
    }
}

fn reg_delete(args: &Value) -> CallToolResult {
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    let value = arg_str_opt(args, "value");
    match value {
        Some(v) => match reg_cmd(&["delete", key, "/v", v, "/f"]) { Ok(o) => CallToolResult::text(format!("Deleted value: {}", o.trim())), Err(e) => CallToolResult::error(e) },
        None => match reg_cmd(&["delete", key, "/f"]) { Ok(o) => CallToolResult::text(format!("Deleted key: {}", o.trim())), Err(e) => CallToolResult::error(e) },
    }
}

fn reg_create_key(args: &Value) -> CallToolResult {
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    match reg_cmd(&["add", key, "/f"]) { Ok(o) => CallToolResult::text(format!("Created key: {}", o.trim())), Err(e) => CallToolResult::error(e) }
}

fn reg_list_keys(args: &Value) -> CallToolResult {
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    let recursive = arg_bool(args, "recursive", false);
    if recursive {
        match reg_cmd(&["query", key, "/s"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
    } else {
        match reg_cmd(&["query", key]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
    }
}

fn reg_list_values(args: &Value) -> CallToolResult {
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    match reg_cmd(&["query", key]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
}

fn reg_search(args: &Value) -> CallToolResult {
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    let pattern = match arg_str(args, "pattern") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    match reg_cmd(&["query", key, "/s", "/f", pattern]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
}

fn reg_export(args: &Value) -> CallToolResult {
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    let output = match arg_str(args, "output") { Ok(o) => o, Err(e) => return CallToolResult::error(e) };
    match reg_cmd(&["export", key, output, "/y"]) { Ok(o) => CallToolResult::text(format!("Exported to {}: {}", output, o.trim())), Err(e) => CallToolResult::error(e) }
}

fn reg_import(args: &Value) -> CallToolResult {
    let file = match arg_str(args, "file") { Ok(f) => f, Err(e) => return CallToolResult::error(e) };
    match reg_cmd(&["import", file]) { Ok(o) => CallToolResult::text(format!("Imported {}: {}", file, o.trim())), Err(e) => CallToolResult::error(e) }
}

fn reg_backup(args: &Value) -> CallToolResult {
    reg_export(args) // Same as export
}

fn reg_restore(args: &Value) -> CallToolResult {
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    let file = match arg_str(args, "file") { Ok(f) => f, Err(e) => return CallToolResult::error(e) };
    match reg_cmd(&["restore", key, file]) { Ok(o) => CallToolResult::text(format!("Restored: {}", o.trim())), Err(e) => CallToolResult::error(e) }
}

fn reg_copy(args: &Value) -> CallToolResult {
    let source = match arg_str(args, "source") { Ok(s) => s, Err(e) => return CallToolResult::error(e) };
    let dest = match arg_str(args, "destination") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    match reg_cmd(&["copy", source, dest, "/s", "/f"]) { Ok(o) => CallToolResult::text(format!("Copied: {}", o.trim())), Err(e) => CallToolResult::error(e) }
}

fn reg_permissions(args: &Value) -> CallToolResult {
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    CallToolResult::text(serde_json::json!({
        "key": key,
        "note": "Registry permissions require Windows Security API or regini/subinacl tools"
    }).to_string())
}

fn reg_key_exists(args: &Value) -> CallToolResult {
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    let exists = reg_cmd(&["query", key]).is_ok();
    CallToolResult::text(serde_json::json!({"key": key, "exists": exists}).to_string())
}

fn reg_value_exists(args: &Value) -> CallToolResult {
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    let value = match arg_str(args, "value") { Ok(v) => v, Err(e) => return CallToolResult::error(e) };
    let exists = reg_cmd(&["query", key, "/v", value]).is_ok();
    CallToolResult::text(serde_json::json!({"key": key, "value": value, "exists": exists}).to_string())
}

fn reg_key_info(args: &Value) -> CallToolResult {
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    match reg_cmd(&["query", key]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
}

fn reg_compare(args: &Value) -> CallToolResult {
    let key1 = match arg_str(args, "key1") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    let key2 = match arg_str(args, "key2") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    match reg_cmd(&["compare", key1, key2, "/s"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
}

fn reg_tree(args: &Value) -> CallToolResult {
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    match reg_cmd(&["query", key, "/s"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
}

fn reg_watch(args: &Value) -> CallToolResult {
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    CallToolResult::text(serde_json::json!({
        "key": key,
        "note": "Registry watching requires RegNotifyChangeKeyValue API. Use reg_read to poll."
    }).to_string())
}

fn reg_find_value(args: &Value) -> CallToolResult {
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    let value_name = match arg_str(args, "value_name") { Ok(v) => v, Err(e) => return CallToolResult::error(e) };
    match reg_cmd(&["query", key, "/s", "/v", value_name]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
}
