use crate::protocol::*;
use crate::tools;
use anyhow::Result;
use serde_json::Value;
use std::io::{self, BufRead, Write};

pub struct McpServer {
    tools: Vec<ToolDefinition>,
}

impl McpServer {
    pub fn new() -> Self {
        let tools = tools::all_tool_definitions();
        eprintln!("[ultimate-mcp] Loaded {} tools", tools.len());
        Self { tools }
    }

    pub fn run(&self) -> Result<()> {
        let stdin = io::stdin();
        let stdout = io::stdout();
        let mut reader = stdin.lock();
        let mut writer = stdout.lock();
        let mut line = String::new();

        loop {
            line.clear();
            let bytes_read = reader.read_line(&mut line)?;
            if bytes_read == 0 {
                break; // EOF
            }

            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            match serde_json::from_str::<JsonRpcRequest>(trimmed) {
                Ok(request) => {
                    let response = self.handle_request(request);
                    if let Some(resp) = response {
                        let json = serde_json::to_string(&resp)?;
                        writeln!(writer, "{}", json)?;
                        writer.flush()?;
                    }
                }
                Err(e) => {
                    let resp = JsonRpcResponse::error(
                        None,
                        -32700,
                        format!("Parse error: {}", e),
                    );
                    let json = serde_json::to_string(&resp)?;
                    writeln!(writer, "{}", json)?;
                    writer.flush()?;
                }
            }
        }

        Ok(())
    }

    fn handle_request(&self, request: JsonRpcRequest) -> Option<JsonRpcResponse> {
        match request.method.as_str() {
            "initialize" => {
                let result = InitializeResult {
                    protocol_version: "2024-11-05".to_string(),
                    capabilities: ServerCapabilities {
                        tools: Some(ToolsCapability {
                            list_changed: false,
                        }),
                    },
                    server_info: ServerInfo {
                        name: "ultimate-mcp".to_string(),
                        version: env!("CARGO_PKG_VERSION").to_string(),
                    },
                };
                Some(JsonRpcResponse::success(
                    request.id,
                    serde_json::to_value(result).unwrap(),
                ))
            }
            "notifications/initialized" => None, // No response for notifications
            "tools/list" => {
                let result = ToolsListResult {
                    tools: self.tools.clone(),
                };
                Some(JsonRpcResponse::success(
                    request.id,
                    serde_json::to_value(result).unwrap(),
                ))
            }
            "tools/call" => {
                let params: CallToolParams = match request.params {
                    Some(p) => match serde_json::from_value(p) {
                        Ok(v) => v,
                        Err(e) => {
                            return Some(JsonRpcResponse::error(
                                request.id,
                                -32602,
                                format!("Invalid params: {}", e),
                            ));
                        }
                    },
                    None => {
                        return Some(JsonRpcResponse::error(
                            request.id,
                            -32602,
                            "Missing params".to_string(),
                        ));
                    }
                };

                let args = params.arguments.unwrap_or(Value::Object(serde_json::Map::new()));
                let result = tools::dispatch(&params.name, &args);
                Some(JsonRpcResponse::success(
                    request.id,
                    serde_json::to_value(result).unwrap(),
                ))
            }
            "ping" => {
                Some(JsonRpcResponse::success(request.id, serde_json::json!({})))
            }
            _ => {
                // Unknown methods that are notifications (no id) get ignored
                if request.id.is_none() {
                    None
                } else {
                    Some(JsonRpcResponse::error(
                        request.id,
                        -32601,
                        format!("Method not found: {}", request.method),
                    ))
                }
            }
        }
    }
}
