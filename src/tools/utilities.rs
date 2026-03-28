use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64, arg_f64};
use serde_json::Value;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition { name: "math_eval".into(), description: "Evaluate a math expression".into(),
            input_schema: schema_object(vec![("expression", prop_string("Math expression (e.g., '2 + 3 * 4')"))], vec!["expression"]) },
        ToolDefinition { name: "math_convert".into(), description: "Convert between units".into(),
            input_schema: schema_object(vec![("value", prop_number("Value to convert")),
                ("from", prop_string("Source unit")), ("to", prop_string("Target unit"))], vec!["value", "from", "to"]) },
        ToolDefinition { name: "datetime_now".into(), description: "Get current date/time".into(),
            input_schema: schema_object(vec![("utc", prop_boolean("UTC (default) or local"))], vec![]) },
        ToolDefinition { name: "datetime_format".into(), description: "Format a timestamp".into(),
            input_schema: schema_object(vec![("timestamp", prop_integer("Unix timestamp")),
                ("format", prop_string("Format string (e.g., %Y-%m-%d %H:%M:%S)"))], vec!["timestamp"]) },
        ToolDefinition { name: "datetime_parse".into(), description: "Parse a date string to timestamp".into(),
            input_schema: schema_object(vec![("text", prop_string("Date string")),
                ("format", prop_string("Format string"))], vec!["text"]) },
        ToolDefinition { name: "datetime_diff".into(), description: "Calculate difference between two dates".into(),
            input_schema: schema_object(vec![("date1", prop_string("First date (ISO 8601)")),
                ("date2", prop_string("Second date (ISO 8601)"))], vec!["date1", "date2"]) },
        ToolDefinition { name: "datetime_add".into(), description: "Add duration to a date".into(),
            input_schema: schema_object(vec![("date", prop_string("Base date (ISO 8601)")),
                ("days", prop_integer("Days to add")), ("hours", prop_integer("Hours")),
                ("minutes", prop_integer("Minutes")), ("seconds", prop_integer("Seconds"))], vec!["date"]) },
        ToolDefinition { name: "regex_test".into(), description: "Test if text matches a regex".into(),
            input_schema: schema_object(vec![("text", prop_string("Text")), ("pattern", prop_string("Regex pattern"))], vec!["text", "pattern"]) },
        ToolDefinition { name: "regex_find".into(), description: "Find all regex matches".into(),
            input_schema: schema_object(vec![("text", prop_string("Text")), ("pattern", prop_string("Regex pattern"))], vec!["text", "pattern"]) },
        ToolDefinition { name: "regex_replace".into(), description: "Replace regex matches".into(),
            input_schema: schema_object(vec![("text", prop_string("Text")), ("pattern", prop_string("Pattern")),
                ("replacement", prop_string("Replacement"))], vec!["text", "pattern", "replacement"]) },
        ToolDefinition { name: "diff_text".into(), description: "Diff two texts".into(),
            input_schema: schema_object(vec![("text1", prop_string("First text")), ("text2", prop_string("Second text"))], vec!["text1", "text2"]) },
        ToolDefinition { name: "url_parse".into(), description: "Parse a URL into components".into(),
            input_schema: schema_object(vec![("url", prop_string("URL to parse"))], vec!["url"]) },
        ToolDefinition { name: "url_build".into(), description: "Build a URL from components".into(),
            input_schema: schema_object(vec![("scheme", prop_string("Scheme")), ("host", prop_string("Host")),
                ("port", prop_integer("Port")), ("path", prop_string("Path")),
                ("query", prop_string("Query string"))], vec!["host"]) },
        ToolDefinition { name: "html_escape".into(), description: "HTML escape text".into(),
            input_schema: schema_object(vec![("text", prop_string("Text"))], vec!["text"]) },
        ToolDefinition { name: "html_unescape".into(), description: "HTML unescape text".into(),
            input_schema: schema_object(vec![("text", prop_string("HTML text"))], vec!["text"]) },
        ToolDefinition { name: "color_convert".into(), description: "Convert between color formats".into(),
            input_schema: schema_object(vec![("color", prop_string("Color (hex, rgb, hsl)")),
                ("to", prop_string_enum("Target format", &["hex", "rgb", "hsl"]))], vec!["color"]) },
        ToolDefinition { name: "qrcode_generate".into(), description: "Generate QR code".into(),
            input_schema: schema_object(vec![("text", prop_string("Text to encode")),
                ("output", prop_string("Output file (PNG/SVG)")),
                ("size", prop_integer("Size in pixels"))], vec!["text"]) },
        ToolDefinition { name: "word_count".into(), description: "Count words, lines, characters".into(),
            input_schema: schema_object(vec![("text", prop_string("Text")), ("file", prop_string("File path"))], vec![]) },
        ToolDefinition { name: "text_transform".into(), description: "Transform text (uppercase, lowercase, etc)".into(),
            input_schema: schema_object(vec![("text", prop_string("Text")),
                ("transform", prop_string_enum("Transform", &["upper", "lower", "title", "reverse", "trim", "squeeze", "sort_lines", "unique_lines", "number_lines"]))], vec!["text", "transform"]) },
        ToolDefinition { name: "json_validate".into(), description: "Validate JSON".into(),
            input_schema: schema_object(vec![("text", prop_string("JSON text"))], vec!["text"]) },
        ToolDefinition { name: "yaml_validate".into(), description: "Validate YAML".into(),
            input_schema: schema_object(vec![("text", prop_string("YAML text"))], vec!["text"]) },
        ToolDefinition { name: "string_split".into(), description: "Split string by delimiter".into(),
            input_schema: schema_object(vec![("text", prop_string("Text")), ("delimiter", prop_string("Delimiter"))], vec!["text", "delimiter"]) },
        ToolDefinition { name: "string_join".into(), description: "Join array with delimiter".into(),
            input_schema: schema_object(vec![("parts", prop_array("Parts", prop_string_item())),
                ("delimiter", prop_string("Delimiter"))], vec!["parts"]) },
        ToolDefinition { name: "string_pad".into(), description: "Pad string to length".into(),
            input_schema: schema_object(vec![("text", prop_string("Text")), ("length", prop_integer("Target length")),
                ("char", prop_string("Pad character")), ("side", prop_string_enum("Side", &["left", "right", "both"]))], vec!["text", "length"]) },
        ToolDefinition { name: "string_repeat".into(), description: "Repeat string N times".into(),
            input_schema: schema_object(vec![("text", prop_string("Text")), ("count", prop_integer("Repeat count"))], vec!["text", "count"]) },
        ToolDefinition { name: "epoch_to_date".into(), description: "Convert epoch timestamp to date string".into(),
            input_schema: schema_object(vec![("epoch", prop_integer("Unix timestamp"))], vec!["epoch"]) },
        ToolDefinition { name: "date_to_epoch".into(), description: "Convert date string to epoch".into(),
            input_schema: schema_object(vec![("date", prop_string("Date string (ISO 8601)"))], vec!["date"]) },
        ToolDefinition { name: "number_format".into(), description: "Format number (commas, decimals, scientific)".into(),
            input_schema: schema_object(vec![("number", prop_number("Number")),
                ("format", prop_string_enum("Format", &["commas", "scientific", "binary", "octal", "hex"]))], vec!["number"]) },
        ToolDefinition { name: "text_stats".into(), description: "Get text statistics".into(),
            input_schema: schema_object(vec![("text", prop_string("Text to analyze"))], vec!["text"]) },
        ToolDefinition { name: "slug_generate".into(), description: "Generate URL-safe slug from text".into(),
            input_schema: schema_object(vec![("text", prop_string("Text"))], vec!["text"]) },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "math_eval" => Some(math_eval(args)), "math_convert" => Some(math_convert(args)),
        "datetime_now" => Some(datetime_now(args)), "datetime_format" => Some(datetime_format(args)),
        "datetime_parse" => Some(datetime_parse(args)), "datetime_diff" => Some(datetime_diff(args)),
        "datetime_add" => Some(datetime_add(args)),
        "regex_test" => Some(regex_test(args)), "regex_find" => Some(regex_find(args)),
        "regex_replace" => Some(regex_replace(args)), "diff_text" => Some(diff_text(args)),
        "url_parse" => Some(url_parse(args)), "url_build" => Some(url_build(args)),
        "html_escape" => Some(html_escape(args)), "html_unescape" => Some(html_unescape(args)),
        "color_convert" => Some(color_convert(args)), "qrcode_generate" => Some(qrcode_generate(args)),
        "word_count" => Some(word_count(args)), "text_transform" => Some(text_transform(args)),
        "json_validate" => Some(json_validate(args)), "yaml_validate" => Some(yaml_validate(args)),
        "string_split" => Some(string_split(args)), "string_join" => Some(string_join(args)),
        "string_pad" => Some(string_pad(args)), "string_repeat" => Some(string_repeat(args)),
        "epoch_to_date" => Some(epoch_to_date(args)), "date_to_epoch" => Some(date_to_epoch(args)),
        "number_format" => Some(number_format(args)), "text_stats" => Some(text_stats(args)),
        "slug_generate" => Some(slug_generate(args)),
        _ => None,
    }
}

fn math_eval(args: &Value) -> CallToolResult {
    let expr = match arg_str(args, "expression") { Ok(e) => e, Err(e) => return CallToolResult::error(e) };
    // Simple expression evaluator
    let result = eval_simple(expr);
    match result {
        Ok(val) => CallToolResult::text(serde_json::json!({"expression": expr, "result": val}).to_string()),
        Err(e) => CallToolResult::error(format!("Eval error: {}", e)),
    }
}

fn eval_simple(expr: &str) -> Result<f64, String> {
    // Use bc or python for evaluation
    match super::run_cmd("python3", &["-c", &format!("print({})", expr)]) {
        Ok(o) => o.trim().parse::<f64>().map_err(|e| e.to_string()),
        Err(_) => match super::run_cmd("bc", &["-l"]) {
            Ok(o) => o.trim().parse::<f64>().map_err(|e| e.to_string()),
            Err(e) => Err(e),
        }
    }
}

fn math_convert(args: &Value) -> CallToolResult {
    let value = match arg_f64(args, "value") { Some(v) => v, None => return CallToolResult::error("Missing value".into()) };
    let from = match arg_str(args, "from") { Ok(f) => f, Err(e) => return CallToolResult::error(e) };
    let to = match arg_str(args, "to") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    
    // Convert to base unit, then to target
    let in_base = to_base(value, from);
    let result = from_base(in_base, to);
    CallToolResult::text(serde_json::json!({"value": value, "from": from, "to": to, "result": result}).to_string())
}

fn to_base(v: f64, unit: &str) -> f64 {
    match unit {
        "mm" => v / 1000.0, "cm" => v / 100.0, "m" => v, "km" => v * 1000.0,
        "inch" | "in" => v * 0.0254, "foot" | "ft" => v * 0.3048, "yard" | "yd" => v * 0.9144, "mile" | "mi" => v * 1609.34,
        "mg" => v / 1e6, "g" => v / 1000.0, "kg" => v, "ton" => v * 1000.0,
        "oz" => v * 0.0283495, "lb" => v * 0.453592,
        "C" | "celsius" => v, "F" | "fahrenheit" => (v - 32.0) * 5.0 / 9.0, "K" | "kelvin" => v - 273.15,
        "ms" => v / 1000.0, "s" | "sec" => v, "min" => v * 60.0, "h" | "hour" => v * 3600.0, "day" => v * 86400.0,
        "byte" | "B" => v, "KB" => v * 1024.0, "MB" => v * 1048576.0, "GB" => v * 1073741824.0, "TB" => v * 1099511627776.0,
        _ => v,
    }
}

fn from_base(v: f64, unit: &str) -> f64 {
    match unit {
        "mm" => v * 1000.0, "cm" => v * 100.0, "m" => v, "km" => v / 1000.0,
        "inch" | "in" => v / 0.0254, "foot" | "ft" => v / 0.3048, "yard" | "yd" => v / 0.9144, "mile" | "mi" => v / 1609.34,
        "mg" => v * 1e6, "g" => v * 1000.0, "kg" => v, "ton" => v / 1000.0,
        "oz" => v / 0.0283495, "lb" => v / 0.453592,
        "C" | "celsius" => v, "F" | "fahrenheit" => v * 9.0 / 5.0 + 32.0, "K" | "kelvin" => v + 273.15,
        "ms" => v * 1000.0, "s" | "sec" => v, "min" => v / 60.0, "h" | "hour" => v / 3600.0, "day" => v / 86400.0,
        "byte" | "B" => v, "KB" => v / 1024.0, "MB" => v / 1048576.0, "GB" => v / 1073741824.0, "TB" => v / 1099511627776.0,
        _ => v,
    }
}

fn datetime_now(args: &Value) -> CallToolResult {
    let utc = arg_bool(args, "utc", true);
    if utc {
        let now = chrono::Utc::now();
        CallToolResult::text(serde_json::json!({"iso": now.to_rfc3339(), "epoch": now.timestamp(), "date": now.format("%Y-%m-%d").to_string(), "time": now.format("%H:%M:%S").to_string()}).to_string())
    } else {
        let now = chrono::Local::now();
        CallToolResult::text(serde_json::json!({"iso": now.to_rfc3339(), "epoch": now.timestamp(), "date": now.format("%Y-%m-%d").to_string(), "time": now.format("%H:%M:%S").to_string()}).to_string())
    }
}

fn datetime_format(args: &Value) -> CallToolResult {
    let ts = match arg_i64(args, "timestamp") { Some(t) => t, None => return CallToolResult::error("Missing timestamp".into()) };
    let fmt = arg_str_opt(args, "format").unwrap_or("%Y-%m-%d %H:%M:%S");
    match chrono::DateTime::from_timestamp(ts, 0) {
        Some(dt) => CallToolResult::text(dt.format(fmt).to_string()),
        None => CallToolResult::error("Invalid timestamp".into()),
    }
}

fn datetime_parse(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    match chrono::DateTime::parse_from_rfc3339(text) {
        Ok(dt) => CallToolResult::text(serde_json::json!({"epoch": dt.timestamp(), "iso": dt.to_rfc3339()}).to_string()),
        Err(_) => match chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S") {
            Ok(dt) => CallToolResult::text(serde_json::json!({"epoch": dt.and_utc().timestamp(), "parsed": dt.to_string()}).to_string()),
            Err(e) => CallToolResult::error(format!("Parse error: {}", e)),
        }
    }
}

fn datetime_diff(args: &Value) -> CallToolResult {
    let d1 = match arg_str(args, "date1") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    let d2 = match arg_str(args, "date2") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    let dt1 = chrono::DateTime::parse_from_rfc3339(d1).map(|d| d.timestamp());
    let dt2 = chrono::DateTime::parse_from_rfc3339(d2).map(|d| d.timestamp());
    match (dt1, dt2) {
        (Ok(t1), Ok(t2)) => {
            let diff = (t2 - t1).unsigned_abs();
            CallToolResult::text(serde_json::json!({
                "seconds": diff, "minutes": diff / 60, "hours": diff / 3600,
                "days": diff / 86400,
            }).to_string())
        }
        _ => CallToolResult::error("Invalid date format. Use ISO 8601.".into()),
    }
}

fn datetime_add(args: &Value) -> CallToolResult {
    let date = match arg_str(args, "date") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    match chrono::DateTime::parse_from_rfc3339(date) {
        Ok(dt) => {
            let days = arg_i64(args, "days").unwrap_or(0);
            let hours = arg_i64(args, "hours").unwrap_or(0);
            let minutes = arg_i64(args, "minutes").unwrap_or(0);
            let seconds = arg_i64(args, "seconds").unwrap_or(0);
            let duration = chrono::Duration::seconds(days * 86400 + hours * 3600 + minutes * 60 + seconds);
            let result = dt + duration;
            CallToolResult::text(serde_json::json!({"result": result.to_rfc3339(), "epoch": result.timestamp()}).to_string())
        }
        Err(e) => CallToolResult::error(format!("Invalid date: {}", e)),
    }
}

fn regex_test(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let pattern = match arg_str(args, "pattern") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    match regex::Regex::new(pattern) {
        Ok(re) => CallToolResult::text(serde_json::json!({"matches": re.is_match(text), "pattern": pattern}).to_string()),
        Err(e) => CallToolResult::error(format!("Invalid regex: {}", e)),
    }
}

fn regex_find(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let pattern = match arg_str(args, "pattern") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    match regex::Regex::new(pattern) {
        Ok(re) => {
            let matches: Vec<Value> = re.find_iter(text).map(|m| serde_json::json!({"match": m.as_str(), "start": m.start(), "end": m.end()})).collect();
            CallToolResult::text(serde_json::json!({"count": matches.len(), "matches": matches}).to_string())
        }
        Err(e) => CallToolResult::error(format!("Invalid regex: {}", e)),
    }
}

fn regex_replace(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let pattern = match arg_str(args, "pattern") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    let replacement = match arg_str(args, "replacement") { Ok(r) => r, Err(e) => return CallToolResult::error(e) };
    match regex::Regex::new(pattern) {
        Ok(re) => CallToolResult::text(re.replace_all(text, replacement).to_string()),
        Err(e) => CallToolResult::error(format!("Invalid regex: {}", e)),
    }
}

fn diff_text(args: &Value) -> CallToolResult {
    let t1 = match arg_str(args, "text1") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let t2 = match arg_str(args, "text2") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let diff = similar::TextDiff::from_lines(t1, t2);
    CallToolResult::text(diff.unified_diff().to_string())
}

fn url_parse(args: &Value) -> CallToolResult {
    let url_str = match arg_str(args, "url") { Ok(u) => u, Err(e) => return CallToolResult::error(e) };
    match url::Url::parse(url_str) {
        Ok(url) => CallToolResult::text(serde_json::json!({
            "scheme": url.scheme(), "host": url.host_str(), "port": url.port(),
            "path": url.path(), "query": url.query(), "fragment": url.fragment(),
            "username": url.username(),
        }).to_string()),
        Err(e) => CallToolResult::error(format!("Invalid URL: {}", e)),
    }
}

fn url_build(args: &Value) -> CallToolResult {
    let scheme = arg_str_opt(args, "scheme").unwrap_or("https");
    let host = match arg_str(args, "host") { Ok(h) => h, Err(e) => return CallToolResult::error(e) };
    let port = arg_i64(args, "port");
    let path = arg_str_opt(args, "path").unwrap_or("/");
    let query = arg_str_opt(args, "query");
    let mut url = format!("{}://{}", scheme, host);
    if let Some(p) = port { url.push_str(&format!(":{}", p)); }
    url.push_str(path);
    if let Some(q) = query { url.push_str(&format!("?{}", q)); }
    CallToolResult::text(serde_json::json!({"url": url}).to_string())
}

fn html_escape(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let escaped = text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;");
    CallToolResult::text(escaped)
}

fn html_unescape(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let unescaped = text.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'");
    CallToolResult::text(unescaped)
}

fn color_convert(args: &Value) -> CallToolResult {
    let color = match arg_str(args, "color") { Ok(c) => c, Err(e) => return CallToolResult::error(e) };
    let to = arg_str_opt(args, "to").unwrap_or("hex");
    // Parse hex color
    let (r, g, b) = if color.starts_with('#') {
        let hex = color.trim_start_matches('#');
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
        (r, g, b)
    } else { (0, 0, 0) };
    
    match to {
        "rgb" => CallToolResult::text(serde_json::json!({"r": r, "g": g, "b": b, "css": format!("rgb({}, {}, {})", r, g, b)}).to_string()),
        "hsl" => {
            let (h, s, l) = rgb_to_hsl(r, g, b);
            CallToolResult::text(serde_json::json!({"h": h, "s": s, "l": l, "css": format!("hsl({}, {}%, {}%)", h, s, l)}).to_string())
        }
        _ => CallToolResult::text(serde_json::json!({"hex": format!("#{:02x}{:02x}{:02x}", r, g, b), "r": r, "g": g, "b": b}).to_string()),
    }
}

fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (u16, u8, u8) {
    let r = r as f64 / 255.0; let g = g as f64 / 255.0; let b = b as f64 / 255.0;
    let max = r.max(g).max(b); let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if (max - min).abs() < f64::EPSILON { return (0, 0, (l * 100.0) as u8); }
    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let h = if (max - r).abs() < f64::EPSILON { (g - b) / d + if g < b { 6.0 } else { 0.0 } }
        else if (max - g).abs() < f64::EPSILON { (b - r) / d + 2.0 }
        else { (r - g) / d + 4.0 };
    ((h * 60.0) as u16, (s * 100.0) as u8, (l * 100.0) as u8)
}

fn qrcode_generate(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let output = arg_str_opt(args, "output");
    match qrcode::QrCode::new(text.as_bytes()) {
        Ok(code) => {
            let svg = code.render::<qrcode::render::svg::Color>().build();
            if let Some(out) = output {
                match std::fs::write(out, &svg) {
                    Ok(_) => CallToolResult::text(format!("QR code saved to {}", out)),
                    Err(e) => CallToolResult::error(format!("{}", e)),
                }
            } else {
                // Return as terminal art
                let art = code.render::<char>().quiet_zone(false).module_dimensions(2, 1).build();
                CallToolResult::text(art)
            }
        }
        Err(e) => CallToolResult::error(format!("QR error: {}", e)),
    }
}

fn word_count(args: &Value) -> CallToolResult {
    let text = arg_str_opt(args, "text").map(|t| t.to_string())
        .or_else(|| arg_str_opt(args, "file").and_then(|f| std::fs::read_to_string(f).ok()));
    match text {
        Some(t) => CallToolResult::text(serde_json::json!({
            "characters": t.len(), "words": t.split_whitespace().count(),
            "lines": t.lines().count(), "bytes": t.as_bytes().len(),
        }).to_string()),
        None => CallToolResult::error("Provide text or file".into()),
    }
}

fn text_transform(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let transform = match arg_str(args, "transform") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let result = match transform {
        "upper" => text.to_uppercase(),
        "lower" => text.to_lowercase(),
        "title" => text.split_whitespace().map(|w| { let mut c = w.chars(); match c.next() { Some(f) => f.to_uppercase().to_string() + &c.as_str().to_lowercase(), None => String::new() } }).collect::<Vec<_>>().join(" "),
        "reverse" => text.chars().rev().collect(),
        "trim" => text.trim().to_string(),
        "squeeze" => { let mut prev = '\0'; text.chars().filter(|&c| { let keep = c != prev || !c.is_whitespace(); prev = c; keep }).collect() },
        "sort_lines" => { let mut lines: Vec<&str> = text.lines().collect(); lines.sort(); lines.join("\n") },
        "unique_lines" => { let mut seen = std::collections::HashSet::new(); text.lines().filter(|l| seen.insert(*l)).collect::<Vec<_>>().join("\n") },
        "number_lines" => text.lines().enumerate().map(|(i, l)| format!("{}: {}", i + 1, l)).collect::<Vec<_>>().join("\n"),
        _ => text.to_string(),
    };
    CallToolResult::text(result)
}

fn json_validate(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    match serde_json::from_str::<Value>(text) {
        Ok(_) => CallToolResult::text(serde_json::json!({"valid": true}).to_string()),
        Err(e) => CallToolResult::text(serde_json::json!({"valid": false, "error": e.to_string()}).to_string()),
    }
}

fn yaml_validate(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    match serde_yaml::from_str::<Value>(text) {
        Ok(_) => CallToolResult::text(serde_json::json!({"valid": true}).to_string()),
        Err(e) => CallToolResult::text(serde_json::json!({"valid": false, "error": e.to_string()}).to_string()),
    }
}

fn string_split(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let delim = match arg_str(args, "delimiter") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    let parts: Vec<&str> = text.split(delim).collect();
    CallToolResult::text(serde_json::json!({"parts": parts, "count": parts.len()}).to_string())
}

fn string_join(args: &Value) -> CallToolResult {
    let parts = match args.get("parts").and_then(|v| v.as_array()) { Some(p) => p, None => return CallToolResult::error("Missing parts".into()) };
    let delim = arg_str_opt(args, "delimiter").unwrap_or(",");
    let strs: Vec<&str> = parts.iter().filter_map(|v| v.as_str()).collect();
    CallToolResult::text(strs.join(delim))
}

fn string_pad(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let length = match arg_i64(args, "length") { Some(l) => l as usize, None => return CallToolResult::error("Missing length".into()) };
    let ch = arg_str_opt(args, "char").unwrap_or(" ").chars().next().unwrap_or(' ');
    let side = arg_str_opt(args, "side").unwrap_or("right");
    let pad_len = length.saturating_sub(text.len());
    let result = match side {
        "left" => format!("{}{}", ch.to_string().repeat(pad_len), text),
        "both" => format!("{}{}{}", ch.to_string().repeat(pad_len / 2), text, ch.to_string().repeat((pad_len + 1) / 2)),
        _ => format!("{}{}", text, ch.to_string().repeat(pad_len)),
    };
    CallToolResult::text(result)
}

fn string_repeat(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let count = match arg_i64(args, "count") { Some(c) => c as usize, None => return CallToolResult::error("Missing count".into()) };
    CallToolResult::text(text.repeat(count))
}

fn epoch_to_date(args: &Value) -> CallToolResult {
    let epoch = match arg_i64(args, "epoch") { Some(e) => e, None => return CallToolResult::error("Missing epoch".into()) };
    match chrono::DateTime::from_timestamp(epoch, 0) {
        Some(dt) => CallToolResult::text(serde_json::json!({"iso": dt.to_rfc3339(), "human": dt.format("%Y-%m-%d %H:%M:%S UTC").to_string()}).to_string()),
        None => CallToolResult::error("Invalid timestamp".into()),
    }
}

fn date_to_epoch(args: &Value) -> CallToolResult {
    let date = match arg_str(args, "date") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    match chrono::DateTime::parse_from_rfc3339(date) {
        Ok(dt) => CallToolResult::text(serde_json::json!({"epoch": dt.timestamp()}).to_string()),
        Err(e) => CallToolResult::error(format!("Parse error: {}. Use ISO 8601 format.", e)),
    }
}

fn number_format(args: &Value) -> CallToolResult {
    let num = match arg_f64(args, "number") { Some(n) => n, None => return CallToolResult::error("Missing number".into()) };
    let format = arg_str_opt(args, "format").unwrap_or("commas");
    let result = match format {
        "scientific" => format!("{:e}", num),
        "binary" => format!("{:b}", num as i64),
        "octal" => format!("{:o}", num as i64),
        "hex" => format!("{:x}", num as i64),
        _ => {
            let s = format!("{:.2}", num);
            let parts: Vec<&str> = s.split('.').collect();
            let int_part = parts[0];
            let chars: Vec<char> = int_part.chars().rev().collect();
            let formatted: String = chars.chunks(3).map(|c| c.iter().collect::<String>()).collect::<Vec<_>>().join(",").chars().rev().collect();
            if parts.len() > 1 { format!("{}.{}", formatted, parts[1]) } else { formatted }
        }
    };
    CallToolResult::text(serde_json::json!({"formatted": result, "format": format}).to_string())
}

fn text_stats(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let words: Vec<&str> = text.split_whitespace().collect();
    let sentences = text.matches('.').count() + text.matches('!').count() + text.matches('?').count();
    let paragraphs = text.split("\n\n").count();
    let avg_word_len = if words.is_empty() { 0.0 } else { words.iter().map(|w| w.len()).sum::<usize>() as f64 / words.len() as f64 };
    CallToolResult::text(serde_json::json!({
        "characters": text.len(), "characters_no_spaces": text.chars().filter(|c| !c.is_whitespace()).count(),
        "words": words.len(), "sentences": sentences, "paragraphs": paragraphs,
        "lines": text.lines().count(), "avg_word_length": format!("{:.1}", avg_word_len),
    }).to_string())
}

fn slug_generate(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let slug: String = text.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect::<String>()
        .split('-').filter(|s| !s.is_empty()).collect::<Vec<_>>().join("-");
    CallToolResult::text(serde_json::json!({"slug": slug}).to_string())
}
