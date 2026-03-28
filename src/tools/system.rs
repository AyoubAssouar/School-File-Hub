use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64, run_cmd};
use serde_json::Value;
use sysinfo::System;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition { name: "sys_info".into(), description: "Get OS and system info".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "sys_version".into(), description: "Get OS version details".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "sys_uptime".into(), description: "Get system uptime".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "sys_boot_time".into(), description: "Get last boot time".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "cpu_info".into(), description: "Get CPU information".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "cpu_usage".into(), description: "Get CPU usage (global and per-core)".into(),
            input_schema: schema_object(vec![("per_core", prop_boolean("Show per-core usage"))], vec![]) },
        ToolDefinition { name: "cpu_temperature".into(), description: "Get CPU temperature".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "memory_info".into(), description: "Get memory usage info".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "disk_info".into(), description: "Get disk/drive information".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "disk_io".into(), description: "Get disk I/O statistics".into(),
            input_schema: schema_object(vec![("duration_secs", prop_integer("Measurement duration"))], vec![]) },
        ToolDefinition { name: "gpu_info".into(), description: "Get GPU information".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "battery_info".into(), description: "Get battery info".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "monitor_info".into(), description: "Get monitor/display info".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "audio_devices".into(), description: "List audio devices".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "audio_volume_get".into(), description: "Get system audio volume".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "audio_volume_set".into(), description: "Set system audio volume".into(),
            input_schema: schema_object(vec![("volume", prop_integer("Volume 0-100"))], vec!["volume"]) },
        ToolDefinition { name: "clipboard_read".into(), description: "Read clipboard contents".into(),
            input_schema: schema_object(vec![("format", prop_string_enum("Format", &["text", "html"]))], vec![]) },
        ToolDefinition { name: "clipboard_write".into(), description: "Write text to clipboard".into(),
            input_schema: schema_object(vec![("text", prop_string("Text to copy"))], vec!["text"]) },
        ToolDefinition { name: "clipboard_clear".into(), description: "Clear the clipboard".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "screenshot".into(), description: "Take a screenshot".into(),
            input_schema: schema_object(vec![
                ("output", prop_string("Output file path")),
                ("area", prop_string_enum("Capture area", &["fullscreen", "active_window"])),
            ], vec!["output"]) },
        ToolDefinition { name: "wallpaper_get".into(), description: "Get current wallpaper path".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "wallpaper_set".into(), description: "Set desktop wallpaper".into(),
            input_schema: schema_object(vec![("path", prop_string("Image file path"))], vec!["path"]) },
        ToolDefinition { name: "theme_get".into(), description: "Get current theme (dark/light)".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "shutdown".into(), description: "Shutdown the computer".into(),
            input_schema: schema_object(vec![
                ("delay_secs", prop_integer("Delay before shutdown")),
                ("force", prop_boolean("Force close apps")),
            ], vec![]) },
        ToolDefinition { name: "restart".into(), description: "Restart the computer".into(),
            input_schema: schema_object(vec![
                ("delay_secs", prop_integer("Delay before restart")),
            ], vec![]) },
        ToolDefinition { name: "sleep_system".into(), description: "Put computer to sleep".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "lock_workstation".into(), description: "Lock the workstation".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "env_list".into(), description: "List environment variables".into(),
            input_schema: schema_object(vec![("filter", prop_string("Filter by name"))], vec![]) },
        ToolDefinition { name: "env_get".into(), description: "Get an environment variable".into(),
            input_schema: schema_object(vec![("name", prop_string("Variable name"))], vec!["name"]) },
        ToolDefinition { name: "env_set".into(), description: "Set an environment variable (current process)".into(),
            input_schema: schema_object(vec![
                ("name", prop_string("Variable name")),
                ("value", prop_string("Value")),
            ], vec!["name", "value"]) },
        ToolDefinition { name: "idle_time".into(), description: "Get system idle time".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "sys_locale".into(), description: "Get system locale and timezone".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "sys_users".into(), description: "List logged-in users".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "sys_load".into(), description: "Get system load averages".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "sys_kernel".into(), description: "Get kernel version info".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "sys_path".into(), description: "Get or modify PATH variable".into(),
            input_schema: schema_object(vec![
                ("action", prop_string_enum("Action", &["get", "add", "remove"])),
                ("path", prop_string("Path to add/remove")),
            ], vec![]) },
        ToolDefinition { name: "sys_temp_dir".into(), description: "Get temp directory path".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "sys_home_dir".into(), description: "Get user home directory".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "sys_arch".into(), description: "Get system architecture".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "sys_hostname".into(), description: "Get system hostname".into(),
            input_schema: schema_object(vec![], vec![]) },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "sys_info" => Some(sys_info(args)),
        "sys_version" => Some(sys_version(args)),
        "sys_uptime" => Some(sys_uptime(args)),
        "sys_boot_time" => Some(sys_boot_time(args)),
        "cpu_info" => Some(cpu_info(args)),
        "cpu_usage" => Some(cpu_usage(args)),
        "cpu_temperature" => Some(cpu_temperature(args)),
        "memory_info" => Some(memory_info(args)),
        "disk_info" => Some(disk_info(args)),
        "disk_io" => Some(disk_io(args)),
        "gpu_info" => Some(gpu_info(args)),
        "battery_info" => Some(battery_info(args)),
        "monitor_info" => Some(monitor_info(args)),
        "audio_devices" => Some(audio_devices(args)),
        "audio_volume_get" => Some(audio_volume_get(args)),
        "audio_volume_set" => Some(audio_volume_set(args)),
        "clipboard_read" => Some(clipboard_read(args)),
        "clipboard_write" => Some(clipboard_write(args)),
        "clipboard_clear" => Some(clipboard_clear(args)),
        "screenshot" => Some(screenshot(args)),
        "wallpaper_get" => Some(wallpaper_get(args)),
        "wallpaper_set" => Some(wallpaper_set(args)),
        "theme_get" => Some(theme_get(args)),
        "shutdown" => Some(shutdown_sys(args)),
        "restart" => Some(restart_sys(args)),
        "sleep_system" => Some(sleep_system(args)),
        "lock_workstation" => Some(lock_workstation(args)),
        "env_list" => Some(env_list(args)),
        "env_get" => Some(env_get(args)),
        "env_set" => Some(env_set(args)),
        "idle_time" => Some(idle_time(args)),
        "sys_locale" => Some(sys_locale(args)),
        "sys_users" => Some(sys_users(args)),
        "sys_load" => Some(sys_load(args)),
        "sys_kernel" => Some(sys_kernel(args)),
        "sys_path" => Some(sys_path(args)),
        "sys_temp_dir" => Some(sys_temp_dir(args)),
        "sys_home_dir" => Some(sys_home_dir(args)),
        "sys_arch" => Some(sys_arch(args)),
        "sys_hostname" => Some(sys_hostname(args)),
        _ => None,
    }
}

fn fmt(bytes: u64) -> String {
    const U: &[&str] = &["B","KB","MB","GB","TB"];
    let mut s = bytes as f64;
    for u in U { if s < 1024.0 { return format!("{:.1} {}", s, u); } s /= 1024.0; }
    format!("{:.1} PB", s)
}

fn sys_info(_args: &Value) -> CallToolResult {
    CallToolResult::text(serde_json::json!({
        "os_name": System::name(),
        "os_version": System::os_version(),
        "kernel_version": System::kernel_version(),
        "hostname": System::host_name(),
        "arch": std::env::consts::ARCH,
        "os": std::env::consts::OS,
        "family": std::env::consts::FAMILY,
        "cpu_arch": System::cpu_arch(),
    }).to_string())
}

fn sys_version(_args: &Value) -> CallToolResult {
    CallToolResult::text(serde_json::json!({
        "os_name": System::name(),
        "os_version": System::os_version(),
        "kernel_version": System::kernel_version(),
        "long_os_version": System::long_os_version(),
        "distribution_id": System::distribution_id(),
    }).to_string())
}

fn sys_uptime(_args: &Value) -> CallToolResult {
    let uptime = System::uptime();
    let days = uptime / 86400;
    let hours = (uptime % 86400) / 3600;
    let mins = (uptime % 3600) / 60;
    let secs = uptime % 60;
    CallToolResult::text(serde_json::json!({
        "uptime_seconds": uptime,
        "uptime_human": format!("{}d {}h {}m {}s", days, hours, mins, secs),
    }).to_string())
}

fn sys_boot_time(_args: &Value) -> CallToolResult {
    let boot = System::boot_time();
    CallToolResult::text(serde_json::json!({
        "boot_time_epoch": boot,
        "boot_time": chrono::DateTime::from_timestamp(boot as i64, 0).map(|d| d.to_rfc3339()),
    }).to_string())
}

fn cpu_info(_args: &Value) -> CallToolResult {
    let mut sys = System::new();
    sys.refresh_cpu_all();
    let cpus = sys.cpus();
    let first = cpus.first();
    CallToolResult::text(serde_json::json!({
        "brand": first.map(|c| c.brand().to_string()),
        "vendor_id": first.map(|c| c.vendor_id().to_string()),
        "physical_cores": System::physical_core_count(),
        "logical_cores": cpus.len(),
        "frequency_mhz": first.map(|c| c.frequency()),
        "arch": System::cpu_arch(),
    }).to_string())
}

fn cpu_usage(args: &Value) -> CallToolResult {
    let per_core = arg_bool(args, "per_core", false);
    let mut sys = System::new();
    sys.refresh_cpu_all();
    std::thread::sleep(std::time::Duration::from_millis(300));
    sys.refresh_cpu_all();
    
    let global = sys.global_cpu_usage();
    if per_core {
        let cores: Vec<Value> = sys.cpus().iter().enumerate().map(|(i, cpu)| {
            serde_json::json!({"core": i, "usage": cpu.cpu_usage(), "frequency_mhz": cpu.frequency()})
        }).collect();
        CallToolResult::text(serde_json::json!({"global_usage": global, "cores": cores}).to_string())
    } else {
        CallToolResult::text(serde_json::json!({"global_usage": global}).to_string())
    }
}

fn cpu_temperature(_args: &Value) -> CallToolResult {
    use sysinfo::Components;
    let components = Components::new_with_refreshed_list();
    let temps: Vec<Value> = components.list().iter().map(|c| {
        serde_json::json!({
            "label": c.label(),
            "temperature": c.temperature(),
            "max": c.max(),
            "critical": c.critical(),
        })
    }).collect();
    if temps.is_empty() {
        CallToolResult::text(serde_json::json!({"note": "No temperature sensors found"}).to_string())
    } else {
        CallToolResult::text(serde_json::to_string_pretty(&temps).unwrap_or_default())
    }
}

fn memory_info(_args: &Value) -> CallToolResult {
    let mut sys = System::new();
    sys.refresh_memory();
    CallToolResult::text(serde_json::json!({
        "total": sys.total_memory(),
        "used": sys.used_memory(),
        "free": sys.free_memory(),
        "available": sys.available_memory(),
        "total_swap": sys.total_swap(),
        "used_swap": sys.used_swap(),
        "free_swap": sys.free_swap(),
        "total_human": fmt(sys.total_memory()),
        "used_human": fmt(sys.used_memory()),
        "free_human": fmt(sys.free_memory()),
        "usage_percent": format!("{:.1}%", sys.used_memory() as f64 / sys.total_memory() as f64 * 100.0),
    }).to_string())
}

fn disk_info(_args: &Value) -> CallToolResult {
    use sysinfo::Disks;
    let disks = Disks::new_with_refreshed_list();
    let result: Vec<Value> = disks.list().iter().map(|d| {
        let total = d.total_space();
        let avail = d.available_space();
        let used = total - avail;
        serde_json::json!({
            "name": d.name().to_string_lossy(),
            "mount_point": d.mount_point().display().to_string(),
            "file_system": String::from_utf8_lossy(d.file_system().as_encoded_bytes()),
            "kind": format!("{:?}", d.kind()),
            "is_removable": d.is_removable(),
            "total": total, "available": avail, "used": used,
            "total_human": fmt(total), "available_human": fmt(avail), "used_human": fmt(used),
            "usage_percent": if total > 0 { format!("{:.1}%", used as f64 / total as f64 * 100.0) } else { "0%".into() },
        })
    }).collect();
    CallToolResult::text(serde_json::to_string_pretty(&result).unwrap_or_default())
}

fn disk_io(args: &Value) -> CallToolResult {
    let duration = arg_i64(args, "duration_secs").unwrap_or(2) as u64;
    use sysinfo::{System as Sys, Pid, ProcessesToUpdate};
    let mut sys = Sys::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let (mut total_read, mut total_write) = (0u64, 0u64);
    for (_, p) in sys.processes() {
        total_read += p.disk_usage().read_bytes;
        total_write += p.disk_usage().written_bytes;
    }
    std::thread::sleep(std::time::Duration::from_secs(duration));
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let (mut total_read2, mut total_write2) = (0u64, 0u64);
    for (_, p) in sys.processes() {
        total_read2 += p.disk_usage().read_bytes;
        total_write2 += p.disk_usage().written_bytes;
    }
    CallToolResult::text(serde_json::json!({
        "read_bytes_per_sec": (total_read2.saturating_sub(total_read)) / duration,
        "write_bytes_per_sec": (total_write2.saturating_sub(total_write)) / duration,
        "duration_secs": duration,
    }).to_string())
}

fn gpu_info(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "windows")]
    { match run_cmd("wmic", &["path", "Win32_VideoController", "get", "Name,DriverVersion,AdapterRAM", "/format:list"]) {
        Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "linux")]
    { match run_cmd("lspci", &["-v"]) {
        Ok(o) => { let gpu: Vec<&str> = o.lines().filter(|l| l.to_lowercase().contains("vga") || l.to_lowercase().contains("3d")).collect(); CallToolResult::text(gpu.join("\n")) }
        Err(_) => CallToolResult::text("GPU info: install lspci (pciutils)".into()) } }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    { CallToolResult::text("GPU info not available on this platform".into()) }
}

fn battery_info(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    {
        let capacity = std::fs::read_to_string("/sys/class/power_supply/BAT0/capacity").ok();
        let status = std::fs::read_to_string("/sys/class/power_supply/BAT0/status").ok();
        if capacity.is_some() || status.is_some() {
            CallToolResult::text(serde_json::json!({
                "percentage": capacity.as_ref().map(|c| c.trim()),
                "status": status.as_ref().map(|s| s.trim()),
            }).to_string())
        } else {
            CallToolResult::text(serde_json::json!({"note": "No battery found"}).to_string())
        }
    }
    #[cfg(target_os = "windows")]
    { match run_cmd("wmic", &["path", "Win32_Battery", "get", "EstimatedChargeRemaining,BatteryStatus", "/format:list"]) {
        Ok(o) => CallToolResult::text(o),
        Err(_) => CallToolResult::text(serde_json::json!({"note": "No battery or WMI error"}).to_string()) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::text(serde_json::json!({"note": "Battery info not available"}).to_string()) }
}

fn monitor_info(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("xrandr", &["--current"]) { Ok(o) => CallToolResult::text(o), Err(_) =>
        match run_cmd("wlr-randr", &[]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::text("Display info: install xrandr or wlr-randr".into()) } } }
    #[cfg(target_os = "windows")]
    { match run_cmd("wmic", &["path", "Win32_VideoController", "get", "CurrentHorizontalResolution,CurrentVerticalResolution,CurrentRefreshRate", "/format:list"]) {
        Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::text("Monitor info not available".into()) }
}

fn audio_devices(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("pactl", &["list", "short", "sinks"]) {
        Ok(o) => CallToolResult::text(o),
        Err(_) => match run_cmd("aplay", &["-l"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } } }
    #[cfg(target_os = "windows")]
    { match run_cmd("powershell", &["-Command", "Get-AudioDevice -List"]) {
        Ok(o) => CallToolResult::text(o),
        Err(_) => CallToolResult::text("Audio devices: install AudioDeviceCmdlets or use Sound settings".into()) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::text("Audio device listing not available".into()) }
}

fn audio_volume_get(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("pactl", &["get-sink-volume", "@DEFAULT_SINK@"]) { Ok(o) => CallToolResult::text(o.trim().into()), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { CallToolResult::text("Volume control requires Windows Audio API".into()) }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::text("Volume control not available".into()) }
}

fn audio_volume_set(args: &Value) -> CallToolResult {
    let volume = match arg_i64(args, "volume") { Some(v) => v.min(100).max(0), None => return CallToolResult::error("Missing volume".into()) };
    #[cfg(target_os = "linux")]
    { match run_cmd("pactl", &["set-sink-volume", "@DEFAULT_SINK@", &format!("{}%", volume)]) {
        Ok(_) => CallToolResult::text(format!("Volume set to {}%", volume)), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { CallToolResult::text("Volume control requires Windows Audio API".into()) }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::text("Volume control not available".into()) }
}

fn clipboard_read(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("xclip", &["-selection", "clipboard", "-o"]) {
        Ok(o) => CallToolResult::text(o),
        Err(_) => match run_cmd("xsel", &["--clipboard", "--output"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(format!("Install xclip or xsel: {}", e)) } } }
    #[cfg(target_os = "windows")]
    { match run_cmd("powershell", &["-Command", "Get-Clipboard"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "macos")]
    { match run_cmd("pbpaste", &[]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    { CallToolResult::error("Clipboard not supported".into()) }
}

fn clipboard_write(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    {
        use std::io::Write;
        match std::process::Command::new("xclip").args(&["-selection", "clipboard"]).stdin(std::process::Stdio::piped()).spawn() {
            Ok(mut child) => {
                if let Some(mut stdin) = child.stdin.take() { let _ = stdin.write_all(text.as_bytes()); }
                let _ = child.wait();
                CallToolResult::text("Copied to clipboard".into())
            }
            Err(_) => CallToolResult::error("Install xclip".into()),
        }
    }
    #[cfg(target_os = "windows")]
    { match run_cmd("powershell", &["-Command", &format!("Set-Clipboard -Value '{}'", text.replace('\'', "''"))]) {
        Ok(_) => CallToolResult::text("Copied to clipboard".into()), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Clipboard not supported".into()) }
}

fn clipboard_clear(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { let _ = run_cmd("xclip", &["-selection", "clipboard", "/dev/null"]); CallToolResult::text("Clipboard cleared".into()) }
    #[cfg(target_os = "windows")]
    { match run_cmd("powershell", &["-Command", "Set-Clipboard -Value ''"]) { Ok(_) => CallToolResult::text("Clipboard cleared".into()), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn screenshot(args: &Value) -> CallToolResult {
    let output = match arg_str(args, "output") { Ok(o) => o, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("scrot", &[output]) { Ok(_) => CallToolResult::text(format!("Screenshot saved to {}", output)),
        Err(_) => match run_cmd("gnome-screenshot", &["-f", output]) { Ok(_) => CallToolResult::text(format!("Screenshot saved to {}", output)), Err(e) => CallToolResult::error(format!("Install scrot or gnome-screenshot: {}", e)) } } }
    #[cfg(target_os = "windows")]
    { CallToolResult::text("Screenshot: use Windows Snipping Tool or Win+PrintScreen".into()) }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn wallpaper_get(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("gsettings", &["get", "org.gnome.desktop.background", "picture-uri"]) { Ok(o) => CallToolResult::text(o.trim().into()), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { CallToolResult::text("Use registry: HKCU\\Control Panel\\Desktop\\Wallpaper".into()) }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn wallpaper_set(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("gsettings", &["set", "org.gnome.desktop.background", "picture-uri", &format!("file://{}", path)]) {
        Ok(_) => CallToolResult::text(format!("Wallpaper set to {}", path)), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { CallToolResult::text("Wallpaper setting requires Windows API (SystemParametersInfo)".into()) }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn theme_get(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("gsettings", &["get", "org.gnome.desktop.interface", "color-scheme"]) {
        Ok(o) => { let dark = o.contains("dark"); CallToolResult::text(serde_json::json!({"theme": if dark {"dark"} else {"light"}, "raw": o.trim()}).to_string()) }
        Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { CallToolResult::text("Check registry: HKCU\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\\AppsUseLightTheme".into()) }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn shutdown_sys(args: &Value) -> CallToolResult {
    let delay = arg_i64(args, "delay_secs").unwrap_or(0).to_string();
    #[cfg(target_os = "windows")]
    { match run_cmd("shutdown", &["/s", "/t", &delay]) { Ok(o) => CallToolResult::text(format!("Shutdown initiated: {}", o.trim())), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    { match run_cmd("shutdown", &["-h", &format!("+{}", (delay.parse::<i64>().unwrap_or(0) / 60).max(0))]) { Ok(o) => CallToolResult::text(format!("Shutdown initiated: {}", o.trim())), Err(e) => CallToolResult::error(e) } }
}

fn restart_sys(args: &Value) -> CallToolResult {
    let delay = arg_i64(args, "delay_secs").unwrap_or(0).to_string();
    #[cfg(target_os = "windows")]
    { match run_cmd("shutdown", &["/r", "/t", &delay]) { Ok(o) => CallToolResult::text(format!("Restart initiated: {}", o.trim())), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    { match run_cmd("shutdown", &["-r", &format!("+{}", (delay.parse::<i64>().unwrap_or(0) / 60).max(0))]) { Ok(o) => CallToolResult::text(format!("Restart initiated: {}", o.trim())), Err(e) => CallToolResult::error(e) } }
}

fn sleep_system(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "windows")]
    { match run_cmd("rundll32.exe", &["powrprof.dll,SetSuspendState", "0,1,0"]) { Ok(_) => CallToolResult::text("Sleep initiated".into()), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "linux")]
    { match run_cmd("systemctl", &["suspend"]) { Ok(_) => CallToolResult::text("Sleep initiated".into()), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    { CallToolResult::error("Not supported".into()) }
}

fn lock_workstation(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "windows")]
    { match run_cmd("rundll32.exe", &["user32.dll,LockWorkStation"]) { Ok(_) => CallToolResult::text("Workstation locked".into()), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "linux")]
    { match run_cmd("loginctl", &["lock-session"]) { Ok(_) => CallToolResult::text("Session locked".into()),
        Err(_) => match run_cmd("xdg-screensaver", &["lock"]) { Ok(_) => CallToolResult::text("Locked".into()), Err(e) => CallToolResult::error(e) } } }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    { CallToolResult::error("Not supported".into()) }
}

fn env_list(args: &Value) -> CallToolResult {
    let filter = arg_str_opt(args, "filter");
    let vars: Vec<Value> = std::env::vars()
        .filter(|(k, _)| filter.map(|f| k.to_lowercase().contains(&f.to_lowercase())).unwrap_or(true))
        .map(|(k, v)| serde_json::json!({"name": k, "value": v}))
        .collect();
    CallToolResult::text(serde_json::json!({"count": vars.len(), "variables": vars}).to_string())
}

fn env_get(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    match std::env::var(name) {
        Ok(val) => CallToolResult::text(serde_json::json!({"name": name, "value": val}).to_string()),
        Err(_) => CallToolResult::text(serde_json::json!({"name": name, "value": null, "exists": false}).to_string()),
    }
}

fn env_set(args: &Value) -> CallToolResult {
    let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    let value = match arg_str(args, "value") { Ok(v) => v, Err(e) => return CallToolResult::error(e) };
    std::env::set_var(name, value);
    CallToolResult::text(format!("Set {}={} (current process only)", name, value))
}

fn idle_time(_args: &Value) -> CallToolResult {
    CallToolResult::text(serde_json::json!({"note": "Idle time detection requires platform-specific API (GetLastInputInfo on Windows, XScreenSaverQueryInfo on X11)"}).to_string())
}

fn sys_locale(_args: &Value) -> CallToolResult {
    let lang = std::env::var("LANG").unwrap_or_default();
    let tz = std::env::var("TZ").unwrap_or_default();
    let lc_all = std::env::var("LC_ALL").unwrap_or_default();
    CallToolResult::text(serde_json::json!({
        "LANG": lang, "TZ": tz, "LC_ALL": lc_all,
        "utc_now": chrono::Utc::now().to_rfc3339(),
        "local_now": chrono::Local::now().to_rfc3339(),
    }).to_string())
}

fn sys_users(_args: &Value) -> CallToolResult {
    match run_cmd("who", &[]) {
        Ok(o) => CallToolResult::text(o),
        Err(_) => {
            let user = std::env::var("USER").or_else(|_| std::env::var("USERNAME")).unwrap_or_default();
            CallToolResult::text(serde_json::json!({"current_user": user}).to_string())
        }
    }
}

fn sys_load(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    {
        match std::fs::read_to_string("/proc/loadavg") {
            Ok(content) => {
                let parts: Vec<&str> = content.split_whitespace().collect();
                CallToolResult::text(serde_json::json!({
                    "load_1m": parts.first(),
                    "load_5m": parts.get(1),
                    "load_15m": parts.get(2),
                }).to_string())
            }
            Err(e) => CallToolResult::error(format!("Failed: {}", e)),
        }
    }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("Load averages are Linux-specific. Use cpu_usage for cross-platform CPU metrics.".into()) }
}

fn sys_kernel(_args: &Value) -> CallToolResult {
    CallToolResult::text(serde_json::json!({
        "kernel_version": System::kernel_version(),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
    }).to_string())
}

fn sys_path(args: &Value) -> CallToolResult {
    let action = arg_str_opt(args, "action").unwrap_or("get");
    let path_env = std::env::var("PATH").unwrap_or_default();
    match action {
        "get" => {
            let sep = if cfg!(windows) { ";" } else { ":" };
            let paths: Vec<&str> = path_env.split(sep).collect();
            CallToolResult::text(serde_json::json!({"count": paths.len(), "paths": paths}).to_string())
        }
        "add" => {
            let new_path = match arg_str(args, "path") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
            let sep = if cfg!(windows) { ";" } else { ":" };
            let new_env = format!("{}{}{}", path_env, sep, new_path);
            std::env::set_var("PATH", &new_env);
            CallToolResult::text(format!("Added {} to PATH (current process only)", new_path))
        }
        _ => CallToolResult::error(format!("Unknown action: {}", action)),
    }
}

fn sys_temp_dir(_args: &Value) -> CallToolResult {
    CallToolResult::text(serde_json::json!({"temp_dir": std::env::temp_dir().display().to_string()}).to_string())
}

fn sys_home_dir(_args: &Value) -> CallToolResult {
    let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_default();
    CallToolResult::text(serde_json::json!({"home_dir": home}).to_string())
}

fn sys_arch(_args: &Value) -> CallToolResult {
    CallToolResult::text(serde_json::json!({
        "arch": std::env::consts::ARCH,
        "os": std::env::consts::OS,
        "family": std::env::consts::FAMILY,
        "pointer_width": std::mem::size_of::<usize>() * 8,
    }).to_string())
}

fn sys_hostname(_args: &Value) -> CallToolResult {
    CallToolResult::text(serde_json::json!({"hostname": System::host_name()}).to_string())
}
