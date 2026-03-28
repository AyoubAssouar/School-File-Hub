use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64, run_cmd};
use serde_json::Value;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition { name: "image_info".into(), description: "Get image file info (dimensions, format, size)".into(),
            input_schema: schema_object(vec![("path", prop_string("Image file path"))], vec!["path"]) },
        ToolDefinition { name: "image_resize".into(), description: "Resize an image".into(),
            input_schema: schema_object(vec![("path", prop_string("Input image")), ("output", prop_string("Output path")),
                ("width", prop_integer("New width")), ("height", prop_integer("New height")),
                ("preserve_ratio", prop_boolean("Preserve aspect ratio"))], vec!["path", "output"]) },
        ToolDefinition { name: "image_convert".into(), description: "Convert image format".into(),
            input_schema: schema_object(vec![("path", prop_string("Input image")), ("output", prop_string("Output path")),
                ("format", prop_string_enum("Format", &["png", "jpg", "webp", "bmp", "gif", "tiff"]))], vec!["path", "output"]) },
        ToolDefinition { name: "image_crop".into(), description: "Crop an image".into(),
            input_schema: schema_object(vec![("path", prop_string("Input image")), ("output", prop_string("Output")),
                ("x", prop_integer("X")), ("y", prop_integer("Y")), ("width", prop_integer("Width")), ("height", prop_integer("Height"))], vec!["path", "output", "x", "y", "width", "height"]) },
        ToolDefinition { name: "image_rotate".into(), description: "Rotate an image".into(),
            input_schema: schema_object(vec![("path", prop_string("Input")), ("output", prop_string("Output")),
                ("degrees", prop_integer("Rotation degrees (90, 180, 270)"))], vec!["path", "output", "degrees"]) },
        ToolDefinition { name: "image_filter".into(), description: "Apply filter to image".into(),
            input_schema: schema_object(vec![("path", prop_string("Input")), ("output", prop_string("Output")),
                ("filter", prop_string_enum("Filter", &["blur", "sharpen", "grayscale", "invert", "brighten"]))], vec!["path", "output", "filter"]) },
        ToolDefinition { name: "image_thumbnail".into(), description: "Create a thumbnail".into(),
            input_schema: schema_object(vec![("path", prop_string("Input")), ("output", prop_string("Output")),
                ("size", prop_integer("Max dimension"))], vec!["path", "output"]) },
        ToolDefinition { name: "image_to_base64".into(), description: "Convert image to base64 string".into(),
            input_schema: schema_object(vec![("path", prop_string("Image file path"))], vec!["path"]) },
        ToolDefinition { name: "audio_info".into(), description: "Get audio file info".into(),
            input_schema: schema_object(vec![("path", prop_string("Audio file path"))], vec!["path"]) },
        ToolDefinition { name: "audio_generate_tone".into(), description: "Generate a WAV tone file".into(),
            input_schema: schema_object(vec![("output", prop_string("Output WAV file")),
                ("frequency", prop_integer("Frequency Hz")), ("duration_secs", prop_integer("Duration")),
                ("sample_rate", prop_integer("Sample rate (default 44100)"))], vec!["output"]) },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "image_info" => Some(image_info(args)), "image_resize" => Some(image_resize(args)),
        "image_convert" => Some(image_convert(args)), "image_crop" => Some(image_crop(args)),
        "image_rotate" => Some(image_rotate(args)), "image_filter" => Some(image_filter(args)),
        "image_thumbnail" => Some(image_thumbnail(args)),
        "image_to_base64" => Some(image_to_base64(args)),
        "audio_info" => Some(audio_info(args)),
        "audio_generate_tone" => Some(audio_generate_tone(args)),
        _ => None,
    }
}

fn image_info(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    match image::image_dimensions(path) {
        Ok((w, h)) => {
            let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
            let ext = std::path::Path::new(path).extension().unwrap_or_default().to_string_lossy().to_lowercase();
            CallToolResult::text(serde_json::json!({
                "path": path, "width": w, "height": h, "format": ext,
                "size": size, "megapixels": format!("{:.1}", (w as f64 * h as f64) / 1e6),
            }).to_string())
        }
        Err(e) => CallToolResult::error(format!("Failed to read image: {}", e)),
    }
}

fn image_resize(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let output = match arg_str(args, "output") { Ok(o) => o, Err(e) => return CallToolResult::error(e) };
    let width = arg_i64(args, "width").unwrap_or(0) as u32;
    let height = arg_i64(args, "height").unwrap_or(0) as u32;
    let preserve = arg_bool(args, "preserve_ratio", true);
    match image::open(path) {
        Ok(img) => {
            let resized = if preserve && width > 0 && height > 0 {
                img.resize(width, height, image::imageops::FilterType::Lanczos3)
            } else if width > 0 && height > 0 {
                img.resize_exact(width, height, image::imageops::FilterType::Lanczos3)
            } else if width > 0 {
                let ratio = width as f64 / img.width() as f64;
                let new_h = (img.height() as f64 * ratio) as u32;
                img.resize(width, new_h, image::imageops::FilterType::Lanczos3)
            } else {
                img
            };
            match resized.save(output) {
                Ok(_) => CallToolResult::text(format!("Resized to {}x{}: {}", resized.width(), resized.height(), output)),
                Err(e) => CallToolResult::error(format!("Save failed: {}", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("Open failed: {}", e)),
    }
}

fn image_convert(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let output = match arg_str(args, "output") { Ok(o) => o, Err(e) => return CallToolResult::error(e) };
    match image::open(path) {
        Ok(img) => match img.save(output) {
            Ok(_) => CallToolResult::text(format!("Converted {} -> {}", path, output)),
            Err(e) => CallToolResult::error(format!("Save failed: {}", e)),
        },
        Err(e) => CallToolResult::error(format!("Open failed: {}", e)),
    }
}

fn image_crop(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let output = match arg_str(args, "output") { Ok(o) => o, Err(e) => return CallToolResult::error(e) };
    let x = arg_i64(args, "x").unwrap_or(0) as u32;
    let y = arg_i64(args, "y").unwrap_or(0) as u32;
    let w = arg_i64(args, "width").unwrap_or(100) as u32;
    let h = arg_i64(args, "height").unwrap_or(100) as u32;
    match image::open(path) {
        Ok(mut img) => {
            let cropped = img.crop(x, y, w, h);
            match cropped.save(output) {
                Ok(_) => CallToolResult::text(format!("Cropped to {}x{}: {}", w, h, output)),
                Err(e) => CallToolResult::error(format!("{}", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn image_rotate(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let output = match arg_str(args, "output") { Ok(o) => o, Err(e) => return CallToolResult::error(e) };
    let degrees = arg_i64(args, "degrees").unwrap_or(90);
    match image::open(path) {
        Ok(img) => {
            let rotated = match degrees { 90 => img.rotate90(), 180 => img.rotate180(), 270 => img.rotate270(), _ => img.rotate90() };
            match rotated.save(output) {
                Ok(_) => CallToolResult::text(format!("Rotated {}deg: {}", degrees, output)),
                Err(e) => CallToolResult::error(format!("{}", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn image_filter(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let output = match arg_str(args, "output") { Ok(o) => o, Err(e) => return CallToolResult::error(e) };
    let filter = match arg_str(args, "filter") { Ok(f) => f, Err(e) => return CallToolResult::error(e) };
    match image::open(path) {
        Ok(img) => {
            let filtered = match filter {
                "blur" => img.blur(3.0),
                "sharpen" => img.unsharpen(1.5, 10),
                "grayscale" => image::DynamicImage::ImageLuma8(img.to_luma8()),
                "invert" => { let mut i = img; i.invert(); i },
                "brighten" => img.brighten(20),
                _ => img,
            };
            match filtered.save(output) {
                Ok(_) => CallToolResult::text(format!("Applied {} filter: {}", filter, output)),
                Err(e) => CallToolResult::error(format!("{}", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn image_thumbnail(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let output = match arg_str(args, "output") { Ok(o) => o, Err(e) => return CallToolResult::error(e) };
    let size = arg_i64(args, "size").unwrap_or(128) as u32;
    match image::open(path) {
        Ok(img) => {
            let thumb = img.thumbnail(size, size);
            match thumb.save(output) {
                Ok(_) => CallToolResult::text(format!("Thumbnail {}x{}: {}", thumb.width(), thumb.height(), output)),
                Err(e) => CallToolResult::error(format!("{}", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn image_to_base64(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    match std::fs::read(path) {
        Ok(data) => {
            use base64::Engine;
            let ext = std::path::Path::new(path).extension().unwrap_or_default().to_string_lossy().to_lowercase();
            let mime = match ext.as_str() { "png" => "image/png", "gif" => "image/gif", "webp" => "image/webp", _ => "image/jpeg" };
            let b64 = base64::engine::general_purpose::STANDARD.encode(&data);
            CallToolResult::text(serde_json::json!({"mime": mime, "base64": b64, "data_uri": format!("data:{};base64,{}", mime, b64)}).to_string())
        }
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn audio_info(args: &Value) -> CallToolResult {
    let path = match arg_str(args, "path") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let ext = std::path::Path::new(path).extension().unwrap_or_default().to_string_lossy().to_lowercase();
    if ext == "wav" {
        match hound::WavReader::open(path) {
            Ok(reader) => {
                let spec = reader.spec();
                let duration = reader.duration() as f64 / spec.sample_rate as f64;
                CallToolResult::text(serde_json::json!({
                    "path": path, "format": "WAV", "channels": spec.channels,
                    "sample_rate": spec.sample_rate, "bits_per_sample": spec.bits_per_sample,
                    "duration_secs": format!("{:.2}", duration),
                }).to_string())
            }
            Err(e) => CallToolResult::error(format!("{}", e)),
        }
    } else {
        let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        CallToolResult::text(serde_json::json!({"path": path, "format": ext, "size": size, "note": "Detailed info available for WAV files"}).to_string())
    }
}

fn audio_generate_tone(args: &Value) -> CallToolResult {
    let output = match arg_str(args, "output") { Ok(o) => o, Err(e) => return CallToolResult::error(e) };
    let freq = arg_i64(args, "frequency").unwrap_or(440) as f64;
    let duration = arg_i64(args, "duration_secs").unwrap_or(1) as f64;
    let sample_rate = arg_i64(args, "sample_rate").unwrap_or(44100) as u32;

    let spec = hound::WavSpec { channels: 1, sample_rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    match hound::WavWriter::create(output, spec) {
        Ok(mut writer) => {
            let num_samples = (sample_rate as f64 * duration) as u32;
            for i in 0..num_samples {
                let t = i as f64 / sample_rate as f64;
                let sample = (t * freq * 2.0 * std::f64::consts::PI).sin();
                let _ = writer.write_sample((sample * 32767.0) as i16);
            }
            let _ = writer.finalize();
            CallToolResult::text(format!("Generated {}Hz tone, {} seconds -> {}", freq, duration, output))
        }
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}
