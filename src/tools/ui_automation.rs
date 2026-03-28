use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64, run_cmd};
use serde_json::Value;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition { name: "ui_window_list".into(), description: "List open windows".into(),
            input_schema: schema_object(vec![("filter", prop_string("Filter by title"))], vec![]) },
        ToolDefinition { name: "ui_window_focus".into(), description: "Focus/activate a window by title".into(),
            input_schema: schema_object(vec![("title", prop_string("Window title (substring match)"))], vec!["title"]) },
        ToolDefinition { name: "ui_window_close".into(), description: "Close a window by title".into(),
            input_schema: schema_object(vec![("title", prop_string("Window title"))], vec!["title"]) },
        ToolDefinition { name: "ui_window_minimize".into(), description: "Minimize a window".into(),
            input_schema: schema_object(vec![("title", prop_string("Window title"))], vec!["title"]) },
        ToolDefinition { name: "ui_window_maximize".into(), description: "Maximize a window".into(),
            input_schema: schema_object(vec![("title", prop_string("Window title"))], vec!["title"]) },
        ToolDefinition { name: "ui_window_restore".into(), description: "Restore a minimized window".into(),
            input_schema: schema_object(vec![("title", prop_string("Window title"))], vec!["title"]) },
        ToolDefinition { name: "ui_window_position".into(), description: "Get or set window position".into(),
            input_schema: schema_object(vec![
                ("title", prop_string("Window title")),
                ("x", prop_integer("X position")), ("y", prop_integer("Y position")),
                ("width", prop_integer("Width")), ("height", prop_integer("Height")),
            ], vec!["title"]) },
        ToolDefinition { name: "ui_window_screenshot".into(), description: "Capture a specific window".into(),
            input_schema: schema_object(vec![
                ("title", prop_string("Window title")),
                ("output", prop_string("Output file path")),
            ], vec!["title", "output"]) },
        ToolDefinition { name: "ui_mouse_position".into(), description: "Get current mouse position".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "ui_mouse_move".into(), description: "Move mouse to coordinates".into(),
            input_schema: schema_object(vec![
                ("x", prop_integer("X coordinate")), ("y", prop_integer("Y coordinate")),
                ("smooth", prop_boolean("Smooth movement")),
            ], vec!["x", "y"]) },
        ToolDefinition { name: "ui_mouse_click".into(), description: "Click mouse button".into(),
            input_schema: schema_object(vec![
                ("button", prop_string_enum("Button", &["left", "right", "middle"])),
                ("x", prop_integer("X (optional, use current pos)")),
                ("y", prop_integer("Y (optional)")),
                ("double", prop_boolean("Double click")),
            ], vec![]) },
        ToolDefinition { name: "ui_mouse_drag".into(), description: "Drag mouse from one point to another".into(),
            input_schema: schema_object(vec![
                ("from_x", prop_integer("Start X")), ("from_y", prop_integer("Start Y")),
                ("to_x", prop_integer("End X")), ("to_y", prop_integer("End Y")),
                ("button", prop_string_enum("Button", &["left", "right"])),
            ], vec!["from_x", "from_y", "to_x", "to_y"]) },
        ToolDefinition { name: "ui_mouse_scroll".into(), description: "Scroll mouse wheel".into(),
            input_schema: schema_object(vec![
                ("amount", prop_integer("Scroll amount (positive=up, negative=down)")),
                ("x", prop_integer("X position")), ("y", prop_integer("Y position")),
            ], vec!["amount"]) },
        ToolDefinition { name: "ui_keyboard_type".into(), description: "Type text via keyboard simulation".into(),
            input_schema: schema_object(vec![
                ("text", prop_string("Text to type")),
                ("delay_ms", prop_integer("Delay between keystrokes")),
            ], vec!["text"]) },
        ToolDefinition { name: "ui_keyboard_press".into(), description: "Press a key or key combination".into(),
            input_schema: schema_object(vec![
                ("key", prop_string("Key name (e.g., enter, tab, f5, ctrl+c, alt+f4)")),
            ], vec!["key"]) },
        ToolDefinition { name: "ui_send_keys".into(), description: "Send keystrokes to a specific window".into(),
            input_schema: schema_object(vec![
                ("title", prop_string("Window title")),
                ("keys", prop_string("Keys to send")),
            ], vec!["title", "keys"]) },
        ToolDefinition { name: "ui_get_foreground_window".into(), description: "Get the currently focused window".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "ui_color_picker".into(), description: "Get color at screen coordinates".into(),
            input_schema: schema_object(vec![
                ("x", prop_integer("X coordinate")), ("y", prop_integer("Y coordinate")),
            ], vec!["x", "y"]) },
        ToolDefinition { name: "ui_pixel_search".into(), description: "Find a color on screen".into(),
            input_schema: schema_object(vec![
                ("color", prop_string("Color hex (e.g., #FF0000)")),
                ("tolerance", prop_integer("Color tolerance 0-255")),
            ], vec!["color"]) },
        ToolDefinition { name: "ui_display_resolution".into(), description: "Get or set display resolution".into(),
            input_schema: schema_object(vec![
                ("width", prop_integer("Width (set mode)")),
                ("height", prop_integer("Height (set mode)")),
            ], vec![]) },
        ToolDefinition { name: "ui_display_brightness".into(), description: "Get or set display brightness".into(),
            input_schema: schema_object(vec![
                ("level", prop_integer("Brightness 0-100")),
            ], vec![]) },
        ToolDefinition { name: "ui_display_scaling".into(), description: "Get current DPI scaling".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "ui_notification".into(), description: "Show a desktop notification".into(),
            input_schema: schema_object(vec![
                ("title", prop_string("Notification title")),
                ("message", prop_string("Notification message")),
                ("timeout_secs", prop_integer("Display duration")),
            ], vec!["title", "message"]) },
        ToolDefinition { name: "ui_dialog_message".into(), description: "Show a message dialog box".into(),
            input_schema: schema_object(vec![
                ("title", prop_string("Dialog title")),
                ("message", prop_string("Message text")),
                ("dialog_type", prop_string_enum("Type", &["info", "warning", "error", "question"])),
            ], vec!["title", "message"]) },
        ToolDefinition { name: "ui_dialog_input".into(), description: "Show an input dialog".into(),
            input_schema: schema_object(vec![
                ("title", prop_string("Dialog title")),
                ("prompt", prop_string("Prompt text")),
                ("default", prop_string("Default value")),
            ], vec!["title", "prompt"]) },
        ToolDefinition { name: "ui_dialog_file".into(), description: "Show a file picker dialog".into(),
            input_schema: schema_object(vec![
                ("title", prop_string("Dialog title")),
                ("filter", prop_string("File filter")),
                ("save", prop_boolean("Save dialog (vs open)")),
            ], vec![]) },
        ToolDefinition { name: "ui_window_topmost".into(), description: "Set window always on top".into(),
            input_schema: schema_object(vec![
                ("title", prop_string("Window title")),
                ("topmost", prop_boolean("Enable always on top")),
            ], vec!["title"]) },
        ToolDefinition { name: "ui_window_opacity".into(), description: "Set window opacity/transparency".into(),
            input_schema: schema_object(vec![
                ("title", prop_string("Window title")),
                ("opacity", prop_number("Opacity 0.0-1.0")),
            ], vec!["title", "opacity"]) },
        ToolDefinition { name: "ui_window_title_set".into(), description: "Change a window's title".into(),
            input_schema: schema_object(vec![
                ("title", prop_string("Current window title")),
                ("new_title", prop_string("New title")),
            ], vec!["title", "new_title"]) },
        ToolDefinition { name: "ui_window_count".into(), description: "Count open windows".into(),
            input_schema: schema_object(vec![("filter", prop_string("Filter by title"))], vec![]) },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "ui_window_list" => Some(ui_window_list(args)),
        "ui_window_focus" | "ui_window_close" | "ui_window_minimize" | "ui_window_maximize" | "ui_window_restore" =>
            Some(ui_window_action(name, args)),
        "ui_window_position" => Some(ui_window_position(args)),
        "ui_window_screenshot" => Some(ui_window_screenshot(args)),
        "ui_mouse_position" => Some(ui_mouse_position(args)),
        "ui_mouse_move" => Some(ui_mouse_move(args)),
        "ui_mouse_click" => Some(ui_mouse_click(args)),
        "ui_mouse_drag" => Some(ui_mouse_drag(args)),
        "ui_mouse_scroll" => Some(ui_mouse_scroll(args)),
        "ui_keyboard_type" => Some(ui_keyboard_type(args)),
        "ui_keyboard_press" => Some(ui_keyboard_press(args)),
        "ui_send_keys" => Some(ui_send_keys(args)),
        "ui_get_foreground_window" => Some(ui_get_foreground(args)),
        "ui_color_picker" => Some(ui_color_picker(args)),
        "ui_pixel_search" => Some(ui_pixel_search(args)),
        "ui_display_resolution" => Some(ui_display_resolution(args)),
        "ui_display_brightness" => Some(ui_display_brightness(args)),
        "ui_display_scaling" => Some(ui_display_scaling(args)),
        "ui_notification" => Some(ui_notification(args)),
        "ui_dialog_message" => Some(ui_dialog_message(args)),
        "ui_dialog_input" => Some(ui_dialog_input(args)),
        "ui_dialog_file" => Some(ui_dialog_file(args)),
        "ui_window_topmost" => Some(ui_window_topmost(args)),
        "ui_window_opacity" => Some(ui_window_opacity(args)),
        "ui_window_title_set" => Some(ui_window_title_set(args)),
        "ui_window_count" => Some(ui_window_count(args)),
        _ => None,
    }
}

fn ui_window_list(args: &Value) -> CallToolResult {
    let filter = arg_str_opt(args, "filter");
    #[cfg(target_os = "linux")]
    {
        match run_cmd("wmctrl", &["-l"]) {
            Ok(o) => {
                let lines: Vec<&str> = if let Some(f) = filter {
                    o.lines().filter(|l| l.to_lowercase().contains(&f.to_lowercase())).collect()
                } else { o.lines().collect() };
                CallToolResult::text(lines.join("\n"))
            }
            Err(_) => match run_cmd("xdotool", &["search", "--name", filter.unwrap_or("")]) {
                Ok(o) => CallToolResult::text(o),
                Err(e) => CallToolResult::error(format!("Install wmctrl or xdotool: {}", e)),
            }
        }
    }
    #[cfg(target_os = "windows")]
    { match run_cmd("powershell", &["-Command", "Get-Process | Where-Object {$_.MainWindowTitle} | Select-Object Id,MainWindowTitle | Format-Table"]) {
        Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("UI automation not available".into()) }
}

fn ui_window_action(action: &str, args: &Value) -> CallToolResult {
    let title = match arg_str(args, "title") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    {
        let xdotool_action = match action {
            "ui_window_focus" => "windowactivate",
            "ui_window_close" => "windowclose",
            "ui_window_minimize" => "windowminimize",
            "ui_window_maximize" => "windowsize --sync 100% 100%",
            "ui_window_restore" => "windowactivate",
            _ => "windowactivate",
        };
        match run_cmd("xdotool", &["search", "--name", title, xdotool_action]) {
            Ok(o) => CallToolResult::text(format!("{} on '{}': {}", action, title, o.trim())),
            Err(e) => CallToolResult::error(e),
        }
    }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text(format!("{}: Requires platform-specific window management API", action)) }
}

fn ui_window_position(args: &Value) -> CallToolResult {
    let title = match arg_str(args, "title") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let x = arg_i64(args, "x");
    let y = arg_i64(args, "y");
    if x.is_some() && y.is_some() {
        let w = arg_i64(args, "width").unwrap_or(-1);
        let h = arg_i64(args, "height").unwrap_or(-1);
        #[cfg(target_os = "linux")]
        { match run_cmd("xdotool", &["search", "--name", title, "windowmove", &x.unwrap().to_string(), &y.unwrap().to_string()]) {
            Ok(_) => CallToolResult::text(format!("Moved '{}' to ({}, {})", title, x.unwrap(), y.unwrap())),
            Err(e) => CallToolResult::error(e) } }
        #[cfg(not(target_os = "linux"))]
        { CallToolResult::text("Window position requires platform API".into()) }
    } else {
        #[cfg(target_os = "linux")]
        { match run_cmd("xdotool", &["search", "--name", title, "getwindowgeometry"]) {
            Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
        #[cfg(not(target_os = "linux"))]
        { CallToolResult::text("Window position requires platform API".into()) }
    }
}

fn ui_window_screenshot(args: &Value) -> CallToolResult {
    let title = match arg_str(args, "title") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let output = match arg_str(args, "output") { Ok(o) => o, Err(e) => return CallToolResult::error(e) };
    CallToolResult::text(serde_json::json!({
        "note": "Window screenshot requires platform-specific capture API",
        "alternative_linux": format!("xdotool search --name '{}' | xargs -I {{}} import -window {{}} {}", title, output),
    }).to_string())
}

fn ui_mouse_position(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("xdotool", &["getmouselocation"]) { Ok(o) => CallToolResult::text(o.trim().into()), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("Mouse position requires platform API (GetCursorPos on Windows)".into()) }
}

fn ui_mouse_move(args: &Value) -> CallToolResult {
    let x = match arg_i64(args, "x") { Some(v) => v, None => return CallToolResult::error("Missing x".into()) };
    let y = match arg_i64(args, "y") { Some(v) => v, None => return CallToolResult::error("Missing y".into()) };
    #[cfg(target_os = "linux")]
    { match run_cmd("xdotool", &["mousemove", &x.to_string(), &y.to_string()]) {
        Ok(_) => CallToolResult::text(format!("Mouse moved to ({}, {})", x, y)), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text(format!("Move mouse to ({}, {}): requires platform API", x, y)) }
}

fn ui_mouse_click(args: &Value) -> CallToolResult {
    let button = arg_str_opt(args, "button").unwrap_or("left");
    let dbl = arg_bool(args, "double", false);
    let btn = match button { "right" => "3", "middle" => "2", _ => "1" };
    #[cfg(target_os = "linux")]
    {
        let mut cmd_args = vec!["click"];
        if dbl { cmd_args.push("--repeat"); cmd_args.push("2"); }
        cmd_args.push(btn);
        match run_cmd("xdotool", &cmd_args) {
            Ok(_) => CallToolResult::text(format!("{} click{}", button, if dbl { " (double)" } else { "" })),
            Err(e) => CallToolResult::error(e),
        }
    }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text(format!("Mouse click: requires platform API")) }
}

fn ui_mouse_drag(args: &Value) -> CallToolResult {
    CallToolResult::text("Mouse drag: requires platform-specific input simulation API".into())
}

fn ui_mouse_scroll(args: &Value) -> CallToolResult {
    let amount = match arg_i64(args, "amount") { Some(a) => a, None => return CallToolResult::error("Missing amount".into()) };
    #[cfg(target_os = "linux")]
    {
        let btn = if amount > 0 { "4" } else { "5" };
        let count = amount.unsigned_abs().to_string();
        match run_cmd("xdotool", &["click", "--repeat", &count, btn]) {
            Ok(_) => CallToolResult::text(format!("Scrolled {}", amount)), Err(e) => CallToolResult::error(e) }
    }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("Mouse scroll: requires platform API".into()) }
}

fn ui_keyboard_type(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let delay = arg_i64(args, "delay_ms").unwrap_or(12).to_string();
    #[cfg(target_os = "linux")]
    { match run_cmd("xdotool", &["type", "--delay", &delay, text]) {
        Ok(_) => CallToolResult::text(format!("Typed: {}", text)), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text(format!("Keyboard type '{}': requires platform API", text)) }
}

fn ui_keyboard_press(args: &Value) -> CallToolResult {
    let key = match arg_str(args, "key") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("xdotool", &["key", key]) {
        Ok(_) => CallToolResult::text(format!("Pressed: {}", key)), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text(format!("Key press '{}': requires platform API", key)) }
}

fn ui_send_keys(args: &Value) -> CallToolResult {
    let title = match arg_str(args, "title") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let keys = match arg_str(args, "keys") { Ok(k) => k, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("xdotool", &["search", "--name", title, "key", keys]) {
        Ok(_) => CallToolResult::text(format!("Sent '{}' to '{}'", keys, title)), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text(format!("Send keys to '{}': requires platform API", title)) }
}

fn ui_get_foreground(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("xdotool", &["getactivewindow", "getwindowname"]) {
        Ok(o) => CallToolResult::text(serde_json::json!({"title": o.trim()}).to_string()), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("Foreground window: requires platform API (GetForegroundWindow on Windows)".into()) }
}

fn ui_color_picker(args: &Value) -> CallToolResult {
    CallToolResult::text("Color picker: requires screen capture API. Use screenshot + image analysis.".into())
}

fn ui_pixel_search(args: &Value) -> CallToolResult {
    CallToolResult::text("Pixel search: requires screen capture API. Use screenshot + image analysis.".into())
}

fn ui_display_resolution(args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("xrandr", &["--current"]) { Ok(o) => {
        let current: Vec<&str> = o.lines().filter(|l| l.contains('*')).collect();
        CallToolResult::text(current.join("\n"))
    } Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("Resolution: requires platform display API".into()) }
}

fn ui_display_brightness(args: &Value) -> CallToolResult {
    let level = arg_i64(args, "level");
    #[cfg(target_os = "linux")]
    {
        if let Some(l) = level {
            match run_cmd("brightnessctl", &["set", &format!("{}%", l)]) {
                Ok(_) => CallToolResult::text(format!("Brightness set to {}%", l)),
                Err(e) => CallToolResult::error(e),
            }
        } else {
            match run_cmd("brightnessctl", &["get"]) {
                Ok(o) => CallToolResult::text(o.trim().into()),
                Err(e) => CallToolResult::error(e),
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("Brightness: requires platform API".into()) }
}

fn ui_display_scaling(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("xrandr", &["--query"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("DPI scaling: requires platform API".into()) }
}

fn ui_notification(args: &Value) -> CallToolResult {
    let title = match arg_str(args, "title") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let message = match arg_str(args, "message") { Ok(m) => m, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("notify-send", &[title, message]) {
        Ok(_) => CallToolResult::text("Notification sent".into()), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("powershell", &["-Command", &format!(
        "[System.Reflection.Assembly]::LoadWithPartialName('System.Windows.Forms'); $n = New-Object System.Windows.Forms.NotifyIcon; $n.Icon = [System.Drawing.SystemIcons]::Information; $n.Visible = $true; $n.ShowBalloonTip(5000, '{}', '{}', 'Info')",
        title.replace('\'', "''"), message.replace('\'', "''")
    )]) { Ok(_) => CallToolResult::text("Notification sent".into()), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Notifications not supported".into()) }
}

fn ui_dialog_message(args: &Value) -> CallToolResult {
    let title = match arg_str(args, "title") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let message = match arg_str(args, "message") { Ok(m) => m, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("zenity", &["--info", "--title", title, "--text", message]) {
        Ok(_) => CallToolResult::text("Dialog shown".into()), Err(e) => CallToolResult::error(format!("Install zenity: {}", e)) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("Message dialog: requires platform API".into()) }
}

fn ui_dialog_input(args: &Value) -> CallToolResult {
    let title = match arg_str(args, "title") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let prompt = match arg_str(args, "prompt") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    #[cfg(target_os = "linux")]
    { match run_cmd("zenity", &["--entry", "--title", title, "--text", prompt]) {
        Ok(o) => CallToolResult::text(serde_json::json!({"input": o.trim()}).to_string()), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("Input dialog: requires platform API".into()) }
}

fn ui_dialog_file(args: &Value) -> CallToolResult {
    let save = arg_bool(args, "save", false);
    #[cfg(target_os = "linux")]
    {
        let mode = if save { "--file-selection --save" } else { "--file-selection" };
        match run_cmd("zenity", &["--file-selection"]) {
            Ok(o) => CallToolResult::text(serde_json::json!({"selected": o.trim()}).to_string()),
            Err(e) => CallToolResult::error(e),
        }
    }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("File dialog: requires platform API".into()) }
}

fn ui_window_topmost(args: &Value) -> CallToolResult {
    let title = match arg_str(args, "title") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    CallToolResult::text(format!("Window topmost for '{}': requires platform API (SetWindowPos on Windows)", title))
}

fn ui_window_opacity(args: &Value) -> CallToolResult {
    let title = match arg_str(args, "title") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    CallToolResult::text(format!("Window opacity for '{}': requires platform API (SetLayeredWindowAttributes on Windows)", title))
}

fn ui_window_title_set(args: &Value) -> CallToolResult {
    let title = match arg_str(args, "title") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let new_title = match arg_str(args, "new_title") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
    CallToolResult::text(format!("Set window title '{}' -> '{}': requires platform API", title, new_title))
}

fn ui_window_count(args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("wmctrl", &["-l"]) {
        Ok(o) => CallToolResult::text(serde_json::json!({"count": o.lines().count()}).to_string()),
        Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "linux"))]
    { CallToolResult::text("Window count: requires platform API".into()) }
}
