use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, run_cmd};
use serde_json::Value;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition { name: "pkg_install".into(), description: "Install a package using system package manager".into(),
            input_schema: schema_object(vec![("name", prop_string("Package name")),
                ("manager", prop_string_enum("Package manager", &["auto", "apt", "yum", "dnf", "pacman", "brew", "winget", "choco", "scoop", "npm", "pip", "cargo"]))], vec!["name"]) },
        ToolDefinition { name: "pkg_uninstall".into(), description: "Uninstall a package".into(),
            input_schema: schema_object(vec![("name", prop_string("Package name")),
                ("manager", prop_string_enum("Package manager", &["auto", "apt", "yum", "dnf", "pacman", "brew", "winget", "choco", "scoop", "npm", "pip", "cargo"]))], vec!["name"]) },
        ToolDefinition { name: "pkg_search".into(), description: "Search for packages".into(),
            input_schema: schema_object(vec![("query", prop_string("Search query")),
                ("manager", prop_string_enum("Package manager", &["auto", "apt", "yum", "dnf", "pacman", "brew", "winget", "choco", "npm", "pip", "cargo"]))], vec!["query"]) },
        ToolDefinition { name: "pkg_list".into(), description: "List installed packages".into(),
            input_schema: schema_object(vec![
                ("manager", prop_string_enum("Package manager", &["auto", "apt", "yum", "dnf", "pacman", "brew", "winget", "choco", "npm", "pip", "cargo"])),
                ("filter", prop_string("Filter by name"))], vec![]) },
        ToolDefinition { name: "pkg_update".into(), description: "Update a package or all packages".into(),
            input_schema: schema_object(vec![("name", prop_string("Package name (empty for all)")),
                ("manager", prop_string_enum("Package manager", &["auto", "apt", "yum", "dnf", "pacman", "brew", "winget", "choco", "npm", "pip", "cargo"]))], vec![]) },
        ToolDefinition { name: "pkg_info".into(), description: "Get package info/details".into(),
            input_schema: schema_object(vec![("name", prop_string("Package name")),
                ("manager", prop_string_enum("Package manager", &["auto", "apt", "yum", "dnf", "pacman", "brew", "npm", "pip", "cargo"]))], vec!["name"]) },
        ToolDefinition { name: "npm_run".into(), description: "Run an npm script".into(),
            input_schema: schema_object(vec![("script", prop_string("Script name")), ("path", prop_string("Project directory"))], vec!["script"]) },
        ToolDefinition { name: "npm_init".into(), description: "Initialize a new npm project".into(),
            input_schema: schema_object(vec![("path", prop_string("Directory"))], vec![]) },
        ToolDefinition { name: "pip_freeze".into(), description: "List pip packages in requirements format".into(),
            input_schema: schema_object(vec![], vec![]) },
        ToolDefinition { name: "cargo_build".into(), description: "Build a Rust project".into(),
            input_schema: schema_object(vec![("path", prop_string("Project directory")), ("release", prop_boolean("Release build"))], vec![]) },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "pkg_install" => Some(pkg_action("install", args)),
        "pkg_uninstall" => Some(pkg_action("uninstall", args)),
        "pkg_search" => Some(pkg_action("search", args)),
        "pkg_list" => Some(pkg_action("list", args)),
        "pkg_update" => Some(pkg_action("update", args)),
        "pkg_info" => Some(pkg_action("info", args)),
        "npm_run" => Some(npm_run(args)),
        "npm_init" => Some(npm_init(args)),
        "pip_freeze" => Some(pip_freeze(args)),
        "cargo_build" => Some(cargo_build(args)),
        _ => None,
    }
}

fn detect_manager() -> &'static str {
    if run_cmd("apt", &["--version"]).is_ok() { return "apt"; }
    if run_cmd("dnf", &["--version"]).is_ok() { return "dnf"; }
    if run_cmd("yum", &["--version"]).is_ok() { return "yum"; }
    if run_cmd("pacman", &["--version"]).is_ok() { return "pacman"; }
    if run_cmd("brew", &["--version"]).is_ok() { return "brew"; }
    if run_cmd("winget", &["--version"]).is_ok() { return "winget"; }
    if run_cmd("choco", &["--version"]).is_ok() { return "choco"; }
    "unknown"
}

fn pkg_action(action: &str, args: &Value) -> CallToolResult {
    let manager = arg_str_opt(args, "manager").unwrap_or("auto");
    let mgr = if manager == "auto" { detect_manager() } else { manager };
    let name = arg_str_opt(args, "name").or_else(|| arg_str_opt(args, "query"));
    let filter = arg_str_opt(args, "filter");

    match (mgr, action) {
        ("apt", "install") => run_result("apt-get", &["install", "-y", name.unwrap_or("")]),
        ("apt", "uninstall") => run_result("apt-get", &["remove", "-y", name.unwrap_or("")]),
        ("apt", "search") => run_result("apt-cache", &["search", name.unwrap_or("")]),
        ("apt", "list") => run_result("dpkg", &["-l"]),
        ("apt", "update") => { let _ = run_cmd("apt-get", &["update"]); if let Some(n) = name { run_result("apt-get", &["upgrade", "-y", n]) } else { run_result("apt-get", &["upgrade", "-y"]) } },
        ("apt", "info") => run_result("apt-cache", &["show", name.unwrap_or("")]),

        ("dnf", "install") | ("yum", "install") => run_result(mgr, &["install", "-y", name.unwrap_or("")]),
        ("dnf", "uninstall") | ("yum", "uninstall") => run_result(mgr, &["remove", "-y", name.unwrap_or("")]),
        ("dnf", "search") | ("yum", "search") => run_result(mgr, &["search", name.unwrap_or("")]),
        ("dnf", "list") | ("yum", "list") => run_result(mgr, &["list", "installed"]),
        ("dnf", "update") | ("yum", "update") => run_result(mgr, &["update", "-y"]),
        ("dnf", "info") | ("yum", "info") => run_result(mgr, &["info", name.unwrap_or("")]),

        ("pacman", "install") => run_result("pacman", &["-S", "--noconfirm", name.unwrap_or("")]),
        ("pacman", "uninstall") => run_result("pacman", &["-R", "--noconfirm", name.unwrap_or("")]),
        ("pacman", "search") => run_result("pacman", &["-Ss", name.unwrap_or("")]),
        ("pacman", "list") => run_result("pacman", &["-Q"]),
        ("pacman", "update") => run_result("pacman", &["-Syu", "--noconfirm"]),
        ("pacman", "info") => run_result("pacman", &["-Qi", name.unwrap_or("")]),

        ("brew", "install") => run_result("brew", &["install", name.unwrap_or("")]),
        ("brew", "uninstall") => run_result("brew", &["uninstall", name.unwrap_or("")]),
        ("brew", "search") => run_result("brew", &["search", name.unwrap_or("")]),
        ("brew", "list") => run_result("brew", &["list"]),
        ("brew", "update") => { let _ = run_cmd("brew", &["update"]); run_result("brew", &["upgrade"]) },
        ("brew", "info") => run_result("brew", &["info", name.unwrap_or("")]),

        ("winget", "install") => run_result("winget", &["install", "--accept-package-agreements", name.unwrap_or("")]),
        ("winget", "uninstall") => run_result("winget", &["uninstall", name.unwrap_or("")]),
        ("winget", "search") => run_result("winget", &["search", name.unwrap_or("")]),
        ("winget", "list") => run_result("winget", &["list"]),
        ("winget", "update") => run_result("winget", &["upgrade", "--all"]),

        ("choco", "install") => run_result("choco", &["install", "-y", name.unwrap_or("")]),
        ("choco", "uninstall") => run_result("choco", &["uninstall", "-y", name.unwrap_or("")]),
        ("choco", "search") => run_result("choco", &["search", name.unwrap_or("")]),
        ("choco", "list") => run_result("choco", &["list"]),
        ("choco", "update") => run_result("choco", &["upgrade", "-y", "all"]),

        ("npm", "install") => run_result("npm", &["install", name.unwrap_or("")]),
        ("npm", "uninstall") => run_result("npm", &["uninstall", name.unwrap_or("")]),
        ("npm", "search") => run_result("npm", &["search", name.unwrap_or("")]),
        ("npm", "list") => run_result("npm", &["list", "--depth=0"]),
        ("npm", "update") => run_result("npm", &["update"]),

        ("pip", "install") => run_result("pip", &["install", name.unwrap_or("")]),
        ("pip", "uninstall") => run_result("pip", &["uninstall", "-y", name.unwrap_or("")]),
        ("pip", "search") => CallToolResult::text("pip search is deprecated. Use https://pypi.org/search".into()),
        ("pip", "list") => run_result("pip", &["list"]),
        ("pip", "update") => run_result("pip", &["install", "--upgrade", name.unwrap_or("pip")]),
        ("pip", "info") => run_result("pip", &["show", name.unwrap_or("")]),

        ("cargo", "install") => run_result("cargo", &["install", name.unwrap_or("")]),
        ("cargo", "uninstall") => run_result("cargo", &["uninstall", name.unwrap_or("")]),
        ("cargo", "search") => run_result("cargo", &["search", name.unwrap_or("")]),
        ("cargo", "list") => run_result("cargo", &["install", "--list"]),

        _ => CallToolResult::error(format!("Unsupported: {} {}", mgr, action)),
    }
}

fn run_result(cmd: &str, args: &[&str]) -> CallToolResult {
    match run_cmd(cmd, args) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
}

fn npm_run(args: &Value) -> CallToolResult {
    let script = match arg_str(args, "script") { Ok(s) => s, Err(e) => return CallToolResult::error(e) };
    let path = arg_str_opt(args, "path");
    if let Some(p) = path {
        match run_cmd("bash", &["-c", &format!("cd {} && npm run {}", p, script)]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
    } else {
        match run_cmd("npm", &["run", script]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
    }
}

fn npm_init(args: &Value) -> CallToolResult {
    let path = arg_str_opt(args, "path").unwrap_or(".");
    match run_cmd("bash", &["-c", &format!("cd {} && npm init -y", path)]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
}

fn pip_freeze(_args: &Value) -> CallToolResult {
    match run_cmd("pip", &["freeze"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
}

fn cargo_build(args: &Value) -> CallToolResult {
    let path = arg_str_opt(args, "path");
    let release = arg_bool(args, "release", false);
    let mut cmd_args = vec!["build"];
    if release { cmd_args.push("--release"); }
    if let Some(p) = path {
        match run_cmd("bash", &["-c", &format!("cd {} && cargo {}", p, cmd_args.join(" "))]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
    } else {
        match run_cmd("cargo", &cmd_args) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
    }
}
