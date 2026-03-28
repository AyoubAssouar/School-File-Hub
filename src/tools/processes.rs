use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64, arg_u64, run_cmd};
use serde_json::Value;
use sysinfo::{System, Pid, ProcessesToUpdate, ProcessRefreshKind};

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition {
            name: "proc_list".into(),
            description: "List running processes with details".into(),
            input_schema: schema_object(vec![
                ("filter", prop_string("Filter by process name (substring match)")),
                ("sort_by", prop_string_enum("Sort by", &["name", "pid", "cpu", "memory"])),
                ("limit", prop_integer("Max results (default 50)")),
            ], vec![]),
        },
        ToolDefinition {
            name: "proc_info".into(),
            description: "Get detailed info about a process by PID".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
            ], vec!["pid"]),
        },
        ToolDefinition {
            name: "proc_kill".into(),
            description: "Kill a process by PID or name".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
                ("name", prop_string("Process name (kills all matching)")),
                ("force", prop_boolean("Force kill (SIGKILL)")),
            ], vec![]),
        },
        ToolDefinition {
            name: "proc_start".into(),
            description: "Start a new process".into(),
            input_schema: schema_object(vec![
                ("command", prop_string("Command or executable path")),
                ("args", prop_array("Arguments", prop_string_item())),
                ("cwd", prop_string("Working directory")),
                ("env", serde_json::json!({"type": "object", "description": "Environment variables"})),
                ("hidden", prop_boolean("Start hidden (Windows)")),
                ("wait", prop_boolean("Wait for process to finish")),
                ("timeout_secs", prop_integer("Timeout in seconds (if wait=true)")),
                ("capture_output", prop_boolean("Capture stdout/stderr")),
            ], vec!["command"]),
        },
        ToolDefinition {
            name: "proc_exists".into(),
            description: "Check if a process exists by PID or name".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
                ("name", prop_string("Process name")),
            ], vec![]),
        },
        ToolDefinition {
            name: "proc_memory".into(),
            description: "Get memory usage of a process".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
            ], vec!["pid"]),
        },
        ToolDefinition {
            name: "proc_cpu".into(),
            description: "Get CPU usage of a process".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
            ], vec!["pid"]),
        },
        ToolDefinition {
            name: "proc_cmdline".into(),
            description: "Get the full command line of a process".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
            ], vec!["pid"]),
        },
        ToolDefinition {
            name: "proc_children".into(),
            description: "List child processes of a given PID".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Parent process ID")),
            ], vec!["pid"]),
        },
        ToolDefinition {
            name: "proc_parent".into(),
            description: "Get the parent process of a given PID".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
            ], vec!["pid"]),
        },
        ToolDefinition {
            name: "proc_wait".into(),
            description: "Wait for a process to exit".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID to wait for")),
                ("timeout_secs", prop_integer("Timeout in seconds")),
            ], vec!["pid"]),
        },
        ToolDefinition {
            name: "proc_priority_get".into(),
            description: "Get process priority/nice value".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
            ], vec!["pid"]),
        },
        ToolDefinition {
            name: "proc_priority_set".into(),
            description: "Set process priority".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
                ("priority", prop_string_enum("Priority level", &["idle", "below_normal", "normal", "above_normal", "high", "realtime"])),
            ], vec!["pid", "priority"]),
        },
        ToolDefinition {
            name: "proc_threads".into(),
            description: "List threads of a process".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
            ], vec!["pid"]),
        },
        ToolDefinition {
            name: "proc_elevated".into(),
            description: "Check if a process is running elevated/as admin".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID (0 = self)")),
            ], vec![]),
        },
        ToolDefinition {
            name: "proc_env".into(),
            description: "Get environment variables of a process".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
            ], vec!["pid"]),
        },
        ToolDefinition {
            name: "proc_modules".into(),
            description: "List loaded modules/DLLs of a process".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
            ], vec!["pid"]),
        },
        ToolDefinition {
            name: "proc_tree".into(),
            description: "Display process tree from a given PID".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Root process ID (0 = all)")),
            ], vec![]),
        },
        ToolDefinition {
            name: "proc_count".into(),
            description: "Count running processes, optionally filtered by name".into(),
            input_schema: schema_object(vec![
                ("name", prop_string("Filter by process name")),
            ], vec![]),
        },
        ToolDefinition {
            name: "proc_top".into(),
            description: "Get top processes by CPU or memory usage".into(),
            input_schema: schema_object(vec![
                ("sort_by", prop_string_enum("Sort by", &["cpu", "memory"])),
                ("limit", prop_integer("Number of processes (default 10)")),
            ], vec![]),
        },
        ToolDefinition {
            name: "proc_find".into(),
            description: "Find processes by name, executable path, or command line".into(),
            input_schema: schema_object(vec![
                ("query", prop_string("Search query")),
                ("search_in", prop_string_enum("Search in", &["name", "path", "cmdline"])),
            ], vec!["query"]),
        },
        ToolDefinition {
            name: "proc_suspend".into(),
            description: "Suspend (pause) a process".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
            ], vec!["pid"]),
        },
        ToolDefinition {
            name: "proc_resume".into(),
            description: "Resume a suspended process".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
            ], vec!["pid"]),
        },
        ToolDefinition {
            name: "proc_affinity_get".into(),
            description: "Get CPU affinity mask of a process".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
            ], vec!["pid"]),
        },
        ToolDefinition {
            name: "proc_affinity_set".into(),
            description: "Set CPU affinity mask of a process".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
                ("cores", prop_array("CPU core indices to bind to", serde_json::json!({"type": "integer"}))),
            ], vec!["pid", "cores"]),
        },
        ToolDefinition {
            name: "proc_handle_count".into(),
            description: "Get the number of handles/file descriptors for a process".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
            ], vec!["pid"]),
        },
        ToolDefinition {
            name: "proc_uptime".into(),
            description: "Get how long a process has been running".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
            ], vec!["pid"]),
        },
        ToolDefinition {
            name: "proc_signal".into(),
            description: "Send a signal to a process (Unix) or terminate (Windows)".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
                ("signal", prop_string_enum("Signal", &["SIGTERM", "SIGKILL", "SIGSTOP", "SIGCONT", "SIGHUP", "SIGUSR1", "SIGUSR2"])),
            ], vec!["pid"]),
        },
        ToolDefinition {
            name: "proc_nice".into(),
            description: "Get or set process nice value (Unix)".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
                ("value", prop_integer("Nice value (-20 to 19)")),
            ], vec!["pid"]),
        },
        ToolDefinition {
            name: "proc_resource_limits".into(),
            description: "Get resource usage summary for a process".into(),
            input_schema: schema_object(vec![
                ("pid", prop_integer("Process ID")),
            ], vec!["pid"]),
        },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "proc_list" => Some(proc_list(args)),
        "proc_info" => Some(proc_info(args)),
        "proc_kill" => Some(proc_kill(args)),
        "proc_start" => Some(proc_start(args)),
        "proc_exists" => Some(proc_exists(args)),
        "proc_memory" => Some(proc_memory(args)),
        "proc_cpu" => Some(proc_cpu(args)),
        "proc_cmdline" => Some(proc_cmdline(args)),
        "proc_children" => Some(proc_children(args)),
        "proc_parent" => Some(proc_parent(args)),
        "proc_wait" => Some(proc_wait(args)),
        "proc_priority_get" => Some(proc_priority_get(args)),
        "proc_priority_set" => Some(proc_priority_set(args)),
        "proc_threads" => Some(proc_threads(args)),
        "proc_elevated" => Some(proc_elevated(args)),
        "proc_env" => Some(proc_env(args)),
        "proc_modules" => Some(proc_modules(args)),
        "proc_tree" => Some(proc_tree(args)),
        "proc_count" => Some(proc_count(args)),
        "proc_top" => Some(proc_top(args)),
        "proc_find" => Some(proc_find(args)),
        "proc_suspend" => Some(proc_suspend(args)),
        "proc_resume" => Some(proc_resume(args)),
        "proc_affinity_get" => Some(proc_affinity_get(args)),
        "proc_affinity_set" => Some(proc_affinity_set(args)),
        "proc_handle_count" => Some(proc_handle_count(args)),
        "proc_uptime" => Some(proc_uptime(args)),
        "proc_signal" => Some(proc_signal(args)),
        "proc_nice" => Some(proc_nice(args)),
        "proc_resource_limits" => Some(proc_resource_limits(args)),
        _ => None,
    }
}

fn get_system() -> System {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    sys
}

fn proc_list(args: &Value) -> CallToolResult {
    let filter = arg_str_opt(args, "filter");
    let sort_by = arg_str_opt(args, "sort_by").unwrap_or("pid");
    let limit = arg_i64(args, "limit").unwrap_or(50) as usize;

    let sys = get_system();
    let mut procs: Vec<Value> = sys.processes().iter().filter_map(|(pid, proc_)| {
        let name = proc_.name().to_string_lossy().to_string();
        if let Some(f) = filter {
            if !name.to_lowercase().contains(&f.to_lowercase()) {
                return None;
            }
        }
        Some(serde_json::json!({
            "pid": pid.as_u32(),
            "name": name,
            "cpu": proc_.cpu_usage(),
            "memory": proc_.memory(),
            "memory_human": format_bytes(proc_.memory()),
            "status": format!("{:?}", proc_.status()),
        }))
    }).collect();

    procs.sort_by(|a, b| {
        match sort_by {
            "name" => a["name"].as_str().cmp(&b["name"].as_str()),
            "cpu" => b["cpu"].as_f64().partial_cmp(&a["cpu"].as_f64()).unwrap_or(std::cmp::Ordering::Equal),
            "memory" => b["memory"].as_u64().cmp(&a["memory"].as_u64()),
            _ => a["pid"].as_u64().cmp(&b["pid"].as_u64()),
        }
    });
    procs.truncate(limit);

    CallToolResult::text(serde_json::json!({
        "count": procs.len(),
        "processes": procs,
    }).to_string())
}

fn proc_info(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p as u32,
        None => return CallToolResult::error("Missing pid".into()),
    };
    let sys = get_system();
    match sys.process(Pid::from_u32(pid)) {
        Some(proc_) => {
            let info = serde_json::json!({
                "pid": pid,
                "name": proc_.name().to_string_lossy(),
                "exe": proc_.exe().map(|p| p.display().to_string()),
                "cmd": proc_.cmd().iter().map(|s| s.to_string_lossy().to_string()).collect::<Vec<_>>(),
                "cwd": proc_.cwd().map(|p| p.display().to_string()),
                "status": format!("{:?}", proc_.status()),
                "cpu_usage": proc_.cpu_usage(),
                "memory": proc_.memory(),
                "memory_human": format_bytes(proc_.memory()),
                "virtual_memory": proc_.virtual_memory(),
                "parent_pid": proc_.parent().map(|p| p.as_u32()),
                "start_time": proc_.start_time(),
                "run_time": proc_.run_time(),
                "user_id": proc_.user_id().map(|u| format!("{:?}", u)),
                "group_id": proc_.group_id().map(|g| format!("{:?}", g)),
            });
            CallToolResult::text(serde_json::to_string_pretty(&info).unwrap())
        }
        None => CallToolResult::error(format!("Process {} not found", pid)),
    }
}

fn proc_kill(args: &Value) -> CallToolResult {
    let pid = arg_i64(args, "pid");
    let name = arg_str_opt(args, "name");
    let force = arg_bool(args, "force", false);

    let sys = get_system();
    let mut killed = Vec::new();

    if let Some(pid_val) = pid {
        if let Some(proc_) = sys.process(Pid::from_u32(pid_val as u32)) {
            let signal = if force {
                sysinfo::Signal::Kill
            } else {
                sysinfo::Signal::Term
            };
            proc_.kill_with(signal);
            killed.push(pid_val as u32);
        } else {
            return CallToolResult::error(format!("Process {} not found", pid_val));
        }
    } else if let Some(proc_name) = name {
        for (pid, proc_) in sys.processes() {
            if proc_.name().to_string_lossy().to_lowercase() == proc_name.to_lowercase() {
                let signal = if force {
                    sysinfo::Signal::Kill
                } else {
                    sysinfo::Signal::Term
                };
                proc_.kill_with(signal);
                killed.push(pid.as_u32());
            }
        }
    } else {
        return CallToolResult::error("Must provide pid or name".into());
    }

    CallToolResult::text(serde_json::json!({
        "killed": killed,
        "count": killed.len(),
    }).to_string())
}

fn proc_start(args: &Value) -> CallToolResult {
    let command = match arg_str(args, "command") {
        Ok(c) => c,
        Err(e) => return CallToolResult::error(e),
    };
    let cmd_args: Vec<String> = args.get("args")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default();
    let cwd = arg_str_opt(args, "cwd");
    let wait = arg_bool(args, "wait", false);
    let capture = arg_bool(args, "capture_output", true);

    let mut cmd = std::process::Command::new(command);
    cmd.args(&cmd_args);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    if let Some(env_obj) = args.get("env").and_then(|v| v.as_object()) {
        for (k, v) in env_obj {
            if let Some(val) = v.as_str() {
                cmd.env(k, val);
            }
        }
    }

    if wait {
        if capture {
            cmd.stdout(std::process::Stdio::piped());
            cmd.stderr(std::process::Stdio::piped());
        }
        match cmd.output() {
            Ok(output) => {
                CallToolResult::text(serde_json::json!({
                    "exit_code": output.status.code(),
                    "stdout": String::from_utf8_lossy(&output.stdout).to_string(),
                    "stderr": String::from_utf8_lossy(&output.stderr).to_string(),
                    "success": output.status.success(),
                }).to_string())
            }
            Err(e) => CallToolResult::error(format!("Failed to start: {}", e)),
        }
    } else {
        match cmd.spawn() {
            Ok(child) => {
                CallToolResult::text(serde_json::json!({
                    "pid": child.id(),
                    "status": "started",
                }).to_string())
            }
            Err(e) => CallToolResult::error(format!("Failed to start: {}", e)),
        }
    }
}

fn proc_exists(args: &Value) -> CallToolResult {
    let sys = get_system();
    if let Some(pid) = arg_i64(args, "pid") {
        let exists = sys.process(Pid::from_u32(pid as u32)).is_some();
        CallToolResult::text(serde_json::json!({"pid": pid, "exists": exists}).to_string())
    } else if let Some(name) = arg_str_opt(args, "name") {
        let count = sys.processes().values()
            .filter(|p| p.name().to_string_lossy().to_lowercase() == name.to_lowercase())
            .count();
        CallToolResult::text(serde_json::json!({"name": name, "exists": count > 0, "count": count}).to_string())
    } else {
        CallToolResult::error("Must provide pid or name".into())
    }
}

fn proc_memory(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p as u32,
        None => return CallToolResult::error("Missing pid".into()),
    };
    let sys = get_system();
    match sys.process(Pid::from_u32(pid)) {
        Some(proc_) => {
            CallToolResult::text(serde_json::json!({
                "pid": pid,
                "memory": proc_.memory(),
                "memory_human": format_bytes(proc_.memory()),
                "virtual_memory": proc_.virtual_memory(),
                "virtual_memory_human": format_bytes(proc_.virtual_memory()),
            }).to_string())
        }
        None => CallToolResult::error(format!("Process {} not found", pid)),
    }
}

fn proc_cpu(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p as u32,
        None => return CallToolResult::error("Missing pid".into()),
    };
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    std::thread::sleep(std::time::Duration::from_millis(200));
    sys.refresh_processes(ProcessesToUpdate::All, true);
    match sys.process(Pid::from_u32(pid)) {
        Some(proc_) => {
            CallToolResult::text(serde_json::json!({
                "pid": pid,
                "cpu_usage": proc_.cpu_usage(),
            }).to_string())
        }
        None => CallToolResult::error(format!("Process {} not found", pid)),
    }
}

fn proc_cmdline(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p as u32,
        None => return CallToolResult::error("Missing pid".into()),
    };
    let sys = get_system();
    match sys.process(Pid::from_u32(pid)) {
        Some(proc_) => {
            let cmd: Vec<String> = proc_.cmd().iter().map(|s| s.to_string_lossy().to_string()).collect();
            CallToolResult::text(serde_json::json!({
                "pid": pid,
                "cmdline": cmd.join(" "),
                "args": cmd,
            }).to_string())
        }
        None => CallToolResult::error(format!("Process {} not found", pid)),
    }
}

fn proc_children(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p as u32,
        None => return CallToolResult::error("Missing pid".into()),
    };
    let sys = get_system();
    let children: Vec<Value> = sys.processes().iter()
        .filter(|(_, proc_)| proc_.parent().map(|p| p.as_u32()) == Some(pid))
        .map(|(child_pid, proc_)| serde_json::json!({
            "pid": child_pid.as_u32(),
            "name": proc_.name().to_string_lossy(),
        }))
        .collect();
    CallToolResult::text(serde_json::json!({"parent_pid": pid, "children": children, "count": children.len()}).to_string())
}

fn proc_parent(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p as u32,
        None => return CallToolResult::error("Missing pid".into()),
    };
    let sys = get_system();
    match sys.process(Pid::from_u32(pid)) {
        Some(proc_) => {
            let parent = proc_.parent().map(|p| {
                let parent_info = sys.process(p).map(|pp| pp.name().to_string_lossy().to_string());
                serde_json::json!({"pid": p.as_u32(), "name": parent_info})
            });
            CallToolResult::text(serde_json::json!({"pid": pid, "parent": parent}).to_string())
        }
        None => CallToolResult::error(format!("Process {} not found", pid)),
    }
}

fn proc_wait(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p as u32,
        None => return CallToolResult::error("Missing pid".into()),
    };
    let timeout = arg_i64(args, "timeout_secs").unwrap_or(30) as u64;
    let start = std::time::Instant::now();
    let mut sys = System::new();
    loop {
        sys.refresh_processes(ProcessesToUpdate::All, true);
        if sys.process(Pid::from_u32(pid)).is_none() {
            return CallToolResult::text(serde_json::json!({
                "pid": pid,
                "exited": true,
                "waited_secs": start.elapsed().as_secs(),
            }).to_string());
        }
        if start.elapsed().as_secs() >= timeout {
            return CallToolResult::text(serde_json::json!({
                "pid": pid,
                "exited": false,
                "timeout": true,
            }).to_string());
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
}

fn proc_priority_get(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p,
        None => return CallToolResult::error("Missing pid".into()),
    };
    #[cfg(windows)]
    {
        CallToolResult::text(serde_json::json!({"pid": pid, "note": "Use Windows Task Manager or WMI for priority info"}).to_string())
    }
    #[cfg(unix)]
    {
        match run_cmd("ps", &["-o", "ni=", "-p", &pid.to_string()]) {
            Ok(nice) => CallToolResult::text(serde_json::json!({"pid": pid, "nice": nice.trim()}).to_string()),
            Err(e) => CallToolResult::error(e),
        }
    }
    #[cfg(not(any(windows, unix)))]
    {
        CallToolResult::error("Not supported on this platform".into())
    }
}

fn proc_priority_set(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p,
        None => return CallToolResult::error("Missing pid".into()),
    };
    let priority = match arg_str(args, "priority") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    #[cfg(unix)]
    {
        let nice_val = match priority {
            "idle" => "19",
            "below_normal" => "10",
            "normal" => "0",
            "above_normal" => "-5",
            "high" => "-10",
            "realtime" => "-20",
            _ => return CallToolResult::error(format!("Unknown priority: {}", priority)),
        };
        match run_cmd("renice", &[nice_val, "-p", &pid.to_string()]) {
            Ok(output) => CallToolResult::text(format!("Set priority of {} to {}: {}", pid, priority, output.trim())),
            Err(e) => CallToolResult::error(e),
        }
    }
    #[cfg(not(unix))]
    {
        CallToolResult::error("Priority setting requires platform-specific implementation".into())
    }
}

fn proc_threads(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p,
        None => return CallToolResult::error("Missing pid".into()),
    };
    #[cfg(unix)]
    {
        match run_cmd("ls", &[&format!("/proc/{}/task", pid)]) {
            Ok(output) => {
                let threads: Vec<&str> = output.split_whitespace().collect();
                CallToolResult::text(serde_json::json!({"pid": pid, "thread_count": threads.len(), "thread_ids": threads}).to_string())
            }
            Err(_) => CallToolResult::text(serde_json::json!({"pid": pid, "note": "Cannot read thread info"}).to_string()),
        }
    }
    #[cfg(not(unix))]
    {
        CallToolResult::text(serde_json::json!({"pid": pid, "note": "Thread listing requires Windows API on Windows"}).to_string())
    }
}

fn proc_elevated(args: &Value) -> CallToolResult {
    let _pid = arg_i64(args, "pid").unwrap_or(0);
    #[cfg(unix)]
    {
        let uid = unsafe { libc::getuid() };
        CallToolResult::text(serde_json::json!({"elevated": uid == 0, "uid": uid}).to_string())
    }
    #[cfg(not(unix))]
    {
        // Check if current process is elevated
        let elevated = std::env::var("SUDO_USER").is_ok() || std::env::var("USERNAME").map(|u| u == "SYSTEM").unwrap_or(false);
        CallToolResult::text(serde_json::json!({"elevated": elevated}).to_string())
    }
}

fn proc_env(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p as u32,
        None => return CallToolResult::error("Missing pid".into()),
    };
    let sys = get_system();
    match sys.process(Pid::from_u32(pid)) {
        Some(proc_) => {
            let env: Vec<Value> = proc_.environ().iter()
                .map(|s| Value::String(s.to_string_lossy().to_string()))
                .collect();
            CallToolResult::text(serde_json::json!({"pid": pid, "env_count": env.len(), "environment": env}).to_string())
        }
        None => CallToolResult::error(format!("Process {} not found", pid)),
    }
}

fn proc_modules(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p,
        None => return CallToolResult::error("Missing pid".into()),
    };
    #[cfg(unix)]
    {
        match std::fs::read_to_string(format!("/proc/{}/maps", pid)) {
            Ok(maps) => {
                let mut modules: Vec<String> = maps.lines()
                    .filter_map(|line| {
                        let parts: Vec<&str> = line.splitn(6, ' ').collect();
                        parts.last().map(|s| s.trim().to_string())
                    })
                    .filter(|s| !s.is_empty() && s.starts_with('/'))
                    .collect();
                modules.sort();
                modules.dedup();
                CallToolResult::text(serde_json::json!({"pid": pid, "count": modules.len(), "modules": modules}).to_string())
            }
            Err(e) => CallToolResult::error(format!("Cannot read modules: {}", e)),
        }
    }
    #[cfg(not(unix))]
    {
        CallToolResult::text(serde_json::json!({"pid": pid, "note": "Module listing requires platform-specific API"}).to_string())
    }
}

fn proc_tree(args: &Value) -> CallToolResult {
    let root_pid = arg_i64(args, "pid").unwrap_or(0) as u32;
    let sys = get_system();

    fn build_tree(sys: &System, pid: u32, depth: usize, output: &mut String) {
        let indent = "  ".repeat(depth);
        if let Some(proc_) = sys.process(Pid::from_u32(pid)) {
            output.push_str(&format!("{}[{}] {}\n", indent, pid, proc_.name().to_string_lossy()));
        }
        for (child_pid, proc_) in sys.processes() {
            if proc_.parent().map(|p| p.as_u32()) == Some(pid) {
                build_tree(sys, child_pid.as_u32(), depth + 1, output);
            }
        }
    }

    let mut output = String::new();
    if root_pid == 0 {
        // Find root processes (no parent)
        for (pid, proc_) in sys.processes() {
            if proc_.parent().is_none() {
                build_tree(&sys, pid.as_u32(), 0, &mut output);
            }
        }
    } else {
        build_tree(&sys, root_pid, 0, &mut output);
    }
    CallToolResult::text(output)
}

fn proc_count(args: &Value) -> CallToolResult {
    let name = arg_str_opt(args, "name");
    let sys = get_system();
    let count = if let Some(n) = name {
        sys.processes().values()
            .filter(|p| p.name().to_string_lossy().to_lowercase().contains(&n.to_lowercase()))
            .count()
    } else {
        sys.processes().len()
    };
    CallToolResult::text(serde_json::json!({"count": count}).to_string())
}

fn proc_top(args: &Value) -> CallToolResult {
    let sort_by = arg_str_opt(args, "sort_by").unwrap_or("cpu");
    let limit = arg_i64(args, "limit").unwrap_or(10) as usize;

    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    std::thread::sleep(std::time::Duration::from_millis(200));
    sys.refresh_processes(ProcessesToUpdate::All, true);

    let mut procs: Vec<Value> = sys.processes().iter().map(|(pid, proc_)| {
        serde_json::json!({
            "pid": pid.as_u32(),
            "name": proc_.name().to_string_lossy(),
            "cpu": proc_.cpu_usage(),
            "memory": proc_.memory(),
            "memory_human": format_bytes(proc_.memory()),
        })
    }).collect();

    procs.sort_by(|a, b| {
        match sort_by {
            "memory" => b["memory"].as_u64().cmp(&a["memory"].as_u64()),
            _ => b["cpu"].as_f64().partial_cmp(&a["cpu"].as_f64()).unwrap_or(std::cmp::Ordering::Equal),
        }
    });
    procs.truncate(limit);
    CallToolResult::text(serde_json::to_string_pretty(&procs).unwrap_or_default())
}

fn proc_find(args: &Value) -> CallToolResult {
    let query = match arg_str(args, "query") {
        Ok(q) => q.to_lowercase(),
        Err(e) => return CallToolResult::error(e),
    };
    let search_in = arg_str_opt(args, "search_in").unwrap_or("name");
    let sys = get_system();

    let results: Vec<Value> = sys.processes().iter().filter_map(|(pid, proc_)| {
        let matched = match search_in {
            "path" => proc_.exe().map(|p| p.display().to_string().to_lowercase().contains(&query)).unwrap_or(false),
            "cmdline" => proc_.cmd().iter().any(|s| s.to_string_lossy().to_lowercase().contains(&query)),
            _ => proc_.name().to_string_lossy().to_lowercase().contains(&query),
        };
        if matched {
            Some(serde_json::json!({
                "pid": pid.as_u32(),
                "name": proc_.name().to_string_lossy(),
                "exe": proc_.exe().map(|p| p.display().to_string()),
            }))
        } else {
            None
        }
    }).collect();

    CallToolResult::text(serde_json::json!({"count": results.len(), "processes": results}).to_string())
}

fn proc_suspend(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p,
        None => return CallToolResult::error("Missing pid".into()),
    };
    #[cfg(unix)]
    {
        match run_cmd("kill", &["-STOP", &pid.to_string()]) {
            Ok(_) => CallToolResult::text(format!("Suspended process {}", pid)),
            Err(e) => CallToolResult::error(e),
        }
    }
    #[cfg(not(unix))]
    {
        CallToolResult::error("Process suspend requires platform-specific API".into())
    }
}

fn proc_resume(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p,
        None => return CallToolResult::error("Missing pid".into()),
    };
    #[cfg(unix)]
    {
        match run_cmd("kill", &["-CONT", &pid.to_string()]) {
            Ok(_) => CallToolResult::text(format!("Resumed process {}", pid)),
            Err(e) => CallToolResult::error(e),
        }
    }
    #[cfg(not(unix))]
    {
        CallToolResult::error("Process resume requires platform-specific API".into())
    }
}

fn proc_affinity_get(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p,
        None => return CallToolResult::error("Missing pid".into()),
    };
    #[cfg(unix)]
    {
        match run_cmd("taskset", &["-p", &pid.to_string()]) {
            Ok(output) => CallToolResult::text(serde_json::json!({"pid": pid, "affinity": output.trim()}).to_string()),
            Err(e) => CallToolResult::error(e),
        }
    }
    #[cfg(not(unix))]
    {
        CallToolResult::text(serde_json::json!({"pid": pid, "note": "Affinity requires platform-specific API"}).to_string())
    }
}

fn proc_affinity_set(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p,
        None => return CallToolResult::error("Missing pid".into()),
    };
    let cores = match args.get("cores").and_then(|v| v.as_array()) {
        Some(c) => c,
        None => return CallToolResult::error("Missing cores array".into()),
    };
    #[cfg(unix)]
    {
        let mask: u64 = cores.iter().filter_map(|v| v.as_u64()).fold(0u64, |acc, c| acc | (1 << c));
        match run_cmd("taskset", &["-p", &format!("{:x}", mask), &pid.to_string()]) {
            Ok(output) => CallToolResult::text(format!("Set affinity of {} to mask {:x}: {}", pid, mask, output.trim())),
            Err(e) => CallToolResult::error(e),
        }
    }
    #[cfg(not(unix))]
    {
        CallToolResult::text(serde_json::json!({"pid": pid, "note": "Affinity requires platform-specific API"}).to_string())
    }
}

fn proc_handle_count(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p,
        None => return CallToolResult::error("Missing pid".into()),
    };
    #[cfg(unix)]
    {
        match std::fs::read_dir(format!("/proc/{}/fd", pid)) {
            Ok(entries) => {
                let count = entries.count();
                CallToolResult::text(serde_json::json!({"pid": pid, "handle_count": count}).to_string())
            }
            Err(e) => CallToolResult::error(format!("Cannot read fd count: {}", e)),
        }
    }
    #[cfg(not(unix))]
    {
        CallToolResult::text(serde_json::json!({"pid": pid, "note": "Handle count requires platform-specific API"}).to_string())
    }
}

fn proc_uptime(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p as u32,
        None => return CallToolResult::error("Missing pid".into()),
    };
    let sys = get_system();
    match sys.process(Pid::from_u32(pid)) {
        Some(proc_) => {
            let run_time = proc_.run_time();
            let hours = run_time / 3600;
            let minutes = (run_time % 3600) / 60;
            let seconds = run_time % 60;
            CallToolResult::text(serde_json::json!({
                "pid": pid,
                "uptime_secs": run_time,
                "uptime_human": format!("{}h {}m {}s", hours, minutes, seconds),
                "start_time": proc_.start_time(),
            }).to_string())
        }
        None => CallToolResult::error(format!("Process {} not found", pid)),
    }
}

fn proc_signal(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p,
        None => return CallToolResult::error("Missing pid".into()),
    };
    let signal = arg_str_opt(args, "signal").unwrap_or("SIGTERM");

    #[cfg(unix)]
    {
        let sig_arg = match signal {
            "SIGKILL" => "-9",
            "SIGTERM" => "-15",
            "SIGSTOP" => "-19",
            "SIGCONT" => "-18",
            "SIGHUP" => "-1",
            "SIGUSR1" => "-10",
            "SIGUSR2" => "-12",
            _ => return CallToolResult::error(format!("Unknown signal: {}", signal)),
        };
        match run_cmd("kill", &[sig_arg, &pid.to_string()]) {
            Ok(_) => CallToolResult::text(format!("Sent {} to process {}", signal, pid)),
            Err(e) => CallToolResult::error(e),
        }
    }
    #[cfg(not(unix))]
    {
        // On Windows, only terminate is available through basic API
        let sys = get_system();
        if let Some(proc_) = sys.process(Pid::from_u32(pid as u32)) {
            proc_.kill();
            CallToolResult::text(format!("Terminated process {}", pid))
        } else {
            CallToolResult::error(format!("Process {} not found", pid))
        }
    }
}

fn proc_nice(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p,
        None => return CallToolResult::error("Missing pid".into()),
    };
    let value = arg_i64(args, "value");

    #[cfg(unix)]
    {
        if let Some(nice) = value {
            match run_cmd("renice", &[&nice.to_string(), "-p", &pid.to_string()]) {
                Ok(output) => CallToolResult::text(format!("Set nice value: {}", output.trim())),
                Err(e) => CallToolResult::error(e),
            }
        } else {
            match run_cmd("ps", &["-o", "ni=", "-p", &pid.to_string()]) {
                Ok(output) => CallToolResult::text(serde_json::json!({"pid": pid, "nice": output.trim()}).to_string()),
                Err(e) => CallToolResult::error(e),
            }
        }
    }
    #[cfg(not(unix))]
    {
        CallToolResult::error("Nice values are Unix-specific".into())
    }
}

fn proc_resource_limits(args: &Value) -> CallToolResult {
    let pid = match arg_i64(args, "pid") {
        Some(p) => p as u32,
        None => return CallToolResult::error("Missing pid".into()),
    };
    let sys = get_system();
    match sys.process(Pid::from_u32(pid)) {
        Some(proc_) => {
            CallToolResult::text(serde_json::json!({
                "pid": pid,
                "memory": proc_.memory(),
                "virtual_memory": proc_.virtual_memory(),
                "cpu_usage": proc_.cpu_usage(),
                "disk_read": proc_.disk_usage().read_bytes,
                "disk_written": proc_.disk_usage().written_bytes,
                "run_time": proc_.run_time(),
            }).to_string())
        }
        None => CallToolResult::error(format!("Process {} not found", pid)),
    }
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    for unit in UNITS {
        if size < 1024.0 {
            return format!("{:.1} {}", size, unit);
        }
        size /= 1024.0;
    }
    format!("{:.1} PB", size)
}
