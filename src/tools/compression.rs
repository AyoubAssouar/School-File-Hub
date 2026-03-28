use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64};
use serde_json::Value;
use std::fs;
use std::io::{Read, Write};
use std::path::Path;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition { name: "zip_create".into(), description: "Create a ZIP archive".into(),
            input_schema: schema_object(vec![
                ("output", prop_string("Output ZIP file path")),
                ("files", prop_array("Files/dirs to include", prop_string_item())),
                ("compression", prop_string_enum("Compression", &["stored", "deflate", "bzip2", "zstd"])),
            ], vec!["output", "files"]) },
        ToolDefinition { name: "zip_extract".into(), description: "Extract a ZIP archive".into(),
            input_schema: schema_object(vec![
                ("archive", prop_string("ZIP file path")),
                ("output", prop_string("Output directory")),
            ], vec!["archive"]) },
        ToolDefinition { name: "zip_list".into(), description: "List ZIP archive contents".into(),
            input_schema: schema_object(vec![("archive", prop_string("ZIP file path"))], vec!["archive"]) },
        ToolDefinition { name: "tar_create".into(), description: "Create a tar archive (optionally compressed)".into(),
            input_schema: schema_object(vec![
                ("output", prop_string("Output file path")),
                ("files", prop_array("Files/dirs to include", prop_string_item())),
                ("compression", prop_string_enum("Compression", &["none", "gz", "bz2", "xz", "zst"])),
            ], vec!["output", "files"]) },
        ToolDefinition { name: "tar_extract".into(), description: "Extract a tar archive".into(),
            input_schema: schema_object(vec![
                ("archive", prop_string("Archive path")),
                ("output", prop_string("Output directory")),
            ], vec!["archive"]) },
        ToolDefinition { name: "tar_list".into(), description: "List tar archive contents".into(),
            input_schema: schema_object(vec![("archive", prop_string("Archive path"))], vec!["archive"]) },
        ToolDefinition { name: "gz_compress".into(), description: "Gzip compress a file".into(),
            input_schema: schema_object(vec![
                ("input", prop_string("Input file")), ("output", prop_string("Output file")),
                ("level", prop_integer("Compression level 1-9")),
            ], vec!["input"]) },
        ToolDefinition { name: "gz_decompress".into(), description: "Gzip decompress a file".into(),
            input_schema: schema_object(vec![
                ("input", prop_string("Input .gz file")), ("output", prop_string("Output file")),
            ], vec!["input"]) },
        ToolDefinition { name: "bz2_compress".into(), description: "Bzip2 compress a file".into(),
            input_schema: schema_object(vec![
                ("input", prop_string("Input file")), ("output", prop_string("Output file")),
            ], vec!["input"]) },
        ToolDefinition { name: "bz2_decompress".into(), description: "Bzip2 decompress a file".into(),
            input_schema: schema_object(vec![
                ("input", prop_string("Input .bz2 file")), ("output", prop_string("Output file")),
            ], vec!["input"]) },
        ToolDefinition { name: "xz_compress".into(), description: "XZ/LZMA compress a file".into(),
            input_schema: schema_object(vec![
                ("input", prop_string("Input file")), ("output", prop_string("Output file")),
            ], vec!["input"]) },
        ToolDefinition { name: "xz_decompress".into(), description: "XZ decompress a file".into(),
            input_schema: schema_object(vec![
                ("input", prop_string("Input .xz file")), ("output", prop_string("Output file")),
            ], vec!["input"]) },
        ToolDefinition { name: "zstd_compress".into(), description: "Zstandard compress a file".into(),
            input_schema: schema_object(vec![
                ("input", prop_string("Input file")), ("output", prop_string("Output file")),
                ("level", prop_integer("Compression level 1-22")),
            ], vec!["input"]) },
        ToolDefinition { name: "zstd_decompress".into(), description: "Zstandard decompress a file".into(),
            input_schema: schema_object(vec![
                ("input", prop_string("Input .zst file")), ("output", prop_string("Output file")),
            ], vec!["input"]) },
        ToolDefinition { name: "archive_info".into(), description: "Get archive info (format, size, file count)".into(),
            input_schema: schema_object(vec![("path", prop_string("Archive path"))], vec!["path"]) },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "zip_create" => Some(zip_create(args)), "zip_extract" => Some(zip_extract(args)),
        "zip_list" => Some(zip_list(args)), "tar_create" => Some(tar_create(args)),
        "tar_extract" => Some(tar_extract(args)), "tar_list" => Some(tar_list(args)),
        "gz_compress" => Some(gz_compress(args)), "gz_decompress" => Some(gz_decompress(args)),
        "bz2_compress" => Some(bz2_compress(args)), "bz2_decompress" => Some(bz2_decompress(args)),
        "xz_compress" => Some(xz_compress(args)), "xz_decompress" => Some(xz_decompress(args)),
        "zstd_compress" => Some(zstd_compress(args)), "zstd_decompress" => Some(zstd_decompress(args)),
        "archive_info" => Some(archive_info(args)),
        _ => None,
    }
}

fn zip_create(args: &Value) -> CallToolResult {
    let output = match arg_str(args, "output") { Ok(o) => o, Err(e) => return CallToolResult::error(e) };
    let files = match args.get("files").and_then(|v| v.as_array()) { Some(f) => f, None => return CallToolResult::error("Missing files".into()) };
    
    let file = match fs::File::create(output) { Ok(f) => f, Err(e) => return CallToolResult::error(format!("{}", e)) };
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut count = 0;
    
    for f in files {
        if let Some(path_str) = f.as_str() {
            let path = Path::new(path_str);
            if path.is_file() {
                if let Ok(data) = fs::read(path) {
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    let _ = zip.start_file(name.to_string(), options);
                    let _ = zip.write_all(&data);
                    count += 1;
                }
            } else if path.is_dir() {
                for entry in walkdir::WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
                    if entry.file_type().is_file() {
                        if let Ok(data) = fs::read(entry.path()) {
                            let rel = entry.path().strip_prefix(path).unwrap_or(entry.path());
                            let _ = zip.start_file(rel.display().to_string(), options);
                            let _ = zip.write_all(&data);
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    let _ = zip.finish();
    CallToolResult::text(format!("Created {} with {} files", output, count))
}

fn zip_extract(args: &Value) -> CallToolResult {
    let archive = match arg_str(args, "archive") { Ok(a) => a, Err(e) => return CallToolResult::error(e) };
    let output = arg_str_opt(args, "output").unwrap_or(".");
    let file = match fs::File::open(archive) { Ok(f) => f, Err(e) => return CallToolResult::error(format!("{}", e)) };
    let mut zip = match zip::ZipArchive::new(file) { Ok(z) => z, Err(e) => return CallToolResult::error(format!("{}", e)) };
    let _ = fs::create_dir_all(output);
    let mut count = 0;
    for i in 0..zip.len() {
        if let Ok(mut entry) = zip.by_index(i) {
            let outpath = Path::new(output).join(entry.mangled_name());
            if entry.is_dir() { let _ = fs::create_dir_all(&outpath); }
            else {
                if let Some(parent) = outpath.parent() { let _ = fs::create_dir_all(parent); }
                if let Ok(mut outfile) = fs::File::create(&outpath) {
                    let _ = std::io::copy(&mut entry, &mut outfile);
                    count += 1;
                }
            }
        }
    }
    CallToolResult::text(format!("Extracted {} files to {}", count, output))
}

fn zip_list(args: &Value) -> CallToolResult {
    let archive = match arg_str(args, "archive") { Ok(a) => a, Err(e) => return CallToolResult::error(e) };
    let file = match fs::File::open(archive) { Ok(f) => f, Err(e) => return CallToolResult::error(format!("{}", e)) };
    let zip = match zip::ZipArchive::new(file) { Ok(z) => z, Err(e) => return CallToolResult::error(format!("{}", e)) };
    let mut entries = Vec::new();
    for i in 0..zip.len() {
        if let Ok(entry) = zip.by_index_raw(i) {
            entries.push(serde_json::json!({
                "name": entry.name(), "size": entry.size(), "compressed": entry.compressed_size(),
                "is_dir": entry.is_dir(),
            }));
        }
    }
    CallToolResult::text(serde_json::json!({"count": entries.len(), "files": entries}).to_string())
}

fn tar_create(args: &Value) -> CallToolResult {
    let output = match arg_str(args, "output") { Ok(o) => o, Err(e) => return CallToolResult::error(e) };
    let files = match args.get("files").and_then(|v| v.as_array()) { Some(f) => f, None => return CallToolResult::error("Missing files".into()) };
    let compression = arg_str_opt(args, "compression").unwrap_or("gz");

    let file = match fs::File::create(output) { Ok(f) => f, Err(e) => return CallToolResult::error(format!("{}", e)) };
    let writer: Box<dyn Write> = match compression {
        "gz" => Box::new(flate2::write::GzEncoder::new(file, flate2::Compression::default())),
        "bz2" => Box::new(bzip2::write::BzEncoder::new(file, bzip2::Compression::default())),
        "zst" => Box::new(zstd::stream::write::Encoder::new(file, 3).unwrap()),
        _ => Box::new(file),
    };
    let mut tar = tar::Builder::new(writer);
    let mut count = 0;
    for f in files {
        if let Some(path_str) = f.as_str() {
            let path = Path::new(path_str);
            if path.is_file() {
                let _ = tar.append_path(path);
                count += 1;
            } else if path.is_dir() {
                let name = path.file_name().unwrap_or_default();
                let _ = tar.append_dir_all(name, path);
                count += 1;
            }
        }
    }
    let _ = tar.finish();
    CallToolResult::text(format!("Created {} with {} entries ({})", output, count, compression))
}

fn tar_extract(args: &Value) -> CallToolResult {
    let archive = match arg_str(args, "archive") { Ok(a) => a, Err(e) => return CallToolResult::error(e) };
    let output = arg_str_opt(args, "output").unwrap_or(".");
    let _ = fs::create_dir_all(output);
    let file = match fs::File::open(archive) { Ok(f) => f, Err(e) => return CallToolResult::error(format!("{}", e)) };
    
    let ext = Path::new(archive).extension().unwrap_or_default().to_string_lossy().to_lowercase();
    let reader: Box<dyn Read> = match ext.as_str() {
        "gz" | "tgz" => Box::new(flate2::read::GzDecoder::new(file)),
        "bz2" | "tbz2" => Box::new(bzip2::read::BzDecoder::new(file)),
        "zst" | "tzst" => Box::new(zstd::stream::read::Decoder::new(file).unwrap()),
        _ => Box::new(file),
    };
    let mut tar = tar::Archive::new(reader);
    match tar.unpack(output) {
        Ok(_) => CallToolResult::text(format!("Extracted to {}", output)),
        Err(e) => CallToolResult::error(format!("Extract failed: {}", e)),
    }
}

fn tar_list(args: &Value) -> CallToolResult {
    let archive = match arg_str(args, "archive") { Ok(a) => a, Err(e) => return CallToolResult::error(e) };
    let file = match fs::File::open(archive) { Ok(f) => f, Err(e) => return CallToolResult::error(format!("{}", e)) };
    let ext = Path::new(archive).extension().unwrap_or_default().to_string_lossy().to_lowercase();
    let reader: Box<dyn Read> = match ext.as_str() {
        "gz" | "tgz" => Box::new(flate2::read::GzDecoder::new(file)),
        "bz2" => Box::new(bzip2::read::BzDecoder::new(file)),
        "zst" => Box::new(zstd::stream::read::Decoder::new(file).unwrap()),
        _ => Box::new(file),
    };
    let mut tar = tar::Archive::new(reader);
    let mut entries = Vec::new();
    if let Ok(iter) = tar.entries() {
        for entry in iter.filter_map(|e| e.ok()) {
            entries.push(serde_json::json!({
                "path": entry.path().ok().map(|p| p.display().to_string()),
                "size": entry.size(),
            }));
        }
    }
    CallToolResult::text(serde_json::json!({"count": entries.len(), "files": entries}).to_string())
}

fn gz_compress(args: &Value) -> CallToolResult {
    let input = match arg_str(args, "input") { Ok(i) => i, Err(e) => return CallToolResult::error(e) };
    let output = arg_str_opt(args, "output").map(|s| s.to_string()).unwrap_or_else(|| format!("{}.gz", input));
    let level = arg_i64(args, "level").unwrap_or(6) as u32;
    match fs::read(input) {
        Ok(data) => {
            let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::new(level));
            let _ = encoder.write_all(&data);
            match encoder.finish() {
                Ok(compressed) => match fs::write(&output, &compressed) {
                    Ok(_) => CallToolResult::text(format!("Compressed {} -> {} ({} -> {} bytes)", input, output, data.len(), compressed.len())),
                    Err(e) => CallToolResult::error(format!("{}", e)),
                },
                Err(e) => CallToolResult::error(format!("{}", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn gz_decompress(args: &Value) -> CallToolResult {
    let input = match arg_str(args, "input") { Ok(i) => i, Err(e) => return CallToolResult::error(e) };
    let output = arg_str_opt(args, "output").map(|s| s.to_string()).unwrap_or_else(|| input.trim_end_matches(".gz").to_string());
    match fs::read(input) {
        Ok(data) => {
            let mut decoder = flate2::read::GzDecoder::new(&data[..]);
            let mut decompressed = Vec::new();
            match decoder.read_to_end(&mut decompressed) {
                Ok(_) => match fs::write(&output, &decompressed) {
                    Ok(_) => CallToolResult::text(format!("Decompressed {} -> {} ({} bytes)", input, output, decompressed.len())),
                    Err(e) => CallToolResult::error(format!("{}", e)),
                },
                Err(e) => CallToolResult::error(format!("{}", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn bz2_compress(args: &Value) -> CallToolResult {
    let input = match arg_str(args, "input") { Ok(i) => i, Err(e) => return CallToolResult::error(e) };
    let output = arg_str_opt(args, "output").map(|s| s.to_string()).unwrap_or_else(|| format!("{}.bz2", input));
    match fs::read(input) {
        Ok(data) => {
            let mut encoder = bzip2::write::BzEncoder::new(Vec::new(), bzip2::Compression::default());
            let _ = encoder.write_all(&data);
            match encoder.finish() {
                Ok(compressed) => match fs::write(&output, &compressed) {
                    Ok(_) => CallToolResult::text(format!("Compressed {} -> {}", input, output)),
                    Err(e) => CallToolResult::error(format!("{}", e)),
                },
                Err(e) => CallToolResult::error(format!("{}", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn bz2_decompress(args: &Value) -> CallToolResult {
    let input = match arg_str(args, "input") { Ok(i) => i, Err(e) => return CallToolResult::error(e) };
    let output = arg_str_opt(args, "output").map(|s| s.to_string()).unwrap_or_else(|| input.trim_end_matches(".bz2").to_string());
    match fs::read(input) {
        Ok(data) => {
            let mut decoder = bzip2::read::BzDecoder::new(&data[..]);
            let mut decompressed = Vec::new();
            match decoder.read_to_end(&mut decompressed) {
                Ok(_) => match fs::write(&output, &decompressed) {
                    Ok(_) => CallToolResult::text(format!("Decompressed {} -> {}", input, output)),
                    Err(e) => CallToolResult::error(format!("{}", e)),
                },
                Err(e) => CallToolResult::error(format!("{}", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn xz_compress(args: &Value) -> CallToolResult {
    let input = match arg_str(args, "input") { Ok(i) => i, Err(e) => return CallToolResult::error(e) };
    let output = arg_str_opt(args, "output").map(|s| s.to_string()).unwrap_or_else(|| format!("{}.xz", input));
    match fs::read(input) {
        Ok(data) => {
            let mut compressed = Vec::new();
            let mut encoder = xz2::write::XzEncoder::new(&mut compressed, 6);
            let _ = encoder.write_all(&data);
            let _ = encoder.finish();
            match fs::write(&output, &compressed) {
                Ok(_) => CallToolResult::text(format!("XZ compressed {} -> {}", input, output)),
                Err(e) => CallToolResult::error(format!("{}", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn xz_decompress(args: &Value) -> CallToolResult {
    let input = match arg_str(args, "input") { Ok(i) => i, Err(e) => return CallToolResult::error(e) };
    let output = arg_str_opt(args, "output").map(|s| s.to_string()).unwrap_or_else(|| input.trim_end_matches(".xz").to_string());
    match fs::read(input) {
        Ok(data) => {
            let mut decoder = xz2::read::XzDecoder::new(&data[..]);
            let mut decompressed = Vec::new();
            match decoder.read_to_end(&mut decompressed) {
                Ok(_) => match fs::write(&output, &decompressed) {
                    Ok(_) => CallToolResult::text(format!("XZ decompressed {} -> {}", input, output)),
                    Err(e) => CallToolResult::error(format!("{}", e)),
                },
                Err(e) => CallToolResult::error(format!("{}", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn zstd_compress(args: &Value) -> CallToolResult {
    let input = match arg_str(args, "input") { Ok(i) => i, Err(e) => return CallToolResult::error(e) };
    let output = arg_str_opt(args, "output").map(|s| s.to_string()).unwrap_or_else(|| format!("{}.zst", input));
    let level = arg_i64(args, "level").unwrap_or(3) as i32;
    match fs::read(input) {
        Ok(data) => {
            match zstd::encode_all(&data[..], level) {
                Ok(compressed) => match fs::write(&output, &compressed) {
                    Ok(_) => CallToolResult::text(format!("Zstd compressed {} -> {} ({} -> {} bytes)", input, output, data.len(), compressed.len())),
                    Err(e) => CallToolResult::error(format!("{}", e)),
                },
                Err(e) => CallToolResult::error(format!("{}", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn zstd_decompress(args: &Value) -> CallToolResult {
    let input = match arg_str(args, "input") { Ok(i) => i, Err(e) => return CallToolResult::error(e) };
    let output = arg_str_opt(args, "output").map(|s| s.to_string()).unwrap_or_else(|| input.trim_end_matches(".zst").to_string());
    match fs::read(input) {
        Ok(data) => {
            match zstd::decode_all(&data[..]) {
                Ok(decompressed) => match fs::write(&output, &decompressed) {
                    Ok(_) => CallToolResult::text(format!("Zstd decompressed {} -> {} ({} bytes)", input, output, decompressed.len())),
                    Err(e) => CallToolResult::error(format!("{}", e)),
                },
                Err(e) => CallToolResult::error(format!("{}", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn archive_info(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let ext = Path::new(path).extension().unwrap_or_default().to_string_lossy().to_lowercase();
    let size = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let format = match ext.as_str() {
        "zip" => "ZIP", "tar" => "TAR", "gz" | "tgz" => "GZIP/TAR",
        "bz2" | "tbz2" => "BZIP2/TAR", "xz" | "txz" => "XZ/TAR",
        "zst" | "tzst" => "ZSTD/TAR", "7z" => "7-Zip", "rar" => "RAR",
        _ => "Unknown",
    };
    CallToolResult::text(serde_json::json!({
        "path": path, "format": format, "size": size,
        "size_human": format!("{:.1} MB", size as f64 / 1_048_576.0),
    }).to_string())
}
