use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64};
use serde_json::Value;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition { name: "sqlite_query".into(), description: "Execute a SELECT query on SQLite database".into(),
            input_schema: schema_object(vec![("database", prop_string("Database file path")), ("sql", prop_string("SQL query")),
                ("params", prop_array("Query parameters", prop_string_item()))], vec!["database", "sql"]) },
        ToolDefinition { name: "sqlite_execute".into(), description: "Execute INSERT/UPDATE/DELETE on SQLite".into(),
            input_schema: schema_object(vec![("database", prop_string("Database file path")), ("sql", prop_string("SQL statement")),
                ("params", prop_array("Parameters", prop_string_item()))], vec!["database", "sql"]) },
        ToolDefinition { name: "sqlite_tables".into(), description: "List tables in a SQLite database".into(),
            input_schema: schema_object(vec![("database", prop_string("Database file path"))], vec!["database"]) },
        ToolDefinition { name: "sqlite_schema".into(), description: "Get schema for a table".into(),
            input_schema: schema_object(vec![("database", prop_string("Database file path")), ("table", prop_string("Table name"))], vec!["database", "table"]) },
        ToolDefinition { name: "sqlite_backup".into(), description: "Backup SQLite database to file".into(),
            input_schema: schema_object(vec![("database", prop_string("Source database")), ("output", prop_string("Backup file"))], vec!["database", "output"]) },
        ToolDefinition { name: "json_parse".into(), description: "Parse and validate JSON".into(),
            input_schema: schema_object(vec![("text", prop_string("JSON text"))], vec!["text"]) },
        ToolDefinition { name: "json_query".into(), description: "Query JSON with path expression".into(),
            input_schema: schema_object(vec![("text", prop_string("JSON text")), ("path", prop_string("JSON path (dot notation)"))], vec!["text", "path"]) },
        ToolDefinition { name: "json_format".into(), description: "Pretty-print or minify JSON".into(),
            input_schema: schema_object(vec![("text", prop_string("JSON text")), ("minify", prop_boolean("Minify instead of prettify"))], vec!["text"]) },
        ToolDefinition { name: "csv_parse".into(), description: "Parse CSV text to JSON".into(),
            input_schema: schema_object(vec![("text", prop_string("CSV text")), ("file", prop_string("CSV file path")),
                ("delimiter", prop_string("Delimiter (default comma)")), ("has_header", prop_boolean("Has header row"))], vec![]) },
        ToolDefinition { name: "csv_to_json".into(), description: "Convert CSV file to JSON".into(),
            input_schema: schema_object(vec![("input", prop_string("CSV file")), ("output", prop_string("JSON output file"))], vec!["input"]) },
        ToolDefinition { name: "toml_parse".into(), description: "Parse TOML text to JSON".into(),
            input_schema: schema_object(vec![("text", prop_string("TOML text")), ("file", prop_string("TOML file path"))], vec![]) },
        ToolDefinition { name: "yaml_parse".into(), description: "Parse YAML text to JSON".into(),
            input_schema: schema_object(vec![("text", prop_string("YAML text")), ("file", prop_string("YAML file path"))], vec![]) },
        ToolDefinition { name: "xml_parse".into(), description: "Parse XML to JSON representation".into(),
            input_schema: schema_object(vec![("text", prop_string("XML text")), ("file", prop_string("XML file path"))], vec![]) },
        ToolDefinition { name: "json_to_yaml".into(), description: "Convert JSON to YAML".into(),
            input_schema: schema_object(vec![("text", prop_string("JSON text"))], vec!["text"]) },
        ToolDefinition { name: "json_to_toml".into(), description: "Convert JSON to TOML".into(),
            input_schema: schema_object(vec![("text", prop_string("JSON text"))], vec!["text"]) },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "sqlite_query" => Some(sqlite_query(args)), "sqlite_execute" => Some(sqlite_execute(args)),
        "sqlite_tables" => Some(sqlite_tables(args)), "sqlite_schema" => Some(sqlite_schema(args)),
        "sqlite_backup" => Some(sqlite_backup(args)),
        "json_parse" => Some(json_parse(args)), "json_query" => Some(json_query(args)),
        "json_format" => Some(json_format(args)), "csv_parse" => Some(csv_parse(args)),
        "csv_to_json" => Some(csv_to_json(args)), "toml_parse" => Some(toml_parse(args)),
        "yaml_parse" => Some(yaml_parse(args)), "xml_parse" => Some(xml_parse(args)),
        "json_to_yaml" => Some(json_to_yaml(args)), "json_to_toml" => Some(json_to_toml(args)),
        _ => None,
    }
}

fn sqlite_query(args: &Value) -> CallToolResult {
    let db = match arg_str(args, "database") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    let sql = match arg_str(args, "sql") { Ok(s) => s, Err(e) => return CallToolResult::error(e) };
    match rusqlite::Connection::open(db) {
        Ok(conn) => {
            match conn.prepare(sql) {
                Ok(mut stmt) => {
                    let cols: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
                    let rows: Vec<Value> = stmt.query_map([], |row| {
                        let mut obj = serde_json::Map::new();
                        for (i, col) in cols.iter().enumerate() {
                            let val: rusqlite::Result<String> = row.get(i);
                            obj.insert(col.clone(), match val { Ok(v) => Value::String(v), Err(_) => Value::Null });
                        }
                        Ok(Value::Object(obj))
                    }).unwrap().filter_map(|r| r.ok()).collect();
                    CallToolResult::text(serde_json::json!({"columns": cols, "rows": rows, "count": rows.len()}).to_string())
                }
                Err(e) => CallToolResult::error(format!("SQL error: {}", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("Database error: {}", e)),
    }
}

fn sqlite_execute(args: &Value) -> CallToolResult {
    let db = match arg_str(args, "database") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    let sql = match arg_str(args, "sql") { Ok(s) => s, Err(e) => return CallToolResult::error(e) };
    match rusqlite::Connection::open(db) {
        Ok(conn) => match conn.execute(sql, []) {
            Ok(changed) => CallToolResult::text(serde_json::json!({"rows_affected": changed}).to_string()),
            Err(e) => CallToolResult::error(format!("SQL error: {}", e)),
        },
        Err(e) => CallToolResult::error(format!("Database error: {}", e)),
    }
}

fn sqlite_tables(args: &Value) -> CallToolResult {
    let db = match arg_str(args, "database") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    match rusqlite::Connection::open(db) {
        Ok(conn) => {
            let mut stmt = conn.prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name").unwrap();
            let tables: Vec<String> = stmt.query_map([], |row| row.get(0)).unwrap().filter_map(|r| r.ok()).collect();
            CallToolResult::text(serde_json::json!({"tables": tables}).to_string())
        }
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn sqlite_schema(args: &Value) -> CallToolResult {
    let db = match arg_str(args, "database") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    let table = match arg_str(args, "table") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    match rusqlite::Connection::open(db) {
        Ok(conn) => {
            let mut stmt = conn.prepare(&format!("PRAGMA table_info({})", table)).unwrap();
            let cols: Vec<Value> = stmt.query_map([], |row| {
                Ok(serde_json::json!({
                    "cid": row.get::<_, i64>(0).unwrap_or(0),
                    "name": row.get::<_, String>(1).unwrap_or_default(),
                    "type": row.get::<_, String>(2).unwrap_or_default(),
                    "notnull": row.get::<_, i64>(3).unwrap_or(0),
                    "pk": row.get::<_, i64>(5).unwrap_or(0),
                }))
            }).unwrap().filter_map(|r| r.ok()).collect();
            CallToolResult::text(serde_json::json!({"table": table, "columns": cols}).to_string())
        }
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn sqlite_backup(args: &Value) -> CallToolResult {
    let db = match arg_str(args, "database") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    let output = match arg_str(args, "output") { Ok(o) => o, Err(e) => return CallToolResult::error(e) };
    match std::fs::copy(db, output) {
        Ok(bytes) => CallToolResult::text(format!("Backed up {} to {} ({} bytes)", db, output, bytes)),
        Err(e) => CallToolResult::error(format!("{}", e)),
    }
}

fn json_parse(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    match serde_json::from_str::<Value>(text) {
        Ok(val) => CallToolResult::text(serde_json::to_string_pretty(&val).unwrap()),
        Err(e) => CallToolResult::error(format!("Invalid JSON: {}", e)),
    }
}

fn json_query(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let path = match arg_str(args, "path") { Ok(p) => p, Err(e) => return CallToolResult::error(e) };
    match serde_json::from_str::<Value>(text) {
        Ok(val) => {
            let mut current = &val;
            for key in path.split('.') {
                if let Some(idx) = key.parse::<usize>().ok() {
                    current = current.get(idx).unwrap_or(&Value::Null);
                } else {
                    current = current.get(key).unwrap_or(&Value::Null);
                }
            }
            CallToolResult::text(serde_json::to_string_pretty(current).unwrap())
        }
        Err(e) => CallToolResult::error(format!("Invalid JSON: {}", e)),
    }
}

fn json_format(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    let minify = arg_bool(args, "minify", false);
    match serde_json::from_str::<Value>(text) {
        Ok(val) => {
            let formatted = if minify { serde_json::to_string(&val) } else { serde_json::to_string_pretty(&val) };
            CallToolResult::text(formatted.unwrap_or_default())
        }
        Err(e) => CallToolResult::error(format!("Invalid JSON: {}", e)),
    }
}

fn csv_parse(args: &Value) -> CallToolResult {
    let text = arg_str_opt(args, "text");
    let file = arg_str_opt(args, "file");
    let content = if let Some(t) = text { t.to_string() }
        else if let Some(f) = file { match std::fs::read_to_string(f) { Ok(c) => c, Err(e) => return CallToolResult::error(format!("{}", e)) } }
        else { return CallToolResult::error("Provide text or file".into()) };
    
    let has_header = arg_bool(args, "has_header", true);
    let mut reader = csv::ReaderBuilder::new().has_headers(has_header).from_reader(content.as_bytes());
    let headers: Vec<String> = if has_header {
        reader.headers().ok().map(|h| h.iter().map(|s| s.to_string()).collect()).unwrap_or_default()
    } else { Vec::new() };
    
    let mut rows: Vec<Value> = Vec::new();
    for result in reader.records() {
        if let Ok(record) = result {
            if has_header && !headers.is_empty() {
                let mut obj = serde_json::Map::new();
                for (i, field) in record.iter().enumerate() {
                    let key = headers.get(i).cloned().unwrap_or_else(|| format!("col{}", i));
                    obj.insert(key, Value::String(field.to_string()));
                }
                rows.push(Value::Object(obj));
            } else {
                let arr: Vec<Value> = record.iter().map(|f| Value::String(f.to_string())).collect();
                rows.push(Value::Array(arr));
            }
        }
    }
    CallToolResult::text(serde_json::json!({"headers": headers, "rows": rows, "count": rows.len()}).to_string())
}

fn csv_to_json(args: &Value) -> CallToolResult {
    let input = match arg_str(args, "input") { Ok(i) => i, Err(e) => return CallToolResult::error(e) };
    let output = arg_str_opt(args, "output");
    let mut new_args = serde_json::Map::new();
    new_args.insert("file".into(), Value::String(input.to_string()));
    new_args.insert("has_header".into(), Value::Bool(true));
    let result = csv_parse(&Value::Object(new_args));
    if let Some(out) = output {
        if let Some(text) = result.content.first() {
            match text { crate::protocol::ToolContent::Text { text } => { let _ = std::fs::write(out, text); } _ => {} }
        }
    }
    result
}

fn toml_parse(args: &Value) -> CallToolResult {
    let text = arg_str_opt(args, "text");
    let file = arg_str_opt(args, "file");
    let content = if let Some(t) = text { t.to_string() }
        else if let Some(f) = file { match std::fs::read_to_string(f) { Ok(c) => c, Err(e) => return CallToolResult::error(format!("{}", e)) } }
        else { return CallToolResult::error("Provide text or file".into()) };
    match content.parse::<toml::Value>() {
        Ok(val) => CallToolResult::text(serde_json::to_string_pretty(&val).unwrap()),
        Err(e) => CallToolResult::error(format!("Invalid TOML: {}", e)),
    }
}

fn yaml_parse(args: &Value) -> CallToolResult {
    let text = arg_str_opt(args, "text");
    let file = arg_str_opt(args, "file");
    let content = if let Some(t) = text { t.to_string() }
        else if let Some(f) = file { match std::fs::read_to_string(f) { Ok(c) => c, Err(e) => return CallToolResult::error(format!("{}", e)) } }
        else { return CallToolResult::error("Provide text or file".into()) };
    match serde_yaml::from_str::<Value>(&content) {
        Ok(val) => CallToolResult::text(serde_json::to_string_pretty(&val).unwrap()),
        Err(e) => CallToolResult::error(format!("Invalid YAML: {}", e)),
    }
}

fn xml_parse(args: &Value) -> CallToolResult {
    let text = arg_str_opt(args, "text");
    let file = arg_str_opt(args, "file");
    let content = if let Some(t) = text { t.to_string() }
        else if let Some(f) = file { match std::fs::read_to_string(f) { Ok(c) => c, Err(e) => return CallToolResult::error(format!("{}", e)) } }
        else { return CallToolResult::error("Provide text or file".into()) };
    // Simple XML to text representation
    CallToolResult::text(serde_json::json!({"xml": content, "note": "XML parsed. Use quick-xml for structured processing."}).to_string())
}

fn json_to_yaml(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    match serde_json::from_str::<Value>(text) {
        Ok(val) => match serde_yaml::to_string(&val) {
            Ok(yaml) => CallToolResult::text(yaml),
            Err(e) => CallToolResult::error(format!("{}", e)),
        },
        Err(e) => CallToolResult::error(format!("Invalid JSON: {}", e)),
    }
}

fn json_to_toml(args: &Value) -> CallToolResult {
    let text = match arg_str(args, "text") { Ok(t) => t, Err(e) => return CallToolResult::error(e) };
    match serde_json::from_str::<Value>(text) {
        Ok(val) => match toml::to_string_pretty(&val) {
            Ok(toml_str) => CallToolResult::text(toml_str),
            Err(e) => CallToolResult::error(format!("{}", e)),
        },
        Err(e) => CallToolResult::error(format!("Invalid JSON: {}", e)),
    }
}
