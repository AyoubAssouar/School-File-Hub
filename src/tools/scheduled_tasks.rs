use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64, run_cmd};
use serde_json::Value;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition { name: "task_list".into(), description: "List scheduled tasks".into(),
            input_schema: schema_object(vec![("filter", prop_string("Filter by name"))], vec![]) },
        ToolDefinition { name: "task_create".into(), description: "Create a scheduled task".into(),
            input_schema: schema_object(vec![
                ("name", prop_string("Task name")), ("command", prop_string("Command to run")),
                ("schedule", prop_string_enum("Schedule type", &["once", "daily", "weekly", "monthly", "hourly", "minute"])),
                ("time", prop_string("Time (HH:MM for daily/weekly, or datetime for once)")),
                ("day", prop_string("Day of week (for weekly) or day of month")),
                ("interval", prop_integer("Interval (for minute/hourly)")),
            ], vec!["name", "command", "schedule"]) },
        ToolDefinition { name: "task_delete".into(), description: "Delete a scheduled task".into(),
            input_schema: schema_object(vec![("name", prop_string("Task name"))], vec!["name"]) },
        ToolDefinition { name: "task_run".into(), description: "Run a task immediately".into(),
            input_schema: schema_object(vec![("name", prop_string("Task name"))], vec!["name"]) },
        ToolDefinition { name: "task_stop".into(), description: "Stop a running task".into(),
            input_schema: schema_object(vec![("name", prop_string("Task name"))], vec!["name"]) },
        ToolDefinition { name: "task_enable".into(), description: "Enable a task".into(),
            input_schema: schema_object(vec![("name", prop_string("Task name"))], vec!["name"]) },
        ToolDefinition { name: "task_disable".into(), description: "Disable a task".into(),
            input_schema: schema_object(vec![("name", prop_string("Task name"))], vec!["name"]) },
        ToolDefinition { name: "task_info".into(), description: "Get task details".into(),
            input_schema: schema_object(vec![("name", prop_string("Task name"))], vec!["name"]) },
        ToolDefinition { name: "task_export".into(), description: "Export task to XML".into(),
            input_schema: schema_object(vec![
                ("name", prop_string("Task name")), ("output", prop_string("Output file")),
            ], vec!["name", "output"]) },
        ToolDefinition { name: "task_import".into(), description: "Import task from XML".into(),
            input_schema: schema_object(vec![("file", prop_string("XML file path"))], vec!["file"]) },
        ToolDefinition { name: "cron_list".into(), description: "List crontab entries (Linux)".into(),
            input_schema: schema_object(vec![("user", prop_string("Username (optional)"))], vec![]) },
        ToolDefinition { name: "cron_add".into(), description: "Add a crontab entry (Linux)".into(),
            input_schema: schema_object(vec![
                ("schedule", prop_string("Cron expression (e.g., '0 * * * *')")),
                ("command", prop_string("Command to run")),
            ], vec!["schedule", "command"]) },
        ToolDefinition { name: "cron_remove".into(), description: "Remove a crontab entry containing a pattern".into(),
            input_schema: schema_object(vec![("pattern", prop_string("Pattern to match"))], vec!["pattern"]) },
        ToolDefinition { name: "at_schedule".into(), description: "Schedule a one-time task with 'at'".into(),
            input_schema: schema_object(vec![
                ("time", prop_string("Time (e.g., 'now + 5 minutes', '2pm tomorrow')")),
                ("command", prop_string("Command to run")),
            ], vec!["time", "command"]) },
        ToolDefinition { name: "task_running".into(), description: "List currently running scheduled tasks".into(),
            input_schema: schema_object(vec![], vec![]) },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "task_list" => Some(task_list(args)), "task_create" => Some(task_create(args)),
        "task_delete" => Some(task_delete(args)), "task_run" => Some(task_run(args)),
        "task_stop" => Some(task_stop(args)), "task_enable" => Some(task_enable(args)),
        "task_disable" => Some(task_disable(args)), "task_info" => Some(task_info(args)),
        "task_export" => Some(task_export(args)), "task_import" => Some(task_import(args)),
        "cron_list" => Some(cron_list(args)), "cron_add" => Some(cron_add(args)),
        "cron_remove" => Some(cron_remove(args)), "at_schedule" => Some(at_schedule(args)),
        "task_running" => Some(task_running(args)),
        _ => None,
    }
}

fn task_list(args: &Value) -> CallToolResult {
    #[cfg(target_os = "windows")]
    { match run_cmd("schtasks", &["/Query", "/FO", "LIST"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "linux")]
    { cron_list(args) }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    { CallToolResult::error("Not supported".into()) }
}

fn task_create(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    let command = match arg_str(args, "command") { Ok(c) => c, Err(e) => return CallToolResult::error(e) };
    let schedule = match arg_str(args, "schedule") { Ok(s) => s, Err(e) => return CallToolResult::error(e) };
    let time = arg_str_opt(args, "time").unwrap_or("00:00");
    #[cfg(target_os = "windows")]
    {
        let sc = match schedule { "once" => "ONCE", "daily" => "DAILY", "weekly" => "WEEKLY", "monthly" => "MONTHLY", "hourly" => "HOURLY", "minute" => "MINUTE", _ => "DAILY" };
        match run_cmd("schtasks", &["/Create", "/SC", sc, "/TN", name, "/TR", command, "/ST", time, "/F"]) {
            Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
    }
    #[cfg(not(target_os = "windows"))]
    { CallToolResult::text(format!("On Linux, use cron_add. Task: {} = {} at {}", name, command, schedule)) }
}

fn task_delete(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "windows")]
    { match run_cmd("schtasks", &["/Delete", "/TN", name, "/F"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    { CallToolResult::text(format!("On Linux, use cron_remove to delete task: {}", name)) }
}

fn task_run(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "windows")]
    { match run_cmd("schtasks", &["/Run", "/TN", name]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    { CallToolResult::text(format!("Manual run: use proc_start to execute the task command")) }
}

fn task_stop(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "windows")]
    { match run_cmd("schtasks", &["/End", "/TN", name]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    { CallToolResult::text("Use proc_kill to stop the task process".into()) }
}

fn task_enable(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "windows")]
    { match run_cmd("schtasks", &["/Change", "/TN", name, "/ENABLE"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    { CallToolResult::text("Uncomment the cron entry to enable".into()) }
}

fn task_disable(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "windows")]
    { match run_cmd("schtasks", &["/Change", "/TN", name, "/DISABLE"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    { CallToolResult::text("Comment out the cron entry to disable".into()) }
}

fn task_info(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "windows")]
    { match run_cmd("schtasks", &["/Query", "/TN", name, "/V", "/FO", "LIST"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    { CallToolResult::text(format!("Task info: use cron_list and grep for {}", name)) }
}

fn task_export(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    let output = match arg_str(args, "output") { Ok(o) => o, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "windows")]
    { match run_cmd("schtasks", &["/Query", "/TN", name, "/XML"]) {
        Ok(xml) => match std::fs::write(output, &xml) { Ok(_) => CallToolResult::text(format!("Exported to {}", output)), Err(e) => CallToolResult::error(format!("{}", e)) },
        Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    { CallToolResult::text("Task export is Windows-specific. Use cron_list on Linux.".into()) }
}

fn task_import(args: &Value) -> CallToolResult {
    let file = match arg_str(args, "file") { Ok(f) => f, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "windows")]
    { match run_cmd("schtasks", &["/Create", "/XML", file, "/TN", "imported_task"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    { CallToolResult::text("Task import is Windows-specific".into()) }
}

fn cron_list(args: &Value) -> CallToolResult {
    let user = arg_str_opt(args, "user");
    let cmd_args: Vec<&str> = match user { Some(u) => vec!["-l", "-u", u], None => vec!["-l"] };
    match run_cmd("crontab", &cmd_args) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
}

fn cron_add(args: &Value) -> CallToolResult {
    let schedule = match arg_str(args, "schedule") { Ok(s) => s, Err(e) => return CallToolResult::error(e) };
    let command = match arg_str(args, "command") { Ok(c) => c, Err(e) => return CallToolResult::error(e) };
    let entry = format!("{} {}", schedule, command);
    match run_cmd("bash", &["-c", &format!("(crontab -l 2>/dev/null; echo '{}') | crontab -", entry)]) {
        Ok(_) => CallToolResult::text(format!("Added cron entry: {}", entry)),
        Err(e) => CallToolResult::error(e),
    }
}

fn cron_remove(args: &Value) -> CallToolResult {
    let pattern = match arg_str(args, "pattern") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    match run_cmd("bash", &["-c", &format!("crontab -l 2>/dev/null | grep -v '{}' | crontab -", pattern)]) {
        Ok(_) => CallToolResult::text(format!("Removed cron entries matching: {}", pattern)),
        Err(e) => CallToolResult::error(e),
    }
}

fn at_schedule(args: &Value) -> CallToolResult {
    let time = match arg_str(args, "time") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let command = match arg_str(args, "command") { Ok(c) => c, Err(e) => return CallToolResult::error(e) };
    match run_cmd("bash", &["-c", &format!("echo '{}' | at {}", command, time)]) {
        Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
}

fn task_running(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "windows")]
    { match run_cmd("schtasks", &["/Query", "/FO", "LIST", "/V"]) {
        Ok(o) => { let running: Vec<&str> = o.lines().filter(|l| l.contains("Running")).collect(); CallToolResult::text(running.join("\n")) }
        Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    { match run_cmd("atq", &[]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
}
