use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64, arg_f64, run_cmd};
use serde_json::Value;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition { name: "wait".into(), description: "Wait/sleep for a duration".into(),
            input_schema: schema_object(vec![
                ("seconds", prop_number("Seconds to wait")),
                ("milliseconds", prop_integer("Milliseconds to wait")),
            ], vec![]) },
        ToolDefinition { name: "wait_until_file".into(), description: "Wait until a file exists".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")), ("timeout_secs", prop_integer("Timeout")),
                ("poll_ms", prop_integer("Poll interval in ms")),
            ], vec!["path"]) },
        ToolDefinition { name: "wait_until_process".into(), description: "Wait until a process starts or exits".into(),
            input_schema: schema_object(vec![
                ("name", prop_string("Process name")),
                ("condition", prop_string_enum("Condition", &["exists", "exits"])),
                ("timeout_secs", prop_integer("Timeout")),
            ], vec!["name"]) },
        ToolDefinition { name: "wait_until_port".into(), description: "Wait until a port is open".into(),
            input_schema: schema_object(vec![
                ("host", prop_string("Host")), ("port", prop_integer("Port")),
                ("timeout_secs", prop_integer("Timeout")),
            ], vec!["host", "port"]) },
        ToolDefinition { name: "retry".into(), description: "Retry a command with backoff".into(),
            input_schema: schema_object(vec![
                ("command", prop_string("Command to retry")),
                ("max_attempts", prop_integer("Max attempts")),
                ("delay_secs", prop_integer("Delay between retries")),
                ("backoff", prop_string_enum("Backoff strategy", &["fixed", "exponential", "linear"])),
            ], vec!["command"]) },
        ToolDefinition { name: "batch".into(), description: "Run a sequence of commands".into(),
            input_schema: schema_object(vec![
                ("commands", prop_array("Commands to run", prop_string_item())),
                ("stop_on_error", prop_boolean("Stop on first error")),
                ("cwd", prop_string("Working directory")),
            ], vec!["commands"]) },
        ToolDefinition { name: "parallel".into(), description: "Run commands in parallel".into(),
            input_schema: schema_object(vec![
                ("commands", prop_array("Commands to run", prop_string_item())),
                ("max_concurrent", prop_integer("Max concurrent")),
            ], vec!["commands"]) },
        ToolDefinition { name: "shell_exec".into(), description: "Execute a shell command".into(),
            input_schema: schema_object(vec![
                ("command", prop_string("Shell command")),
                ("cwd", prop_string("Working directory")),
                ("env", serde_json::json!({"type": "object", "description": "Environment variables"})),
                ("timeout_secs", prop_integer("Timeout")),
                ("shell", prop_string_enum("Shell", &["bash", "sh", "cmd", "powershell"])),
            ], vec!["command"]) },
        ToolDefinition { name: "watch_directory".into(), description: "Watch directory for changes and report".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("Directory to watch")),
                ("duration_secs", prop_integer("Watch duration")),
                ("recursive", prop_boolean("Watch recursively")),
            ], vec!["path"]) },
        ToolDefinition { name: "cron_parse".into(), description: "Parse a cron expression and show next runs".into(),
            input_schema: schema_object(vec![("expression", prop_string("Cron expression"))], vec!["expression"]) },
        ToolDefinition { name: "template_render".into(), description: "Render a template with variables".into(),
            input_schema: schema_object(vec![
                ("template", prop_string("Template text with {{variable}} placeholders")),
                ("variables", serde_json::json!({"type": "object", "description": "Variable values"})),
            ], vec!["template", "variables"]) },
        ToolDefinition { name: "assert_equals".into(), description: "Assert two values are equal".into(),
            input_schema: schema_object(vec![
                ("actual", prop_string("Actual value")), ("expected", prop_string("Expected value")),
                ("message", prop_string("Error message")),
            ], vec!["actual", "expected"]) },
        ToolDefinition { name: "assert_contains".into(), description: "Assert text contains substring".into(),
            input_schema: schema_object(vec![
                ("text", prop_string("Text to search")), ("substring", prop_string("Expected substring")),
            ], vec!["text", "substring"]) },
        ToolDefinition { name: "chain".into(), description: "Chain commands, piping output of each to next".into(),
            input_schema: schema_object(vec![
                ("commands", prop_array("Commands (output of each is stdin of next)", prop_string_item())),
            ], vec!["commands"]) },
        ToolDefinition { name: "conditional".into(), description: "Execute command conditionally".into(),
            input_schema: schema_object(vec![
                ("condition", prop_string("Command to test (success = true)")),
                ("then", prop_string("Command if condition succeeds")),
                ("else_cmd", prop_string("Command if condition fails")),
            ], vec!["condition", "then"]) },
        ToolDefinition { name: "loop_cmd".into(), description: "Loop a command N times".into(),
            input_schema: schema_object(vec![
                ("command", prop_string("Command to loop")),
                ("count", prop_integer("Number of iterations")),
                ("delay_ms", prop_integer("Delay between iterations")),
            ], vec!["command", "count"]) },
        ToolDefinition { name: "env_snapshot".into(), description: "Capture current environment state".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "measure_time".into(), description: "Measure execution time of a command".into(),
            input_schema: schema_object(vec![("command", prop_string("Command to measure"))], vec!["command"]) },
        ToolDefinition { name: "debounce_file".into(), description: "Check if file was recently modified (debounce)".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")), ("threshold_secs", prop_integer("Threshold in seconds")),
            ], vec!["path"]) },
        ToolDefinition { name: "pipe".into(), description: "Pipe text through a command".into(),
            input_schema: schema_object(vec![
                ("input", prop_string("Input text")), ("command", prop_string("Command to pipe through")),
            ], vec!["input", "command"]) },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "wait" => Some(wait(args)), "wait_until_file" => Some(wait_until_file(args)),
        "wait_until_process" => Some(wait_until_process(args)), "wait_until_port" => Some(wait_until_port(args)),
        "retry" => Some(retry(args)), "batch" => Some(batch(args)), "parallel" => Some(parallel(args)),
        "shell_exec" => Some(shell_exec(args)), "watch_directory" => Some(watch_directory(args)),
        "cron_parse" => Some(cron_parse(args)), "template_render" => Some(template_render(args)),
        "assert_equals" => Some(assert_equals(args)), "assert_contains" => Some(assert_contains(args)),
        "chain" => Some(chain(args)), "conditional" => Some(conditional(args)),
        "loop_cmd" => Some(loop_cmd(args)), "env_snapshot" => Some(env_snapshot(args)),
        "measure_time" => Some(measure_time(args)), "debounce_file" => Some(debounce_file(args)),
        "pipe" => Some(pipe(args)),
        _ => None,
    }
}

fn wait(args: &Value) -> CallToolResult {
    let secs = arg_f64(args, "seconds").unwrap_or(0.0);
    let ms = arg_i64(args, "milliseconds").unwrap_or(0) as u64;
    let total_ms = (secs * 1000.0) as u64 + ms;
    std::thread::sleep(std::time::Duration::from_millis(total_ms));
    CallToolResult::text(format!("Waited {} ms", total_ms))
}

fn wait_until_file(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let timeout = arg_i64(args, "timeout_secs").unwrap_or(30) as u64;
    let poll = arg_i64(args, "poll_ms").unwrap_or(500) as u64;
    let start = std::time::Instant::now();
    loop {
        if std::path::Path::new(path).exists() {
            return CallToolResult::text(serde_json::json!({"found": true, "path": path, "waited_ms": start.elapsed().as_millis()}).to_string());
        }
        if start.elapsed().as_secs() >= timeout {
            return CallToolResult::text(serde_json::json!({"found": false, "timeout": true}).to_string());
        }
        std::thread::sleep(std::time::Duration::from_millis(poll));
    }
}

fn wait_until_process(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    let condition = arg_str_opt(args, "condition").unwrap_or("exists");
    let timeout = arg_i64(args, "timeout_secs").unwrap_or(30) as u64;
    let start = std::time::Instant::now();
    use sysinfo::{System, ProcessesToUpdate};
    loop {
        let mut sys = System::new();
        sys.refresh_processes(ProcessesToUpdate::All, true);
        let found = sys.processes().values().any(|p| p.name().to_string_lossy().to_lowercase().contains(&name.to_lowercase()));
        if condition == "exists" && found { return CallToolResult::text(format!("Process '{}' found", name)); }
        if condition == "exits" && !found { return CallToolResult::text(format!("Process '{}' exited", name)); }
        if start.elapsed().as_secs() >= timeout { return CallToolResult::text(serde_json::json!({"timeout": true}).to_string()); }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
}

fn wait_until_port(args: &Value) -> CallToolResult {
    let host = match arg_str(args, "host") { Ok(h) => h, Err(e) => return CallToolResult::error(e) };
    let port = match arg_i64(args, "port") { Some(p) => p as u16, None => return CallToolResult::error("Missing port".into()) };
    let timeout = arg_i64(args, "timeout_secs").unwrap_or(30) as u64;
    let start = std::time::Instant::now();
    let addr = format!("{}:{}", host, port);
    loop {
        if let Ok(a) = addr.parse::<std::net::SocketAddr>() {
            if std::net::TcpStream::connect_timeout(&a, std::time::Duration::from_secs(1)).is_ok() {
                return CallToolResult::text(format!("Port {}:{} is open", host, port));
            }
        }
        if start.elapsed().as_secs() >= timeout { return CallToolResult::text(serde_json::json!({"open": false, "timeout": true}).to_string()); }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
}

fn retry(args: &Value) -> CallToolResult {
    let command = match arg_str(args, "command") { Ok(c) => c, Err(e) => return CallToolResult::error(e) };
    let max = arg_i64(args, "max_attempts").unwrap_or(3) as usize;
    let delay = arg_i64(args, "delay_secs").unwrap_or(1) as u64;
    let backoff = arg_str_opt(args, "backoff").unwrap_or("fixed");
    for attempt in 0..max {
        match run_cmd("bash", &["-c", command]) {
            Ok(output) => return CallToolResult::text(serde_json::json!({"success": true, "attempt": attempt + 1, "output": output}).to_string()),
            Err(e) => {
                if attempt + 1 >= max { return CallToolResult::error(format!("Failed after {} attempts: {}", max, e)); }
                let wait = match backoff { "exponential" => delay * 2u64.pow(attempt as u32), "linear" => delay * (attempt as u64 + 1), _ => delay };
                std::thread::sleep(std::time::Duration::from_secs(wait));
            }
        }
    }
    CallToolResult::error("Retry exhausted".into())
}

fn batch(args: &Value) -> CallToolResult {
    let commands = match args.get("commands").and_then(|v| v.as_array()) { Some(c) => c, None => return CallToolResult::error("Missing commands".into()) };
    let stop_on_error = arg_bool(args, "stop_on_error", true);
    let cwd = arg_str_opt(args, "cwd");
    let mut results = Vec::new();
    for (i, cmd) in commands.iter().enumerate() {
        if let Some(c) = cmd.as_str() {
            let shell_cmd = if let Some(dir) = cwd { format!("cd {} && {}", dir, c) } else { c.to_string() };
            match run_cmd("bash", &["-c", &shell_cmd]) {
                Ok(output) => results.push(serde_json::json!({"index": i, "command": c, "success": true, "output": output.trim()})),
                Err(e) => {
                    results.push(serde_json::json!({"index": i, "command": c, "success": false, "error": e}));
                    if stop_on_error { break; }
                }
            }
        }
    }
    CallToolResult::text(serde_json::to_string_pretty(&results).unwrap_or_default())
}

fn parallel(args: &Value) -> CallToolResult {
    let commands = match args.get("commands").and_then(|v| v.as_array()) { Some(c) => c, None => return CallToolResult::error("Missing commands".into()) };
    let mut handles = Vec::new();
    for cmd in commands {
        if let Some(c) = cmd.as_str() {
            let c = c.to_string();
            handles.push(std::thread::spawn(move || {
                run_cmd("bash", &["-c", &c])
            }));
        }
    }
    let mut results = Vec::new();
    for (i, handle) in handles.into_iter().enumerate() {
        match handle.join() {
            Ok(Ok(output)) => results.push(serde_json::json!({"index": i, "success": true, "output": output.trim()})),
            Ok(Err(e)) => results.push(serde_json::json!({"index": i, "success": false, "error": e})),
            Err(_) => results.push(serde_json::json!({"index": i, "success": false, "error": "Thread panicked"})),
        }
    }
    CallToolResult::text(serde_json::to_string_pretty(&results).unwrap_or_default())
}

fn shell_exec(args: &Value) -> CallToolResult {
    let command = match arg_str(args, "command") { Ok(c) => c, Err(e) => return CallToolResult::error(e) };
    let cwd = arg_str_opt(args, "cwd");
    let shell = arg_str_opt(args, "shell").unwrap_or(if cfg!(windows) { "cmd" } else { "bash" });
    let (prog, flag) = match shell { "powershell" => ("powershell", "-Command"), "cmd" => ("cmd", "/C"), "sh" => ("sh", "-c"), _ => ("bash", "-c") };
    let mut cmd = std::process::Command::new(prog);
    cmd.arg(flag).arg(command);
    if let Some(dir) = cwd { cmd.current_dir(dir); }
    if let Some(env_obj) = args.get("env").and_then(|v| v.as_object()) {
        for (k, v) in env_obj { if let Some(val) = v.as_str() { cmd.env(k, val); } }
    }
    match cmd.output() {
        Ok(output) => CallToolResult::text(serde_json::json!({
            "exit_code": output.status.code(), "success": output.status.success(),
            "stdout": String::from_utf8_lossy(&output.stdout).to_string(),
            "stderr": String::from_utf8_lossy(&output.stderr).to_string(),
        }).to_string()),
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn watch_directory(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let duration = arg_i64(args, "duration_secs").unwrap_or(5) as u64;
    // Quick snapshot approach
    let before: Vec<_> = walkdir::WalkDir::new(path).max_depth(2).into_iter().filter_map(|e| e.ok())
        .map(|e| (e.path().display().to_string(), e.metadata().ok().and_then(|m| m.modified().ok()))).collect();
    std::thread::sleep(std::time::Duration::from_secs(duration));
    let after: Vec<_> = walkdir::WalkDir::new(path).max_depth(2).into_iter().filter_map(|e| e.ok())
        .map(|e| (e.path().display().to_string(), e.metadata().ok().and_then(|m| m.modified().ok()))).collect();
    let before_set: std::collections::HashSet<_> = before.iter().map(|(p, _)| p.clone()).collect();
    let after_set: std::collections::HashSet<_> = after.iter().map(|(p, _)| p.clone()).collect();
    let created: Vec<_> = after_set.difference(&before_set).collect();
    let deleted: Vec<_> = before_set.difference(&after_set).collect();
    CallToolResult::text(serde_json::json!({"created": created, "deleted": deleted, "watched_secs": duration}).to_string())
}

fn cron_parse(args: &Value) -> CallToolResult {
    let expr = match arg_str(args, "expression") { Ok(e) => e, Err(e) => return CallToolResult::error(e) };
    CallToolResult::text(serde_json::json!({"expression": expr, "note": "Cron: min hour day month weekday", "fields": expr.split_whitespace().collect::<Vec<_>>()}).to_string())
}

fn template_render(args: &Value) -> CallToolResult {
    let template = match arg_str(args, "template") { Ok(t) => t.to_string(), Err(e) => return CallToolResult::error(e) };
    let vars = match args.get("variables").and_then(|v| v.as_object()) { Some(v) => v, None => return CallToolResult::error("Missing variables".into()) };
    let mut result = template;
    for (k, v) in vars {
        let val = v.as_str().unwrap_or(&v.to_string());
        result = result.replace(&format!("{{{{{}}}}}", k), val);
    }
    CallToolResult::text(result)
}

fn assert_equals(args: &Value) -> CallToolResult {
    let actual = match arg_str(args, "actual") { Ok(a) => a, Err(e) => return CallToolResult::error(e) };
    let expected = match arg_str(args, "expected") { Ok(e) => e, Err(e) => return CallToolResult::error(e) };
    if actual == expected { CallToolResult::text(serde_json::json!({"passed": true}).to_string()) }
    else { CallToolResult::error(format!("Assertion failed: '{}' != '{}'", actual, expected)) }
}

fn assert_contains(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let substr = match arg_str(args, "substring") { Ok(s) => s, Err(e) => return CallToolResult::error(e) };
    if text.contains(substr) { CallToolResult::text(serde_json::json!({"passed": true}).to_string()) }
    else { CallToolResult::error(format!("'{}' not found in text", substr)) }
}

fn chain(args: &Value) -> CallToolResult {
    let commands = match args.get("commands").and_then(|v| v.as_array()) { Some(c) => c, None => return CallToolResult::error("Missing commands".into()) };
    let pipe_cmd = commands.iter().filter_map(|c| c.as_str()).collect::<Vec<_>>().join(" | ");
    match run_cmd("bash", &["-c", &pipe_cmd]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
}

fn conditional(args: &Value) -> CallToolResult {
    let condition = match arg_str(args, "condition") { Ok(c) => c, Err(e) => return CallToolResult::error(e) };
    let then = match arg_str(args, "then") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let else_cmd = arg_str_opt(args, "else_cmd");
    if run_cmd("bash", &["-c", condition]).is_ok() {
        match run_cmd("bash", &["-c", then]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
    } else if let Some(el) = else_cmd {
        match run_cmd("bash", &["-c", el]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
    } else { CallToolResult::text("Condition false, no else command".into()) }
}

fn loop_cmd(args: &Value) -> CallToolResult {
    let command = match arg_str(args, "command") { Ok(c) => c, Err(e) => return CallToolResult::error(e) };
    let count = arg_i64(args, "count").unwrap_or(1) as usize;
    let delay = arg_i64(args, "delay_ms").unwrap_or(0) as u64;
    let mut results = Vec::new();
    for i in 0..count {
        match run_cmd("bash", &["-c", command]) {
            Ok(o) => results.push(serde_json::json!({"iteration": i, "output": o.trim()})),
            Err(e) => results.push(serde_json::json!({"iteration": i, "error": e})),
        }
        if delay > 0 && i + 1 < count { std::thread::sleep(std::time::Duration::from_millis(delay)); }
    }
    CallToolResult::text(serde_json::to_string_pretty(&results).unwrap_or_default())
}

fn env_snapshot(_args: &Value) -> CallToolResult {
    let vars: Vec<(String, String)> = std::env::vars().collect();
    let cwd = std::env::current_dir().map(|p| p.display().to_string()).unwrap_or_default();
    CallToolResult::text(serde_json::json!({"cwd": cwd, "env_count": vars.len(), "PATH": std::env::var("PATH").unwrap_or_default()}).to_string())
}

fn measure_time(args: &Value) -> CallToolResult {
    let command = match arg_str(args, "command") { Ok(c) => c, Err(e) => return CallToolResult::error(e) };
    let start = std::time::Instant::now();
    let result = run_cmd("bash", &["-c", command]);
    let elapsed = start.elapsed();
    CallToolResult::text(serde_json::json!({
        "duration_ms": elapsed.as_millis(), "duration_secs": elapsed.as_secs_f64(),
        "success": result.is_ok(), "output": result.unwrap_or_else(|e| e),
    }).to_string())
}

fn debounce_file(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let threshold = arg_i64(args, "threshold_secs").unwrap_or(5) as u64;
    match std::fs::metadata(path) {
        Ok(meta) => match meta.modified() {
            Ok(modified) => {
                let age = modified.elapsed().unwrap_or_default().as_secs();
                CallToolResult::text(serde_json::json!({"path": path, "age_secs": age, "recently_modified": age < threshold}).to_string())
            }
            Err(e) => CallToolResult::error(format!("{}", e)),
        },
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn pipe(args: &Value) -> CallToolResult {
    let input = match arg_str(args, "input") { Ok(i) => i, Err(e) => return CallToolResult::error(e) };
    let command = match arg_str(args, "command") { Ok(c) => c, Err(e) => return CallToolResult::error(e) };
    use std::io::Write;
    match std::process::Command::new("bash").arg("-c").arg(command)
        .stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn() {
        Ok(mut child) => {
            if let Some(mut stdin) = child.stdin.take() { let _ = stdin.write_all(input.as_bytes()); }
            match child.wait_with_output() {
                Ok(output) => CallToolResult::text(String::from_utf8_lossy(&output.stdout).to_string()),
                Err(e) => CallToolResult::error(format!("{}", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}
