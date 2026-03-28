use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64, run_cmd};
use serde_json::Value;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition { name: "git_status".into(), description: "Get git repository status".into(),
            input_schema: schema_object(vec![("path", prop_string("Repository path"))], vec![]) },
        ToolDefinition { name: "git_log".into(), description: "Get git commit log".into(),
            input_schema: schema_object(vec![("path", prop_string("Repository path")), ("limit", prop_integer("Max commits")),
                ("author", prop_string("Filter by author")), ("since", prop_string("Since date")),
                ("grep", prop_string("Search commit messages")), ("oneline", prop_boolean("One-line format"))], vec![]) },
        ToolDefinition { name: "git_diff".into(), description: "Show git diff".into(),
            input_schema: schema_object(vec![("path", prop_string("Repository path")), ("staged", prop_boolean("Show staged changes")),
                ("commit1", prop_string("First commit")), ("commit2", prop_string("Second commit"))], vec![]) },
        ToolDefinition { name: "git_commit".into(), description: "Create a git commit".into(),
            input_schema: schema_object(vec![("path", prop_string("Repository path")), ("message", prop_string("Commit message")),
                ("all", prop_boolean("Stage all changes"))], vec!["message"]) },
        ToolDefinition { name: "git_add".into(), description: "Stage files".into(),
            input_schema: schema_object(vec![("path", prop_string("Repository path")),
                ("files", prop_array("Files to stage", prop_string_item())), ("all", prop_boolean("Stage all"))], vec![]) },
        ToolDefinition { name: "git_push".into(), description: "Push commits".into(),
            input_schema: schema_object(vec![("path", prop_string("Repository path")), ("remote", prop_string("Remote name")),
                ("branch", prop_string("Branch name")), ("force", prop_boolean("Force push"))], vec![]) },
        ToolDefinition { name: "git_pull".into(), description: "Pull changes".into(),
            input_schema: schema_object(vec![("path", prop_string("Repository path")), ("remote", prop_string("Remote")),
                ("branch", prop_string("Branch"))], vec![]) },
        ToolDefinition { name: "git_clone".into(), description: "Clone a repository".into(),
            input_schema: schema_object(vec![("url", prop_string("Repository URL")), ("path", prop_string("Target directory")),
                ("branch", prop_string("Branch")), ("depth", prop_integer("Shallow clone depth"))], vec!["url"]) },
        ToolDefinition { name: "git_branch_list".into(), description: "List branches".into(),
            input_schema: schema_object(vec![("path", prop_string("Repository path")), ("all", prop_boolean("Include remote branches"))], vec![]) },
        ToolDefinition { name: "git_branch_create".into(), description: "Create a branch".into(),
            input_schema: schema_object(vec![("path", prop_string("Repository path")), ("name", prop_string("Branch name")),
                ("checkout", prop_boolean("Switch to new branch"))], vec!["name"]) },
        ToolDefinition { name: "git_branch_delete".into(), description: "Delete a branch".into(),
            input_schema: schema_object(vec![("path", prop_string("Repository path")), ("name", prop_string("Branch name")),
                ("force", prop_boolean("Force delete"))], vec!["name"]) },
        ToolDefinition { name: "git_checkout".into(), description: "Checkout branch or commit".into(),
            input_schema: schema_object(vec![("path", prop_string("Repository path")), ("target", prop_string("Branch/commit/tag"))], vec!["target"]) },
        ToolDefinition { name: "git_merge".into(), description: "Merge a branch".into(),
            input_schema: schema_object(vec![("path", prop_string("Repository path")), ("branch", prop_string("Branch to merge"))], vec!["branch"]) },
        ToolDefinition { name: "git_stash".into(), description: "Stash operations".into(),
            input_schema: schema_object(vec![("path", prop_string("Repository path")),
                ("action", prop_string_enum("Action", &["push", "pop", "list", "apply", "drop", "clear"]))], vec![]) },
        ToolDefinition { name: "git_tag".into(), description: "Tag operations".into(),
            input_schema: schema_object(vec![("path", prop_string("Repository path")),
                ("action", prop_string_enum("Action", &["list", "create", "delete"])),
                ("name", prop_string("Tag name")), ("message", prop_string("Tag message"))], vec![]) },
        ToolDefinition { name: "git_remote".into(), description: "Remote operations".into(),
            input_schema: schema_object(vec![("path", prop_string("Repository path")),
                ("action", prop_string_enum("Action", &["list", "add", "remove", "get-url"])),
                ("name", prop_string("Remote name")), ("url", prop_string("Remote URL"))], vec![]) },
        ToolDefinition { name: "git_reset".into(), description: "Reset to a commit".into(),
            input_schema: schema_object(vec![("path", prop_string("Repository path")), ("commit", prop_string("Commit hash")),
                ("mode", prop_string_enum("Mode", &["soft", "mixed", "hard"]))], vec![]) },
        ToolDefinition { name: "git_blame".into(), description: "Show file blame/annotate".into(),
            input_schema: schema_object(vec![("path", prop_string("Repository path")), ("file", prop_string("File path"))], vec!["file"]) },
        ToolDefinition { name: "git_show".into(), description: "Show commit details".into(),
            input_schema: schema_object(vec![("path", prop_string("Repository path")), ("commit", prop_string("Commit hash"))], vec!["commit"]) },
        ToolDefinition { name: "git_init".into(), description: "Initialize a new git repository".into(),
            input_schema: schema_object(vec![("path", prop_string("Directory path"))], vec![]) },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "git_status" | "git_log" | "git_diff" | "git_commit" | "git_add" | "git_push" | "git_pull" |
        "git_clone" | "git_branch_list" | "git_branch_create" | "git_branch_delete" | "git_checkout" |
        "git_merge" | "git_stash" | "git_tag" | "git_remote" | "git_reset" | "git_blame" | "git_show" | "git_init"
            => Some(git_dispatch(name, args)),
        _ => None,
    }
}

fn git_in_dir(path: Option<&str>, git_args: &[&str]) -> Result<String, String> {
    let mut args = Vec::new();
    if let Some(p) = path {
        args.extend(&["-C", p]);
    }
    args.extend(git_args);
    run_cmd("git", &args)
}

fn git_dispatch(name: &str, args: &Value) -> CallToolResult {
    let path = arg_str_opt(args, "path");
    match name {
        "git_status" => match git_in_dir(path, &["status", "--porcelain=v2", "--branch"]) {
            Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) },
        "git_log" => {
            let limit = arg_i64(args, "limit").unwrap_or(20).to_string();
            let oneline = arg_bool(args, "oneline", true);
            let mut git_args = vec!["log", "-n", &limit];
            let fmt;
            if oneline { fmt = "--oneline".to_string(); git_args.push(&fmt); }
            if let Some(author) = arg_str_opt(args, "author") { let a = format!("--author={}", author); git_args.push(Box::leak(a.into_boxed_str())); }
            match git_in_dir(path, &git_args) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
        }
        "git_diff" => {
            let staged = arg_bool(args, "staged", false);
            let mut git_args = vec!["diff"];
            if staged { git_args.push("--staged"); }
            if let Some(c1) = arg_str_opt(args, "commit1") { git_args.push(c1); }
            if let Some(c2) = arg_str_opt(args, "commit2") { git_args.push(c2); }
            match git_in_dir(path, &git_args) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
        }
        "git_commit" => {
            let msg = match arg_str(args, "message") { Ok(m) => m, Err(e) => return CallToolResult::error(e) };
            if arg_bool(args, "all", false) { let _ = git_in_dir(path, &["add", "-A"]); }
            match git_in_dir(path, &["commit", "-m", msg]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
        }
        "git_add" => {
            if arg_bool(args, "all", false) {
                match git_in_dir(path, &["add", "-A"]) { Ok(o) => CallToolResult::text("Staged all changes".into()), Err(e) => CallToolResult::error(e) }
            } else if let Some(files) = args.get("files").and_then(|v| v.as_array()) {
                for f in files { if let Some(file) = f.as_str() { let _ = git_in_dir(path, &["add", file]); } }
                CallToolResult::text("Files staged".into())
            } else { match git_in_dir(path, &["add", "-A"]) { Ok(_) => CallToolResult::text("Staged all".into()), Err(e) => CallToolResult::error(e) } }
        }
        "git_push" => {
            let remote = arg_str_opt(args, "remote").unwrap_or("origin");
            let mut git_args = vec!["push", remote];
            if let Some(branch) = arg_str_opt(args, "branch") { git_args.push(branch); }
            if arg_bool(args, "force", false) { git_args.push("--force"); }
            match git_in_dir(path, &git_args) { Ok(o) => CallToolResult::text(format!("Pushed: {}", o.trim())), Err(e) => CallToolResult::error(e) }
        }
        "git_pull" => {
            let remote = arg_str_opt(args, "remote").unwrap_or("origin");
            let mut git_args = vec!["pull", remote];
            if let Some(branch) = arg_str_opt(args, "branch") { git_args.push(branch); }
            match git_in_dir(path, &git_args) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
        }
        "git_clone" => {
            let url = match arg_str(args, "url") { Ok(u) => u, Err(e) => return CallToolResult::error(e) };
            let target = arg_str_opt(args, "path");
            let mut git_args = vec!["clone", url];
            if let Some(t) = target { git_args.push(t); }
            if let Some(b) = arg_str_opt(args, "branch") { git_args.extend(&["-b", b]); }
            match run_cmd("git", &git_args) { Ok(o) => CallToolResult::text(format!("Cloned: {}", o.trim())), Err(e) => CallToolResult::error(e) }
        }
        "git_branch_list" => {
            let mut git_args = vec!["branch"];
            if arg_bool(args, "all", false) { git_args.push("-a"); }
            match git_in_dir(path, &git_args) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
        }
        "git_branch_create" => {
            let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
            if arg_bool(args, "checkout", true) {
                match git_in_dir(path, &["checkout", "-b", name]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
            } else {
                match git_in_dir(path, &["branch", name]) { Ok(o) => CallToolResult::text(format!("Created branch {}", name)), Err(e) => CallToolResult::error(e) }
            }
        }
        "git_branch_delete" => {
            let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
            let flag = if arg_bool(args, "force", false) { "-D" } else { "-d" };
            match git_in_dir(path, &["branch", flag, name]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
        }
        "git_checkout" => {
            let target = match arg_str(args, "target") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
            match git_in_dir(path, &["checkout", target]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
        }
        "git_merge" => {
            let branch = match arg_str(args, "branch") { Ok(b) => b, Err(e) => return CallToolResult::error(e) };
            match git_in_dir(path, &["merge", branch]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
        }
        "git_stash" => {
            let action = arg_str_opt(args, "action").unwrap_or("push");
            match git_in_dir(path, &["stash", action]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
        }
        "git_tag" => {
            let action = arg_str_opt(args, "action").unwrap_or("list");
            match action {
                "list" => match git_in_dir(path, &["tag", "-l"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) },
                "create" => { let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
                    match git_in_dir(path, &["tag", name]) { Ok(o) => CallToolResult::text(format!("Created tag {}", name)), Err(e) => CallToolResult::error(e) } },
                "delete" => { let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
                    match git_in_dir(path, &["tag", "-d", name]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } },
                _ => CallToolResult::error(format!("Unknown action: {}", action)),
            }
        }
        "git_remote" => {
            let action = arg_str_opt(args, "action").unwrap_or("list");
            match action {
                "list" => match git_in_dir(path, &["remote", "-v"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) },
                "add" => { let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
                    let url = match arg_str(args, "url") { Ok(u) => u, Err(e) => return CallToolResult::error(e) };
                    match git_in_dir(path, &["remote", "add", name, url]) { Ok(_) => CallToolResult::text(format!("Added remote {} -> {}", name, url)), Err(e) => CallToolResult::error(e) } },
                "remove" => { let name = match arg_str(args, "name") { Ok(n) => n, Err(e) => return CallToolResult::error(e) };
                    match git_in_dir(path, &["remote", "remove", name]) { Ok(_) => CallToolResult::text(format!("Removed remote {}", name)), Err(e) => CallToolResult::error(e) } },
                _ => match git_in_dir(path, &["remote", "-v"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) },
            }
        }
        "git_reset" => {
            let mode = arg_str_opt(args, "mode").unwrap_or("mixed");
            let flag = match mode { "soft" => "--soft", "hard" => "--hard", _ => "--mixed" };
            let commit = arg_str_opt(args, "commit").unwrap_or("HEAD");
            match git_in_dir(path, &["reset", flag, commit]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
        }
        "git_blame" => {
            let file = match arg_str(args, "file") { Ok(f) => f, Err(e) => return CallToolResult::error(e) };
            match git_in_dir(path, &["blame", file]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
        }
        "git_show" => {
            let commit = match arg_str(args, "commit") { Ok(c) => c, Err(e) => return CallToolResult::error(e) };
            match git_in_dir(path, &["show", commit, "--stat"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
        }
        "git_init" => {
            let dir = arg_str_opt(args, "path").unwrap_or(".");
            match run_cmd("git", &["init", dir]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) }
        }
        _ => CallToolResult::error(format!("Unknown git command: {}", name)),
    }
}
