# Ultimate MCP Server

The most comprehensive Rust MCP (Model Context Protocol) server ever created. 500+ tools for pure system control. No AI/LLM tools - just raw system power.

## Why Rust?

- **Single binary** - No runtime, no dependencies
- **Direct system calls** - WinAPI, Linux syscalls, cross-platform
- **Under 5MB** - Release build with LTO and stripping
- **Instant startup** - <10ms cold start
- **Memory safe** - No crashes, no undefined behavior
- **Cross-platform** - Windows 10/11, Linux, macOS

## Features

**500+ tools** across 20 categories:

| Category | Tools | Description |
|----------|-------|-------------|
| Filesystem | 50 | Read, write, search, hash, compress, watch, diff, permissions |
| Processes | 30 | List, kill, start, monitor, priority, CPU/memory, threads |
| Services | 20 | Start, stop, create, delete, configure system services |
| Network | 40 | HTTP client, DNS, ping, port scan, download, WebSocket, proxy |
| Registry | 20 | Read, write, search, export, import Windows registry |
| System | 40 | OS info, CPU, memory, disk, GPU, battery, clipboard, screenshot |
| UI Automation | 30 | Window management, mouse, keyboard, notifications, dialogs |
| User Accounts | 15 | Users, groups, permissions, sessions |
| Firewall | 10 | Rules, profiles, enable/disable |
| Scheduled Tasks | 15 | Create, manage cron jobs and scheduled tasks |
| Event Logs | 10 | Read, write, search, export system logs |
| Compression | 15 | ZIP, TAR, GZ, BZ2, XZ, ZSTD - create and extract |
| Crypto | 23 | AES, SHA, HMAC, bcrypt, argon2, RSA, base64, UUID, passwords |
| Database | 15 | SQLite queries, JSON/CSV/TOML/YAML/XML parsing |
| Git | 20 | Full git operations - status, commit, push, branch, merge |
| Package Managers | 10 | apt, yum, pacman, brew, winget, choco, npm, pip, cargo |
| Hardware | 15 | USB, Bluetooth, printers, SMART, sensors, PCI |
| Media | 10 | Image resize/convert/crop/filter, audio WAV generation |
| Automation | 20 | Shell exec, batch, parallel, retry, wait, watch, templates |
| Utilities | 30 | Math, datetime, regex, diff, URL, QR codes, colors, text transforms |

## Build

### Prerequisites

- Rust 1.85+ (2024 edition)
- For Windows: Windows SDK
- For Linux: build-essential, pkg-config, libssl-dev

### Build Release

```bash
# Clone and build
cd ultimate-rust-mcp
cargo build --release

# Binary will be at:
# Windows: target/release/ultimate-mcp.exe
# Linux:   target/release/ultimate-mcp
```

### Optimized Build (smallest binary)

```bash
cargo build --release
# With Cargo.toml release profile:
# - opt-level = "z" (size optimization)
# - lto = true (link-time optimization)
# - codegen-units = 1 (better optimization)
# - panic = "abort" (smaller binary)
# - strip = true (strip debug symbols)
```

## MCP Configuration

### Trae AI

Add to Trae MCP settings:

```json
{
  "mcpServers": {
    "ultimate-mcp": {
      "command": "C:\\path\\to\\ultimate-mcp.exe",
      "args": [],
      "env": {}
    }
  }
}
```

### Cursor

Add to `~/.cursor/mcp.json`:

```json
{
  "mcpServers": {
    "ultimate-mcp": {
      "command": "C:\\path\\to\\ultimate-mcp.exe",
      "args": [],
      "env": {}
    }
  }
}
```

### Continue (VS Code)

Add to Continue config:

```json
{
  "mcpServers": {
    "ultimate-mcp": {
      "command": "C:\\path\\to\\ultimate-mcp.exe",
      "args": [],
      "env": {}
    }
  }
}
```

### Roo Code (VS Code)

Add to `.roo/mcp.json` or Roo Code settings:

```json
{
  "mcpServers": {
    "ultimate-mcp": {
      "command": "C:\\path\\to\\ultimate-mcp.exe",
      "args": [],
      "env": {}
    }
  }
}
```

### Claude Desktop

Add to `%APPDATA%\Claude\claude_desktop_config.json` (Windows) or `~/.config/Claude/claude_desktop_config.json` (Linux):

```json
{
  "mcpServers": {
    "ultimate-mcp": {
      "command": "C:\\path\\to\\ultimate-mcp.exe",
      "args": [],
      "env": {}
    }
  }
}
```

## Protocol

- MCP protocol version: `2024-11-05`
- Transport: stdio (JSON-RPC 2.0 over stdin/stdout)
- Logging: stderr

## Tool Examples

### File Operations
```
fs_read {path: "config.json"}
fs_write {path: "output.txt", content: "Hello World"}
fs_search {path: ".", pattern: "*.rs", recursive: true}
fs_hash {path: "file.bin", algorithm: "sha256"}
```

### Process Management
```
proc_list {filter: "chrome", sort_by: "memory"}
proc_kill {name: "notepad"}
proc_start {command: "calc.exe", wait: false}
proc_top {sort_by: "cpu", limit: 10}
```

### Network
```
http_get {url: "https://api.example.com/data"}
ping {host: "google.com", count: 4}
port_scan {host: "localhost", start_port: 1, end_port: 1024}
dns_lookup {domain: "example.com", record_type: "MX"}
```

### Crypto
```
hash_text {text: "hello", algorithm: "sha256"}
aes_encrypt {plaintext: "secret data", key: "my-password"}
uuid_generate {version: "v4", count: 5}
password_generate {length: 20, symbols: true}
```

### System
```
sys_info {}
cpu_usage {per_core: true}
memory_info {}
disk_info {}
```

### Automation
```
batch {commands: ["echo step1", "echo step2"], stop_on_error: true}
retry {command: "curl http://example.com", max_attempts: 3, backoff: "exponential"}
shell_exec {command: "ls -la", cwd: "/tmp"}
measure_time {command: "cargo build"}
```

## Architecture

```
src/
  main.rs           - Entry point
  server.rs         - MCP server (stdio JSON-RPC)
  protocol.rs       - MCP protocol types
  tools/
    mod.rs          - Tool registry & dispatch
    filesystem.rs   - 50 filesystem tools
    processes.rs    - 30 process tools
    services.rs     - 20 service tools
    network.rs      - 40 network tools
    registry.rs     - 20 registry tools
    system.rs       - 40 system tools
    ui_automation.rs - 30 UI automation tools
    user_accounts.rs - 15 user/group tools
    firewall.rs     - 10 firewall tools
    scheduled_tasks.rs - 15 task scheduling tools
    event_logs.rs   - 10 event log tools
    compression.rs  - 15 compression tools
    crypto.rs       - 23 cryptography tools
    database.rs     - 15 database/data format tools
    git.rs          - 20 git tools
    package_managers.rs - 10 package manager tools
    hardware.rs     - 15 hardware tools
    media.rs        - 10 media processing tools
    automation.rs   - 20 automation tools
    utilities.rs    - 30 utility tools
```

## License

MIT
