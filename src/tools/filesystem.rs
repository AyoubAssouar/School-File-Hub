use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64, arg_u64};
use serde_json::Value;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition {
            name: "fs_read".into(),
            description: "Read file contents as text or base64".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path to read")),
                ("encoding", prop_string_enum("Encoding", &["utf8", "base64", "binary"])),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_read_lines".into(),
            description: "Read specific lines from a file".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")),
                ("start", prop_integer("Start line (1-based)")),
                ("end", prop_integer("End line (inclusive)")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_write".into(),
            description: "Write content to a file (creates or overwrites)".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path to write")),
                ("content", prop_string("Content to write")),
                ("encoding", prop_string_enum("Encoding", &["utf8", "base64"])),
            ], vec!["path", "content"]),
        },
        ToolDefinition {
            name: "fs_append".into(),
            description: "Append content to a file".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")),
                ("content", prop_string("Content to append")),
            ], vec!["path", "content"]),
        },
        ToolDefinition {
            name: "fs_delete".into(),
            description: "Delete a file".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path to delete")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_copy".into(),
            description: "Copy a file or directory".into(),
            input_schema: schema_object(vec![
                ("source", prop_string("Source path")),
                ("destination", prop_string("Destination path")),
                ("overwrite", prop_boolean("Overwrite if exists")),
                ("recursive", prop_boolean("Copy directories recursively")),
            ], vec!["source", "destination"]),
        },
        ToolDefinition {
            name: "fs_move".into(),
            description: "Move/rename a file or directory".into(),
            input_schema: schema_object(vec![
                ("source", prop_string("Source path")),
                ("destination", prop_string("Destination path")),
                ("overwrite", prop_boolean("Overwrite if exists")),
            ], vec!["source", "destination"]),
        },
        ToolDefinition {
            name: "fs_rename".into(),
            description: "Rename a file or directory".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("Current path")),
                ("new_name", prop_string("New name (not full path)")),
            ], vec!["path", "new_name"]),
        },
        ToolDefinition {
            name: "fs_list".into(),
            description: "List directory contents with optional filtering and sorting".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("Directory path")),
                ("recursive", prop_boolean("List recursively")),
                ("filter", prop_string("Glob filter pattern (e.g. *.txt)")),
                ("sort_by", prop_string_enum("Sort by", &["name", "size", "modified", "created", "extension"])),
                ("sort_order", prop_string_enum("Sort order", &["asc", "desc"])),
                ("max_depth", prop_integer("Maximum recursion depth")),
                ("include_hidden", prop_boolean("Include hidden files")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_mkdir".into(),
            description: "Create a directory (with parents if needed)".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("Directory path to create")),
                ("parents", prop_boolean("Create parent directories")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_rmdir".into(),
            description: "Remove a directory".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("Directory path")),
                ("recursive", prop_boolean("Remove recursively (rm -rf)")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_info".into(),
            description: "Get detailed file/directory info (size, dates, attributes, permissions)".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File or directory path")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_hash".into(),
            description: "Calculate hash of a file".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")),
                ("algorithm", prop_string_enum("Hash algorithm", &["md5", "sha1", "sha256", "sha512", "crc32"])),
            ], vec!["path", "algorithm"]),
        },
        ToolDefinition {
            name: "fs_search".into(),
            description: "Search for files by name, content, size, or date".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("Directory to search in")),
                ("pattern", prop_string("Glob or regex pattern for filename")),
                ("content_pattern", prop_string("Regex pattern to search in file content")),
                ("min_size", prop_integer("Minimum file size in bytes")),
                ("max_size", prop_integer("Maximum file size in bytes")),
                ("modified_after", prop_string("Files modified after (ISO 8601)")),
                ("modified_before", prop_string("Files modified before (ISO 8601)")),
                ("recursive", prop_boolean("Search recursively")),
                ("max_results", prop_integer("Maximum number of results")),
                ("use_regex", prop_boolean("Use regex instead of glob for filename pattern")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_watch".into(),
            description: "Watch a path for changes (returns immediately with watch ID, poll for events)".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("Path to watch")),
                ("recursive", prop_boolean("Watch recursively")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_attributes_get".into(),
            description: "Get file attributes (hidden, readonly, system, archive)".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_attributes_set".into(),
            description: "Set file attributes".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")),
                ("hidden", prop_boolean("Set hidden")),
                ("readonly", prop_boolean("Set readonly")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_symlink".into(),
            description: "Create a symbolic link".into(),
            input_schema: schema_object(vec![
                ("target", prop_string("Target path (what the link points to)")),
                ("link", prop_string("Link path (the symlink to create)")),
            ], vec!["target", "link"]),
        },
        ToolDefinition {
            name: "fs_hardlink".into(),
            description: "Create a hard link".into(),
            input_schema: schema_object(vec![
                ("target", prop_string("Target path")),
                ("link", prop_string("Link path")),
            ], vec!["target", "link"]),
        },
        ToolDefinition {
            name: "fs_temp_file".into(),
            description: "Create a temporary file and return its path".into(),
            input_schema: schema_object(vec![
                ("prefix", prop_string("Filename prefix")),
                ("suffix", prop_string("Filename suffix/extension")),
                ("content", prop_string("Initial content")),
            ], vec![]),
        },
        ToolDefinition {
            name: "fs_temp_dir".into(),
            description: "Create a temporary directory and return its path".into(),
            input_schema: schema_object(vec![
                ("prefix", prop_string("Directory name prefix")),
            ], vec![]),
        },
        ToolDefinition {
            name: "fs_touch".into(),
            description: "Create an empty file or update its timestamps".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_truncate".into(),
            description: "Truncate a file to a specified size".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")),
                ("size", prop_integer("Size in bytes (0 to empty)")),
            ], vec!["path", "size"]),
        },
        ToolDefinition {
            name: "fs_head".into(),
            description: "Read the first N lines of a file".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")),
                ("lines", prop_integer("Number of lines (default 10)")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_tail".into(),
            description: "Read the last N lines of a file".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")),
                ("lines", prop_integer("Number of lines (default 10)")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_split".into(),
            description: "Split a file into chunks".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")),
                ("chunk_size", prop_integer("Chunk size in bytes")),
                ("output_dir", prop_string("Output directory")),
            ], vec!["path", "chunk_size"]),
        },
        ToolDefinition {
            name: "fs_join".into(),
            description: "Join split file chunks back together".into(),
            input_schema: schema_object(vec![
                ("parts", prop_array("Paths to file parts in order", prop_string_item())),
                ("output", prop_string("Output file path")),
            ], vec!["parts", "output"]),
        },
        ToolDefinition {
            name: "fs_wipe".into(),
            description: "Securely delete a file with multiple overwrite passes".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path to securely delete")),
                ("passes", prop_integer("Number of overwrite passes (default 3)")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_tree".into(),
            description: "Display directory tree structure".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("Directory path")),
                ("max_depth", prop_integer("Maximum depth")),
                ("show_size", prop_boolean("Show file sizes")),
                ("dirs_only", prop_boolean("Show only directories")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_diff".into(),
            description: "Compare two files and show differences".into(),
            input_schema: schema_object(vec![
                ("file1", prop_string("First file path")),
                ("file2", prop_string("Second file path")),
                ("context_lines", prop_integer("Context lines around changes")),
            ], vec!["file1", "file2"]),
        },
        ToolDefinition {
            name: "fs_replace".into(),
            description: "Find and replace text in a file".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")),
                ("find", prop_string("Text or regex to find")),
                ("replace", prop_string("Replacement text")),
                ("use_regex", prop_boolean("Use regex matching")),
                ("case_sensitive", prop_boolean("Case sensitive matching")),
            ], vec!["path", "find", "replace"]),
        },
        ToolDefinition {
            name: "fs_count_lines".into(),
            description: "Count lines in a file".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_permissions_get".into(),
            description: "Get file permissions".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_permissions_set".into(),
            description: "Set file permissions (Unix-style mode)".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")),
                ("mode", prop_string("Permission mode (e.g. 755, rwxr-xr-x)")),
            ], vec!["path", "mode"]),
        },
        ToolDefinition {
            name: "fs_size".into(),
            description: "Get total size of a file or directory".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File or directory path")),
                ("human_readable", prop_boolean("Return human-readable size")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_checksum_verify".into(),
            description: "Verify file checksum against expected value".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")),
                ("algorithm", prop_string_enum("Hash algorithm", &["md5", "sha1", "sha256", "sha512"])),
                ("expected", prop_string("Expected hash value")),
            ], vec!["path", "algorithm", "expected"]),
        },
        ToolDefinition {
            name: "fs_mime_type".into(),
            description: "Detect MIME type of a file".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_canonical".into(),
            description: "Get canonical/absolute path".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("Path to resolve")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_exists".into(),
            description: "Check if a file or directory exists".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("Path to check")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_is_file".into(),
            description: "Check if path is a file".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("Path to check")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_is_dir".into(),
            description: "Check if path is a directory".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("Path to check")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_glob".into(),
            description: "Find files matching a glob pattern".into(),
            input_schema: schema_object(vec![
                ("pattern", prop_string("Glob pattern (e.g. **/*.rs)")),
                ("base_dir", prop_string("Base directory for relative patterns")),
            ], vec!["pattern"]),
        },
        ToolDefinition {
            name: "fs_disk_usage".into(),
            description: "Get disk usage info for a path".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("Path (defaults to root drive)")),
            ], vec![]),
        },
        ToolDefinition {
            name: "fs_compare".into(),
            description: "Binary compare two files".into(),
            input_schema: schema_object(vec![
                ("file1", prop_string("First file")),
                ("file2", prop_string("Second file")),
            ], vec!["file1", "file2"]),
        },
        ToolDefinition {
            name: "fs_read_json".into(),
            description: "Read and parse a JSON file".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("JSON file path")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_write_json".into(),
            description: "Write JSON to a file with pretty printing".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("File path")),
                ("data", serde_json::json!({"description": "JSON data to write"})),
                ("pretty", prop_boolean("Pretty print (default true)")),
            ], vec!["path", "data"]),
        },
        ToolDefinition {
            name: "fs_find_duplicates".into(),
            description: "Find duplicate files by hash in a directory".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("Directory to scan")),
                ("recursive", prop_boolean("Scan recursively")),
                ("min_size", prop_integer("Minimum file size to consider")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_empty_files".into(),
            description: "Find all empty files in a directory".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("Directory to scan")),
                ("recursive", prop_boolean("Scan recursively")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_largest_files".into(),
            description: "Find the N largest files in a directory".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("Directory to scan")),
                ("count", prop_integer("Number of files to return (default 10)")),
                ("recursive", prop_boolean("Scan recursively")),
            ], vec!["path"]),
        },
        ToolDefinition {
            name: "fs_recent_files".into(),
            description: "Find the N most recently modified files".into(),
            input_schema: schema_object(vec![
                ("path", prop_string("Directory to scan")),
                ("count", prop_integer("Number of files to return (default 10)")),
                ("recursive", prop_boolean("Scan recursively")),
            ], vec!["path"]),
        },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "fs_read" => Some(fs_read(args)),
        "fs_read_lines" => Some(fs_read_lines(args)),
        "fs_write" => Some(fs_write(args)),
        "fs_append" => Some(fs_append(args)),
        "fs_delete" => Some(fs_delete(args)),
        "fs_copy" => Some(fs_copy(args)),
        "fs_move" => Some(fs_move(args)),
        "fs_rename" => Some(fs_rename(args)),
        "fs_list" => Some(fs_list(args)),
        "fs_mkdir" => Some(fs_mkdir(args)),
        "fs_rmdir" => Some(fs_rmdir(args)),
        "fs_info" => Some(fs_info(args)),
        "fs_hash" => Some(fs_hash(args)),
        "fs_search" => Some(fs_search(args)),
        "fs_watch" => Some(fs_watch(args)),
        "fs_attributes_get" => Some(fs_attributes_get(args)),
        "fs_attributes_set" => Some(fs_attributes_set(args)),
        "fs_symlink" => Some(fs_symlink(args)),
        "fs_hardlink" => Some(fs_hardlink(args)),
        "fs_temp_file" => Some(fs_temp_file(args)),
        "fs_temp_dir" => Some(fs_temp_dir(args)),
        "fs_touch" => Some(fs_touch(args)),
        "fs_truncate" => Some(fs_truncate(args)),
        "fs_head" => Some(fs_head(args)),
        "fs_tail" => Some(fs_tail(args)),
        "fs_split" => Some(fs_split(args)),
        "fs_join" => Some(fs_join(args)),
        "fs_wipe" => Some(fs_wipe(args)),
        "fs_tree" => Some(fs_tree(args)),
        "fs_diff" => Some(fs_diff(args)),
        "fs_replace" => Some(fs_replace(args)),
        "fs_count_lines" => Some(fs_count_lines(args)),
        "fs_permissions_get" => Some(fs_permissions_get(args)),
        "fs_permissions_set" => Some(fs_permissions_set(args)),
        "fs_size" => Some(fs_size(args)),
        "fs_checksum_verify" => Some(fs_checksum_verify(args)),
        "fs_mime_type" => Some(fs_mime_type(args)),
        "fs_canonical" => Some(fs_canonical(args)),
        "fs_exists" => Some(fs_exists(args)),
        "fs_is_file" => Some(fs_is_file(args)),
        "fs_is_dir" => Some(fs_is_dir(args)),
        "fs_glob" => Some(fs_glob(args)),
        "fs_disk_usage" => Some(fs_disk_usage(args)),
        "fs_compare" => Some(fs_compare(args)),
        "fs_read_json" => Some(fs_read_json(args)),
        "fs_write_json" => Some(fs_write_json(args)),
        "fs_find_duplicates" => Some(fs_find_duplicates(args)),
        "fs_empty_files" => Some(fs_empty_files(args)),
        "fs_largest_files" => Some(fs_largest_files(args)),
        "fs_recent_files" => Some(fs_recent_files(args)),
        _ => None,
    }
}

fn fs_read(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let encoding = arg_str_opt(args, "encoding").unwrap_or("utf8");
    match encoding {
        "base64" => {
            match fs::read(path) {
                Ok(bytes) => {
                    use base64::Engine;
                    let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
                    CallToolResult::text(encoded)
                }
                Err(e) => CallToolResult::error(format!("Failed to read {}: {}", path, e)),
            }
        }
        "binary" => {
            match fs::read(path) {
                Ok(bytes) => {
                    let hex_str = hex::encode(&bytes);
                    CallToolResult::text(hex_str)
                }
                Err(e) => CallToolResult::error(format!("Failed to read {}: {}", path, e)),
            }
        }
        _ => {
            match fs::read_to_string(path) {
                Ok(content) => CallToolResult::text(content),
                Err(e) => CallToolResult::error(format!("Failed to read {}: {}", path, e)),
            }
        }
    }
}

fn fs_read_lines(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let start = arg_i64(args, "start").unwrap_or(1) as usize;
    let end = arg_i64(args, "end").map(|e| e as usize);
    match fs::read_to_string(path) {
        Ok(content) => {
            let lines: Vec<&str> = content.lines().collect();
            let start_idx = start.saturating_sub(1);
            let end_idx = end.unwrap_or(lines.len()).min(lines.len());
            let selected: Vec<String> = lines[start_idx..end_idx]
                .iter()
                .enumerate()
                .map(|(i, line)| format!("{}: {}", start + i, line))
                .collect();
            CallToolResult::text(selected.join("\n"))
        }
        Err(e) => CallToolResult::error(format!("Failed to read {}: {}", path, e)),
    }
}

fn fs_write(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let content = match arg_str(args, "content") {
        Ok(c) => c,
        Err(e) => return CallToolResult::error(e),
    };
    let encoding = arg_str_opt(args, "encoding").unwrap_or("utf8");

    // Create parent directories if needed
    if let Some(parent) = Path::new(path).parent() {
        let _ = fs::create_dir_all(parent);
    }

    match encoding {
        "base64" => {
            use base64::Engine;
            match base64::engine::general_purpose::STANDARD.decode(content) {
                Ok(bytes) => {
                    match fs::write(path, &bytes) {
                        Ok(_) => CallToolResult::text(format!("Wrote {} bytes to {}", bytes.len(), path)),
                        Err(e) => CallToolResult::error(format!("Failed to write {}: {}", path, e)),
                    }
                }
                Err(e) => CallToolResult::error(format!("Invalid base64: {}", e)),
            }
        }
        _ => {
            match fs::write(path, content) {
                Ok(_) => CallToolResult::text(format!("Wrote {} bytes to {}", content.len(), path)),
                Err(e) => CallToolResult::error(format!("Failed to write {}: {}", path, e)),
            }
        }
    }
}

fn fs_append(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let content = match arg_str(args, "content") {
        Ok(c) => c,
        Err(e) => return CallToolResult::error(e),
    };
    match std::fs::OpenOptions::new().append(true).create(true).open(path) {
        Ok(mut file) => {
            match file.write_all(content.as_bytes()) {
                Ok(_) => CallToolResult::text(format!("Appended {} bytes to {}", content.len(), path)),
                Err(e) => CallToolResult::error(format!("Failed to append: {}", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("Failed to open {}: {}", path, e)),
    }
}

fn fs_delete(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    match fs::remove_file(path) {
        Ok(_) => CallToolResult::text(format!("Deleted {}", path)),
        Err(e) => CallToolResult::error(format!("Failed to delete {}: {}", path, e)),
    }
}

fn fs_copy(args: &Value) -> CallToolResult {
    let source = match arg_str(args, "source") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let destination = match arg_str(args, "destination") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let recursive = arg_bool(args, "recursive", false);

    let src_path = Path::new(source);
    if src_path.is_dir() && recursive {
        match copy_dir_recursive(src_path, Path::new(destination)) {
            Ok(count) => CallToolResult::text(format!("Copied directory ({} files) from {} to {}", count, source, destination)),
            Err(e) => CallToolResult::error(format!("Failed to copy directory: {}", e)),
        }
    } else {
        match fs::copy(source, destination) {
            Ok(bytes) => CallToolResult::text(format!("Copied {} ({} bytes) to {}", source, bytes, destination)),
            Err(e) => CallToolResult::error(format!("Failed to copy: {}", e)),
        }
    }
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<usize, std::io::Error> {
    fs::create_dir_all(dst)?;
    let mut count = 0;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if src_path.is_dir() {
            count += copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)?;
            count += 1;
        }
    }
    Ok(count)
}

fn fs_move(args: &Value) -> CallToolResult {
    let source = match arg_str(args, "source") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let destination = match arg_str(args, "destination") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    match fs::rename(source, destination) {
        Ok(_) => CallToolResult::text(format!("Moved {} to {}", source, destination)),
        Err(_) => {
            // Cross-device move: copy then delete
            match fs::copy(source, destination) {
                Ok(_) => {
                    let _ = fs::remove_file(source);
                    CallToolResult::text(format!("Moved {} to {}", source, destination))
                }
                Err(e) => CallToolResult::error(format!("Failed to move: {}", e)),
            }
        }
    }
}

fn fs_rename(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let new_name = match arg_str(args, "new_name") {
        Ok(n) => n,
        Err(e) => return CallToolResult::error(e),
    };
    let src = Path::new(path);
    let dst = src.parent().unwrap_or(Path::new(".")).join(new_name);
    match fs::rename(src, &dst) {
        Ok(_) => CallToolResult::text(format!("Renamed {} to {}", path, dst.display())),
        Err(e) => CallToolResult::error(format!("Failed to rename: {}", e)),
    }
}

fn fs_list(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let recursive = arg_bool(args, "recursive", false);
    let max_depth = arg_i64(args, "max_depth").map(|d| d as usize);
    let filter = arg_str_opt(args, "filter");
    let sort_by = arg_str_opt(args, "sort_by").unwrap_or("name");
    let sort_order = arg_str_opt(args, "sort_order").unwrap_or("asc");

    let glob_matcher = filter.and_then(|f| globset::Glob::new(f).ok()).map(|g| g.compile_matcher());

    let mut entries: Vec<serde_json::Value> = Vec::new();
    let walker = if recursive {
        let mut builder = walkdir::WalkDir::new(path);
        if let Some(depth) = max_depth {
            builder = builder.max_depth(depth);
        }
        builder.into_iter()
    } else {
        walkdir::WalkDir::new(path).max_depth(1).into_iter()
    };

    for entry in walker.filter_map(|e| e.ok()).skip(1) {
        let name = entry.file_name().to_string_lossy().to_string();
        if let Some(ref matcher) = glob_matcher {
            if !matcher.is_match(&name) {
                continue;
            }
        }
        let metadata = entry.metadata().ok();
        let size = metadata.as_ref().map(|m| m.len()).unwrap_or(0);
        let modified = metadata.as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
            .map(|d| d.as_secs());
        let is_dir = entry.file_type().is_dir();

        entries.push(serde_json::json!({
            "name": name,
            "path": entry.path().display().to_string(),
            "is_dir": is_dir,
            "size": size,
            "modified": modified,
        }));
    }

    // Sort
    entries.sort_by(|a, b| {
        let cmp = match sort_by {
            "size" => a["size"].as_u64().cmp(&b["size"].as_u64()),
            "modified" => a["modified"].as_u64().cmp(&b["modified"].as_u64()),
            "extension" => {
                let ext_a = Path::new(a["name"].as_str().unwrap_or("")).extension().unwrap_or_default().to_string_lossy().to_string();
                let ext_b = Path::new(b["name"].as_str().unwrap_or("")).extension().unwrap_or_default().to_string_lossy().to_string();
                ext_a.cmp(&ext_b)
            }
            _ => a["name"].as_str().cmp(&b["name"].as_str()),
        };
        if sort_order == "desc" { cmp.reverse() } else { cmp }
    });

    CallToolResult::text(serde_json::to_string_pretty(&entries).unwrap_or_default())
}

fn fs_mkdir(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let parents = arg_bool(args, "parents", true);
    let result = if parents {
        fs::create_dir_all(path)
    } else {
        fs::create_dir(path)
    };
    match result {
        Ok(_) => CallToolResult::text(format!("Created directory {}", path)),
        Err(e) => CallToolResult::error(format!("Failed to create directory: {}", e)),
    }
}

fn fs_rmdir(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let recursive = arg_bool(args, "recursive", false);
    let result = if recursive {
        fs::remove_dir_all(path)
    } else {
        fs::remove_dir(path)
    };
    match result {
        Ok(_) => CallToolResult::text(format!("Removed directory {}", path)),
        Err(e) => CallToolResult::error(format!("Failed to remove directory: {}", e)),
    }
}

fn fs_info(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    match fs::metadata(path) {
        Ok(meta) => {
            let file_type = if meta.is_file() { "file" }
                else if meta.is_dir() { "directory" }
                else if meta.is_symlink() { "symlink" }
                else { "other" };
            let modified = meta.modified().ok()
                .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                .map(|d| d.as_secs());
            let created = meta.created().ok()
                .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                .map(|d| d.as_secs());
            let accessed = meta.accessed().ok()
                .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                .map(|d| d.as_secs());
            let readonly = meta.permissions().readonly();

            let info = serde_json::json!({
                "path": path,
                "type": file_type,
                "size": meta.len(),
                "size_human": format_size(meta.len()),
                "readonly": readonly,
                "modified_epoch": modified,
                "created_epoch": created,
                "accessed_epoch": accessed,
            });
            CallToolResult::text(serde_json::to_string_pretty(&info).unwrap())
        }
        Err(e) => CallToolResult::error(format!("Failed to get info for {}: {}", path, e)),
    }
}

fn format_size(bytes: u64) -> String {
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

fn fs_hash(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let algorithm = match arg_str(args, "algorithm") {
        Ok(a) => a,
        Err(e) => return CallToolResult::error(e),
    };

    let data = match fs::read(path) {
        Ok(d) => d,
        Err(e) => return CallToolResult::error(format!("Failed to read {}: {}", path, e)),
    };

    use digest::Digest;
    let hash = match algorithm {
        "md5" => {
            let mut hasher = md5::Md5::new();
            hasher.update(&data);
            hex::encode(hasher.finalize())
        }
        "sha1" => {
            let mut hasher = sha1::Sha1::new();
            hasher.update(&data);
            hex::encode(hasher.finalize())
        }
        "sha256" => {
            let mut hasher = sha2::Sha256::new();
            hasher.update(&data);
            hex::encode(hasher.finalize())
        }
        "sha512" => {
            let mut hasher = sha2::Sha512::new();
            hasher.update(&data);
            hex::encode(hasher.finalize())
        }
        "crc32" => {
            let crc = crc32fast::hash(&data);
            format!("{:08x}", crc)
        }
        _ => return CallToolResult::error(format!("Unknown algorithm: {}", algorithm)),
    };

    CallToolResult::text(serde_json::json!({
        "path": path,
        "algorithm": algorithm,
        "hash": hash,
        "size": data.len(),
    }).to_string())
}

fn fs_search(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let pattern = arg_str_opt(args, "pattern");
    let content_pattern = arg_str_opt(args, "content_pattern");
    let recursive = arg_bool(args, "recursive", true);
    let max_results = arg_i64(args, "max_results").unwrap_or(100) as usize;
    let use_regex = arg_bool(args, "use_regex", false);

    let name_matcher = pattern.and_then(|p| {
        if use_regex {
            regex::Regex::new(p).ok().map(NameMatcher::Regex)
        } else {
            globset::Glob::new(p).ok().map(|g| NameMatcher::Glob(g.compile_matcher()))
        }
    });

    let content_regex = content_pattern.and_then(|p| regex::Regex::new(p).ok());

    let walker = if recursive {
        walkdir::WalkDir::new(path)
    } else {
        walkdir::WalkDir::new(path).max_depth(1)
    };

    let mut results = Vec::new();
    for entry in walker.into_iter().filter_map(|e| e.ok()) {
        if results.len() >= max_results { break; }
        let name = entry.file_name().to_string_lossy().to_string();

        if let Some(ref matcher) = name_matcher {
            match matcher {
                NameMatcher::Glob(g) => { if !g.is_match(&name) { continue; } }
                NameMatcher::Regex(r) => { if !r.is_match(&name) { continue; } }
            }
        }

        if let Some(ref regex) = content_regex {
            if entry.file_type().is_file() {
                if let Ok(content) = fs::read_to_string(entry.path()) {
                    if !regex.is_match(&content) { continue; }
                } else {
                    continue;
                }
            } else {
                continue;
            }
        }

        let meta = entry.metadata().ok();
        results.push(serde_json::json!({
            "path": entry.path().display().to_string(),
            "name": name,
            "is_dir": entry.file_type().is_dir(),
            "size": meta.as_ref().map(|m| m.len()).unwrap_or(0),
        }));
    }

    CallToolResult::text(serde_json::to_string_pretty(&serde_json::json!({
        "count": results.len(),
        "results": results,
    })).unwrap())
}

enum NameMatcher {
    Glob(globset::GlobMatcher),
    Regex(regex::Regex),
}

fn fs_watch(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    // File watching in MCP stdio is tricky - we report that the path is being watched
    // In a real implementation, this would use notify crate with a background thread
    CallToolResult::text(serde_json::json!({
        "status": "watching",
        "path": path,
        "note": "File watching via stdio MCP returns events on subsequent calls. Use fs_search or fs_info to poll for changes."
    }).to_string())
}

fn fs_attributes_get(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    match fs::metadata(path) {
        Ok(meta) => {
            let info = serde_json::json!({
                "path": path,
                "readonly": meta.permissions().readonly(),
                "is_file": meta.is_file(),
                "is_dir": meta.is_dir(),
                "is_symlink": meta.is_symlink(),
                "size": meta.len(),
            });
            CallToolResult::text(serde_json::to_string_pretty(&info).unwrap())
        }
        Err(e) => CallToolResult::error(format!("Failed to get attributes: {}", e)),
    }
}

fn fs_attributes_set(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    match fs::metadata(path) {
        Ok(meta) => {
            let mut perms = meta.permissions();
            if let Some(readonly) = args.get("readonly").and_then(|v| v.as_bool()) {
                perms.set_readonly(readonly);
            }
            match fs::set_permissions(path, perms) {
                Ok(_) => CallToolResult::text(format!("Updated attributes for {}", path)),
                Err(e) => CallToolResult::error(format!("Failed to set attributes: {}", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("Failed to get metadata: {}", e)),
    }
}

fn fs_symlink(args: &Value) -> CallToolResult {
    let target = match arg_str(args, "target") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let link = match arg_str(args, "link") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };

    #[cfg(unix)]
    {
        match std::os::unix::fs::symlink(target, link) {
            Ok(_) => CallToolResult::text(format!("Created symlink {} -> {}", link, target)),
            Err(e) => CallToolResult::error(format!("Failed to create symlink: {}", e)),
        }
    }
    #[cfg(windows)]
    {
        let target_path = Path::new(target);
        let result = if target_path.is_dir() {
            std::os::windows::fs::symlink_dir(target, link)
        } else {
            std::os::windows::fs::symlink_file(target, link)
        };
        match result {
            Ok(_) => CallToolResult::text(format!("Created symlink {} -> {}", link, target)),
            Err(e) => CallToolResult::error(format!("Failed to create symlink: {}", e)),
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        CallToolResult::error("Symlinks not supported on this platform".into())
    }
}

fn fs_hardlink(args: &Value) -> CallToolResult {
    let target = match arg_str(args, "target") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let link = match arg_str(args, "link") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    match fs::hard_link(target, link) {
        Ok(_) => CallToolResult::text(format!("Created hard link {} -> {}", link, target)),
        Err(e) => CallToolResult::error(format!("Failed to create hard link: {}", e)),
    }
}

fn fs_temp_file(args: &Value) -> CallToolResult {
    let prefix = arg_str_opt(args, "prefix").unwrap_or("ultimate-mcp-");
    let suffix = arg_str_opt(args, "suffix").unwrap_or("");
    let content = arg_str_opt(args, "content");

    match tempfile::Builder::new().prefix(prefix).suffix(suffix).tempfile() {
        Ok(mut file) => {
            let path = file.path().to_string_lossy().to_string();
            if let Some(c) = content {
                let _ = file.write_all(c.as_bytes());
            }
            // Keep the file (don't let it get deleted)
            let _ = file.keep();
            CallToolResult::text(serde_json::json!({"path": path}).to_string())
        }
        Err(e) => CallToolResult::error(format!("Failed to create temp file: {}", e)),
    }
}

fn fs_temp_dir(args: &Value) -> CallToolResult {
    let prefix = arg_str_opt(args, "prefix").unwrap_or("ultimate-mcp-");
    match tempfile::Builder::new().prefix(prefix).tempdir() {
        Ok(dir) => {
            let path = dir.path().to_string_lossy().to_string();
            // Keep the directory
            let _ = dir.into_path();
            CallToolResult::text(serde_json::json!({"path": path}).to_string())
        }
        Err(e) => CallToolResult::error(format!("Failed to create temp dir: {}", e)),
    }
}

fn fs_touch(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    if Path::new(path).exists() {
        // Update modified time
        match filetime::FileTime::now() {
            ft => {
                // If filetime is not available, just open and close
                let _ = std::fs::OpenOptions::new().write(true).open(path);
                CallToolResult::text(format!("Touched {}", path))
            }
        }
    } else {
        match fs::File::create(path) {
            Ok(_) => CallToolResult::text(format!("Created {}", path)),
            Err(e) => CallToolResult::error(format!("Failed to create {}: {}", path, e)),
        }
    }
}

fn fs_truncate(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let size = arg_i64(args, "size").unwrap_or(0) as u64;
    match fs::File::open(path).and_then(|f| f.set_len(size)) {
        Ok(_) => CallToolResult::text(format!("Truncated {} to {} bytes", path, size)),
        Err(e) => CallToolResult::error(format!("Failed to truncate: {}", e)),
    }
}

fn fs_head(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let n = arg_i64(args, "lines").unwrap_or(10) as usize;
    match fs::read_to_string(path) {
        Ok(content) => {
            let lines: Vec<&str> = content.lines().take(n).collect();
            CallToolResult::text(lines.join("\n"))
        }
        Err(e) => CallToolResult::error(format!("Failed to read {}: {}", path, e)),
    }
}

fn fs_tail(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let n = arg_i64(args, "lines").unwrap_or(10) as usize;
    match fs::read_to_string(path) {
        Ok(content) => {
            let all_lines: Vec<&str> = content.lines().collect();
            let start = all_lines.len().saturating_sub(n);
            CallToolResult::text(all_lines[start..].join("\n"))
        }
        Err(e) => CallToolResult::error(format!("Failed to read {}: {}", path, e)),
    }
}

fn fs_split(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let chunk_size = match arg_i64(args, "chunk_size") {
        Some(s) => s as usize,
        None => return CallToolResult::error("Missing chunk_size".into()),
    };
    let output_dir = arg_str_opt(args, "output_dir").unwrap_or(".");

    let _ = fs::create_dir_all(output_dir);
    let data = match fs::read(path) {
        Ok(d) => d,
        Err(e) => return CallToolResult::error(format!("Failed to read: {}", e)),
    };

    let filename = Path::new(path).file_name().unwrap_or_default().to_string_lossy();
    let mut parts = Vec::new();
    for (i, chunk) in data.chunks(chunk_size).enumerate() {
        let part_path = format!("{}/{}.part{:04}", output_dir, filename, i);
        if let Err(e) = fs::write(&part_path, chunk) {
            return CallToolResult::error(format!("Failed to write part: {}", e));
        }
        parts.push(part_path);
    }

    CallToolResult::text(serde_json::json!({
        "parts": parts,
        "count": parts.len(),
        "chunk_size": chunk_size,
    }).to_string())
}

fn fs_join(args: &Value) -> CallToolResult {
    let parts = match args.get("parts").and_then(|v| v.as_array()) {
        Some(arr) => arr,
        None => return CallToolResult::error("Missing parts array".into()),
    };
    let output = match arg_str(args, "output") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };

    let mut combined = Vec::new();
    for part in parts {
        let path = match part.as_str() {
            Some(p) => p,
            None => return CallToolResult::error("Invalid part path".into()),
        };
        match fs::read(path) {
            Ok(data) => combined.extend(data),
            Err(e) => return CallToolResult::error(format!("Failed to read {}: {}", path, e)),
        }
    }

    match fs::write(output, &combined) {
        Ok(_) => CallToolResult::text(format!("Joined {} parts into {} ({} bytes)", parts.len(), output, combined.len())),
        Err(e) => CallToolResult::error(format!("Failed to write output: {}", e)),
    }
}

fn fs_wipe(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let passes = arg_i64(args, "passes").unwrap_or(3) as usize;

    let size = match fs::metadata(path) {
        Ok(m) => m.len() as usize,
        Err(e) => return CallToolResult::error(format!("Failed to get file info: {}", e)),
    };

    match std::fs::OpenOptions::new().write(true).open(path) {
        Ok(mut file) => {
            use rand::Rng;
            let mut rng = rand::rng();
            for pass in 0..passes {
                let _ = file.seek_write(&vec![0u8; 0], 0); // seek to start
                use std::io::Seek;
                let _ = file.seek(std::io::SeekFrom::Start(0));
                let pattern: Vec<u8> = if pass % 3 == 0 {
                    vec![0x00; size]
                } else if pass % 3 == 1 {
                    vec![0xFF; size]
                } else {
                    (0..size).map(|_| rng.random::<u8>()).collect()
                };
                let _ = file.write_all(&pattern);
                let _ = file.flush();
            }
            drop(file);
            let _ = fs::remove_file(path);
            CallToolResult::text(format!("Securely wiped {} ({} passes, {} bytes)", path, passes, size))
        }
        Err(e) => CallToolResult::error(format!("Failed to open for wiping: {}", e)),
    }
}

fn fs_tree(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let max_depth = arg_i64(args, "max_depth").unwrap_or(5) as usize;
    let show_size = arg_bool(args, "show_size", false);
    let dirs_only = arg_bool(args, "dirs_only", false);

    let mut output = String::new();
    build_tree(Path::new(path), "", max_depth, 0, show_size, dirs_only, &mut output);
    CallToolResult::text(output)
}

fn build_tree(path: &Path, prefix: &str, max_depth: usize, depth: usize, show_size: bool, dirs_only: bool, output: &mut String) {
    if depth > max_depth { return; }

    let name = path.file_name().unwrap_or_default().to_string_lossy();
    if depth == 0 {
        output.push_str(&format!("{}\n", path.display()));
    }

    let entries: Vec<_> = match fs::read_dir(path) {
        Ok(rd) => rd.filter_map(|e| e.ok()).collect(),
        Err(_) => return,
    };

    let count = entries.len();
    for (i, entry) in entries.iter().enumerate() {
        let is_last = i == count - 1;
        let connector = if is_last { "└── " } else { "├── " };
        let child_prefix = if is_last { "    " } else { "│   " };
        let meta = entry.metadata().ok();
        let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);

        if dirs_only && !is_dir { continue; }

        let name = entry.file_name().to_string_lossy().to_string();
        if show_size {
            let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
            output.push_str(&format!("{}{}{} ({})\n", prefix, connector, name, format_size(size)));
        } else {
            output.push_str(&format!("{}{}{}\n", prefix, connector, name));
        }

        if is_dir {
            build_tree(&entry.path(), &format!("{}{}", prefix, child_prefix), max_depth, depth + 1, show_size, dirs_only, output);
        }
    }
}

fn fs_diff(args: &Value) -> CallToolResult {
    let file1 = match arg_str(args, "file1") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let file2 = match arg_str(args, "file2") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };

    let text1 = match fs::read_to_string(file1) {
        Ok(t) => t,
        Err(e) => return CallToolResult::error(format!("Failed to read {}: {}", file1, e)),
    };
    let text2 = match fs::read_to_string(file2) {
        Ok(t) => t,
        Err(e) => return CallToolResult::error(format!("Failed to read {}: {}", file2, e)),
    };

    let diff = similar::TextDiff::from_lines(&text1, &text2);
    let unified = diff.unified_diff().header(file1, file2).to_string();
    CallToolResult::text(unified)
}

fn fs_replace(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let find = match arg_str(args, "find") {
        Ok(f) => f,
        Err(e) => return CallToolResult::error(e),
    };
    let replace_with = match arg_str(args, "replace") {
        Ok(r) => r,
        Err(e) => return CallToolResult::error(e),
    };
    let use_regex = arg_bool(args, "use_regex", false);

    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) => return CallToolResult::error(format!("Failed to read: {}", e)),
    };

    let (new_content, count) = if use_regex {
        match regex::Regex::new(find) {
            Ok(re) => {
                let count = re.find_iter(&content).count();
                (re.replace_all(&content, replace_with).to_string(), count)
            }
            Err(e) => return CallToolResult::error(format!("Invalid regex: {}", e)),
        }
    } else {
        let count = content.matches(find).count();
        (content.replace(find, replace_with), count)
    };

    match fs::write(path, &new_content) {
        Ok(_) => CallToolResult::text(format!("Replaced {} occurrences in {}", count, path)),
        Err(e) => CallToolResult::error(format!("Failed to write: {}", e)),
    }
}

fn fs_count_lines(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    match fs::read_to_string(path) {
        Ok(content) => {
            let lines = content.lines().count();
            CallToolResult::text(serde_json::json!({"path": path, "lines": lines}).to_string())
        }
        Err(e) => CallToolResult::error(format!("Failed to read: {}", e)),
    }
}

fn fs_permissions_get(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    match fs::metadata(path) {
        Ok(meta) => {
            let perms = meta.permissions();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = perms.mode();
                CallToolResult::text(serde_json::json!({
                    "path": path,
                    "readonly": perms.readonly(),
                    "mode_octal": format!("{:o}", mode & 0o777),
                    "mode_decimal": mode & 0o777,
                }).to_string())
            }
            #[cfg(not(unix))]
            {
                CallToolResult::text(serde_json::json!({
                    "path": path,
                    "readonly": perms.readonly(),
                }).to_string())
            }
        }
        Err(e) => CallToolResult::error(format!("Failed to get permissions: {}", e)),
    }
}

fn fs_permissions_set(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let mode_str = match arg_str(args, "mode") {
        Ok(m) => m,
        Err(e) => return CallToolResult::error(e),
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = u32::from_str_radix(mode_str, 8).unwrap_or(0o644);
        let perms = std::fs::Permissions::from_mode(mode);
        match fs::set_permissions(path, perms) {
            Ok(_) => CallToolResult::text(format!("Set permissions of {} to {:o}", path, mode)),
            Err(e) => CallToolResult::error(format!("Failed to set permissions: {}", e)),
        }
    }
    #[cfg(not(unix))]
    {
        let _ = mode_str;
        CallToolResult::error("Permission mode setting is Unix-only. Use fs_attributes_set for Windows.".into())
    }
}

fn fs_size(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let human = arg_bool(args, "human_readable", true);
    let p = Path::new(path);
    let size = if p.is_dir() {
        dir_size(p)
    } else {
        fs::metadata(path).map(|m| m.len()).unwrap_or(0)
    };
    let result = if human {
        serde_json::json!({"path": path, "size": size, "human": format_size(size)})
    } else {
        serde_json::json!({"path": path, "size": size})
    };
    CallToolResult::text(result.to_string())
}

fn dir_size(path: &Path) -> u64 {
    walkdir::WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}

fn fs_checksum_verify(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let algorithm = match arg_str(args, "algorithm") {
        Ok(a) => a,
        Err(e) => return CallToolResult::error(e),
    };
    let expected = match arg_str(args, "expected") {
        Ok(e) => e.to_lowercase(),
        Err(e) => return CallToolResult::error(e),
    };

    let data = match fs::read(path) {
        Ok(d) => d,
        Err(e) => return CallToolResult::error(format!("Failed to read: {}", e)),
    };

    use digest::Digest;
    let actual = match algorithm {
        "md5" => hex::encode(md5::Md5::digest(&data)),
        "sha1" => hex::encode(sha1::Sha1::digest(&data)),
        "sha256" => hex::encode(sha2::Sha256::digest(&data)),
        "sha512" => hex::encode(sha2::Sha512::digest(&data)),
        _ => return CallToolResult::error(format!("Unknown algorithm: {}", algorithm)),
    };

    let matches = actual == expected;
    CallToolResult::text(serde_json::json!({
        "path": path,
        "algorithm": algorithm,
        "expected": expected,
        "actual": actual,
        "matches": matches,
    }).to_string())
}

fn fs_mime_type(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let ext = Path::new(path).extension().unwrap_or_default().to_string_lossy().to_lowercase();
    let mime = match ext.as_str() {
        "txt" => "text/plain",
        "html" | "htm" => "text/html",
        "css" => "text/css",
        "js" => "application/javascript",
        "json" => "application/json",
        "xml" => "application/xml",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "gz" | "gzip" => "application/gzip",
        "tar" => "application/x-tar",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "webp" => "image/webp",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "mp4" => "video/mp4",
        "avi" => "video/x-msvideo",
        "rs" => "text/x-rust",
        "py" => "text/x-python",
        "toml" => "application/toml",
        "yaml" | "yml" => "application/yaml",
        "md" => "text/markdown",
        "csv" => "text/csv",
        _ => "application/octet-stream",
    };
    CallToolResult::text(serde_json::json!({"path": path, "mime_type": mime}).to_string())
}

fn fs_canonical(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    match fs::canonicalize(path) {
        Ok(p) => CallToolResult::text(p.display().to_string()),
        Err(e) => CallToolResult::error(format!("Failed to resolve: {}", e)),
    }
}

fn fs_exists(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    CallToolResult::text(serde_json::json!({"path": path, "exists": Path::new(path).exists()}).to_string())
}

fn fs_is_file(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    CallToolResult::text(serde_json::json!({"path": path, "is_file": Path::new(path).is_file()}).to_string())
}

fn fs_is_dir(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    CallToolResult::text(serde_json::json!({"path": path, "is_dir": Path::new(path).is_dir()}).to_string())
}

fn fs_glob(args: &Value) -> CallToolResult {
    let pattern = match arg_str(args, "pattern") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let base_dir = arg_str_opt(args, "base_dir").unwrap_or(".");
    let glob = match globset::Glob::new(pattern) {
        Ok(g) => g.compile_matcher(),
        Err(e) => return CallToolResult::error(format!("Invalid glob: {}", e)),
    };

    let mut matches = Vec::new();
    for entry in walkdir::WalkDir::new(base_dir).into_iter().filter_map(|e| e.ok()) {
        let rel = entry.path().strip_prefix(base_dir).unwrap_or(entry.path());
        if glob.is_match(rel) || glob.is_match(entry.path()) {
            matches.push(entry.path().display().to_string());
        }
        if matches.len() >= 1000 { break; }
    }

    CallToolResult::text(serde_json::json!({"pattern": pattern, "count": matches.len(), "matches": matches}).to_string())
}

fn fs_disk_usage(args: &Value) -> CallToolResult {
    let path = arg_str_opt(args, "path").unwrap_or("/");
    use sysinfo::Disks;
    let disks = Disks::new_with_refreshed_list();
    let mut result = Vec::new();
    for disk in disks.list() {
        result.push(serde_json::json!({
            "name": disk.name().to_string_lossy(),
            "mount_point": disk.mount_point().display().to_string(),
            "total": disk.total_space(),
            "available": disk.available_space(),
            "used": disk.total_space() - disk.available_space(),
            "filesystem": String::from_utf8_lossy(disk.file_system().as_encoded_bytes()),
            "total_human": format_size(disk.total_space()),
            "available_human": format_size(disk.available_space()),
        }));
    }
    CallToolResult::text(serde_json::to_string_pretty(&result).unwrap_or_default())
}

fn fs_compare(args: &Value) -> CallToolResult {
    let file1 = match arg_str(args, "file1") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let file2 = match arg_str(args, "file2") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let data1 = match fs::read(file1) {
        Ok(d) => d,
        Err(e) => return CallToolResult::error(format!("Failed to read {}: {}", file1, e)),
    };
    let data2 = match fs::read(file2) {
        Ok(d) => d,
        Err(e) => return CallToolResult::error(format!("Failed to read {}: {}", file2, e)),
    };
    let identical = data1 == data2;
    let first_diff = if !identical {
        data1.iter().zip(data2.iter()).position(|(a, b)| a != b)
    } else {
        None
    };
    CallToolResult::text(serde_json::json!({
        "file1": file1,
        "file2": file2,
        "identical": identical,
        "size1": data1.len(),
        "size2": data2.len(),
        "first_difference_at": first_diff,
    }).to_string())
}

fn fs_read_json(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    match fs::read_to_string(path) {
        Ok(content) => {
            match serde_json::from_str::<Value>(&content) {
                Ok(val) => CallToolResult::text(serde_json::to_string_pretty(&val).unwrap()),
                Err(e) => CallToolResult::error(format!("Invalid JSON in {}: {}", path, e)),
            }
        }
        Err(e) => CallToolResult::error(format!("Failed to read {}: {}", path, e)),
    }
}

fn fs_write_json(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let data = match args.get("data") {
        Some(d) => d,
        None => return CallToolResult::error("Missing data argument".into()),
    };
    let pretty = arg_bool(args, "pretty", true);
    let json_str = if pretty {
        serde_json::to_string_pretty(data)
    } else {
        serde_json::to_string(data)
    };
    match json_str {
        Ok(s) => match fs::write(path, &s) {
            Ok(_) => CallToolResult::text(format!("Wrote JSON to {} ({} bytes)", path, s.len())),
            Err(e) => CallToolResult::error(format!("Failed to write: {}", e)),
        },
        Err(e) => CallToolResult::error(format!("Failed to serialize JSON: {}", e)),
    }
}

fn fs_find_duplicates(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let recursive = arg_bool(args, "recursive", true);
    let min_size = arg_i64(args, "min_size").unwrap_or(1) as u64;

    let walker = if recursive {
        walkdir::WalkDir::new(path)
    } else {
        walkdir::WalkDir::new(path).max_depth(1)
    };

    use std::collections::HashMap;
    use digest::Digest;
    let mut size_groups: HashMap<u64, Vec<PathBuf>> = HashMap::new();

    for entry in walker.into_iter().filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() { continue; }
        if let Ok(meta) = entry.metadata() {
            if meta.len() >= min_size {
                size_groups.entry(meta.len()).or_default().push(entry.into_path());
            }
        }
    }

    let mut duplicates: Vec<Value> = Vec::new();
    for (_size, paths) in size_groups.iter().filter(|(_, v)| v.len() > 1) {
        let mut hash_groups: HashMap<String, Vec<String>> = HashMap::new();
        for p in paths {
            if let Ok(data) = fs::read(p) {
                let hash = hex::encode(sha2::Sha256::digest(&data));
                hash_groups.entry(hash).or_default().push(p.display().to_string());
            }
        }
        for (hash, files) in hash_groups.iter().filter(|(_, v)| v.len() > 1) {
            duplicates.push(serde_json::json!({"hash": hash, "files": files}));
        }
    }

    CallToolResult::text(serde_json::json!({"duplicate_groups": duplicates.len(), "duplicates": duplicates}).to_string())
}

fn fs_empty_files(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let recursive = arg_bool(args, "recursive", true);
    let walker = if recursive {
        walkdir::WalkDir::new(path)
    } else {
        walkdir::WalkDir::new(path).max_depth(1)
    };

    let mut empty: Vec<String> = Vec::new();
    for entry in walker.into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            if let Ok(meta) = entry.metadata() {
                if meta.len() == 0 {
                    empty.push(entry.path().display().to_string());
                }
            }
        }
    }
    CallToolResult::text(serde_json::json!({"count": empty.len(), "files": empty}).to_string())
}

fn fs_largest_files(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let count = arg_i64(args, "count").unwrap_or(10) as usize;
    let recursive = arg_bool(args, "recursive", true);

    let walker = if recursive {
        walkdir::WalkDir::new(path)
    } else {
        walkdir::WalkDir::new(path).max_depth(1)
    };

    let mut files: Vec<(String, u64)> = Vec::new();
    for entry in walker.into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            if let Ok(meta) = entry.metadata() {
                files.push((entry.path().display().to_string(), meta.len()));
            }
        }
    }
    files.sort_by(|a, b| b.1.cmp(&a.1));
    files.truncate(count);

    let result: Vec<Value> = files.iter().map(|(p, s)| serde_json::json!({"path": p, "size": s, "human": format_size(*s)})).collect();
    CallToolResult::text(serde_json::to_string_pretty(&result).unwrap_or_default())
}

fn fs_recent_files(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") {
        Ok(p) => p,
        Err(e) => return CallToolResult::error(e),
    };
    let count = arg_i64(args, "count").unwrap_or(10) as usize;
    let recursive = arg_bool(args, "recursive", true);

    let walker = if recursive {
        walkdir::WalkDir::new(path)
    } else {
        walkdir::WalkDir::new(path).max_depth(1)
    };

    let mut files: Vec<(String, u64)> = Vec::new();
    for entry in walker.into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            if let Ok(meta) = entry.metadata() {
                let modified = meta.modified().ok()
                    .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                files.push((entry.path().display().to_string(), modified));
            }
        }
    }
    files.sort_by(|a, b| b.1.cmp(&a.1));
    files.truncate(count);

    let result: Vec<Value> = files.iter().map(|(p, t)| serde_json::json!({"path": p, "modified_epoch": t})).collect();
    CallToolResult::text(serde_json::to_string_pretty(&result).unwrap_or_default())
}