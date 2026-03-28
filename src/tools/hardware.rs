use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64, run_cmd};
use serde_json::Value;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition { name: "usb_list".into(), description: "List USB devices".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "bluetooth_list".into(), description: "List Bluetooth devices".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "printer_list".into(), description: "List printers".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "printer_jobs".into(), description: "List print queue jobs".into(),
            input_schema: schema_object(vec![("printer", prop_string("Printer name"))], vec![]) },
        ToolDefinition { name: "webcam_list".into(), description: "List webcam devices".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "microphone_list".into(), description: "List microphone devices".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "speaker_test".into(), description: "Play a test tone".into(),
            input_schema: schema_object(vec![
                ("frequency", prop_integer("Frequency in Hz (default 440)")),
                ("duration_ms", prop_integer("Duration in ms (default 1000)")),
            ], vec![]) },
        ToolDefinition { name: "pci_devices".into(), description: "List PCI devices".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "block_devices".into(), description: "List block devices (drives)".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "smart_info".into(), description: "Get SMART disk health info".into(),
            input_schema: schema_object(vec![("device", prop_string("Device path (e.g., /dev/sda)"))], vec!["device"]) },
        ToolDefinition { name: "hardware_info".into(), description: "Get full hardware summary".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "dmi_info".into(), description: "Get DMI/SMBIOS system info".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "sensor_list".into(), description: "List hardware sensors and readings".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "fan_speed".into(), description: "Get fan speed readings".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "power_info".into(), description: "Get power supply/battery details".into(),
            input_schema: schema_object(vec![], vec![]) },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "usb_list" => Some(usb_list()), "bluetooth_list" => Some(bluetooth_list()),
        "printer_list" => Some(printer_list()), "printer_jobs" => Some(printer_jobs(args)),
        "webcam_list" => Some(webcam_list()), "microphone_list" => Some(microphone_list()),
        "speaker_test" => Some(speaker_test(args)), "pci_devices" => Some(pci_devices()),
        "block_devices" => Some(block_devices()), "smart_info" => Some(smart_info(args)),
        "hardware_info" => Some(hardware_info()), "dmi_info" => Some(dmi_info()),
        "sensor_list" => Some(sensor_list()), "fan_speed" => Some(fan_speed()),
        "power_info" => Some(power_info()),
        _ => None,
    }
}

fn usb_list() -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("lsusb", &[]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("wmic", &["path", "Win32_USBHub", "get", "DeviceID,Description,Status", "/format:list"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn bluetooth_list() -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("bluetoothctl", &["devices"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(format!("bluetoothctl not found: {}", e)) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("Bluetooth listing requires platform-specific API".into()) }
}

fn printer_list() -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("lpstat", &["-p", "-d"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("wmic", &["printer", "get", "Name,Default,Status", "/format:list"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn printer_jobs(args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("lpq", &["-a"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("Print queue: platform-specific".into()) }
}

fn webcam_list() -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("v4l2-ctl", &["--list-devices"]) { Ok(o) => CallToolResult::text(o),
        Err(_) => match run_cmd("ls", &["-la", "/dev/video*"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("Webcam listing: platform-specific".into()) }
}

fn microphone_list() -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("pactl", &["list", "short", "sources"]) { Ok(o) => CallToolResult::text(o),
        Err(_) => match run_cmd("arecord", &["-l"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("Microphone listing: platform-specific".into()) }
}

fn speaker_test(args: &Value) -> CallToolResult {
    let freq = arg_i64(args, "frequency").unwrap_or(440);
    let duration = arg_i64(args, "duration_ms").unwrap_or(1000);
    #[cfg(target_os = "linux")]
    { match run_cmd("speaker-test", &["-t", "sine", "-f", &freq.to_string(), "-l", "1", "-p", &(duration / 1000).max(1).to_string()]) {
        Ok(o) => CallToolResult::text(format!("Played {}Hz for {}ms", freq, duration)),
        Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text(format!("Speaker test: {}Hz for {}ms - requires platform audio API", freq, duration)) }
}

fn pci_devices() -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("lspci", &[]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("PCI device listing: install lspci or use device manager".into()) }
}

fn block_devices() -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("lsblk", &["-o", "NAME,SIZE,TYPE,MOUNTPOINT,FSTYPE,MODEL"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("wmic", &["diskdrive", "get", "Model,Size,Status", "/format:list"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn smart_info(args: &Value) -> CallToolResult {
    let device = match arg_str(args, "device") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    match run_cmd("smartctl", &["-a", device]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(format!("Install smartmontools: {}", e)) }
}

fn hardware_info() -> CallToolResult {
    let mut info = String::new();
    let mut sys = sysinfo::System::new_all();
    sys.refresh_all();
    info.push_str(&format!("OS: {} {}\n", sysinfo::System::name().unwrap_or_default(), sysinfo::System::os_version().unwrap_or_default()));
    info.push_str(&format!("Hostname: {}\n", sysinfo::System::host_name().unwrap_or_default()));
    info.push_str(&format!("Kernel: {}\n", sysinfo::System::kernel_version().unwrap_or_default()));
    info.push_str(&format!("CPU: {} ({} cores)\n", sys.cpus().first().map(|c| c.brand()).unwrap_or("Unknown"), sys.cpus().len()));
    info.push_str(&format!("Memory: {:.1} GB total, {:.1} GB used\n", sys.total_memory() as f64 / 1e9, sys.used_memory() as f64 / 1e9));
    let disks = sysinfo::Disks::new_with_refreshed_list();
    for d in disks.list() {
        info.push_str(&format!("Disk {}: {:.1} GB total, {:.1} GB free\n",
            d.name().to_string_lossy(), d.total_space() as f64 / 1e9, d.available_space() as f64 / 1e9));
    }
    CallToolResult::text(info)
}

fn dmi_info() -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("dmidecode", &["-t", "system"]) { Ok(o) => CallToolResult::text(o),
        Err(_) => match run_cmd("cat", &["/sys/devices/virtual/dmi/id/product_name"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } } }
    #[cfg(target_os = "windows")]
    { match run_cmd("wmic", &["csproduct", "get", "Name,Vendor,Version,UUID", "/format:list"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn sensor_list() -> CallToolResult {
    use sysinfo::Components;
    let components = Components::new_with_refreshed_list();
    let sensors: Vec<Value> = components.list().iter().map(|c| serde_json::json!({
        "label": c.label(), "temp": c.temperature(), "max": c.max(), "critical": c.critical(),
    })).collect();
    if sensors.is_empty() {
        #[cfg(target_os = "linux")]
        { match run_cmd("sensors", &[]) { Ok(o) => return CallToolResult::text(o), Err(_) => {} } }
        CallToolResult::text("No sensors found. Install lm-sensors on Linux.".into())
    } else {
        CallToolResult::text(serde_json::to_string_pretty(&sensors).unwrap_or_default())
    }
}

fn fan_speed() -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("sensors", &[]) {
        Ok(o) => { let fan_lines: Vec<&str> = o.lines().filter(|l| l.to_lowercase().contains("fan") || l.to_lowercase().contains("rpm")).collect();
            if fan_lines.is_empty() { CallToolResult::text("No fan data found".into()) } else { CallToolResult::text(fan_lines.join("\n")) } }
        Err(e) => CallToolResult::error(format!("Install lm-sensors: {}", e)) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("Fan speed: requires platform-specific sensor API".into()) }
}

fn power_info() -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("upower", &["-d"]) { Ok(o) => CallToolResult::text(o),
        Err(_) => {
            let cap = std::fs::read_to_string("/sys/class/power_supply/BAT0/capacity").unwrap_or_default();
            let status = std::fs::read_to_string("/sys/class/power_supply/BAT0/status").unwrap_or_default();
            CallToolResult::text(serde_json::json!({"capacity": cap.trim(), "status": status.trim()}).to_string())
        } } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("Power info: platform-specific".into()) }
}
