mod protocol;
mod server;
mod tools;

fn main() {
    eprintln!("[ultimate-mcp] Starting Ultimate MCP Server v{}", env!("CARGO_PKG_VERSION"));
    let server = server::McpServer::new();
    if let Err(e) = server.run() {
        eprintln!("[ultimate-mcp] Fatal error: {}", e);
        std::process::exit(1);
    }
}
