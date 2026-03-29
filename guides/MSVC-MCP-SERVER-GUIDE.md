# How to Build an MCP Server with MSVC (Visual Studio 2026 Community)

## A Plain-English Guide for Beginners

---

## Table of Contents

1. [What Even Is an MCP Server?](#what-even-is-an-mcp-server)
2. [Why C++ and MSVC?](#why-c-and-msvc)
3. [The Big Picture (Architecture)](#the-big-picture-architecture)
4. [Prerequisites](#prerequisites)
5. [Step-by-Step Breakdown](#step-by-step-breakdown)
6. [The Code Structure Explained](#the-code-structure-explained)
7. [Building It](#building-it)
8. [Installing It into Claude Desktop](#installing-it-into-claude-desktop)
9. [Common Pitfalls](#common-pitfalls)
10. [The Prompt to Build It](#the-prompt-to-build-it)

---

## What Even Is an MCP Server?

MCP stands for **Model Context Protocol**. Think of it like this:

- Claude (the AI) lives inside Claude Desktop
- Claude is smart, but it can't touch your computer -- it can't run commands, read files, or check your system info
- An **MCP server** is a small program that runs on YOUR machine and gives Claude "hands"
- Claude talks to your MCP server over **stdin/stdout** (basically, text piped back and forth)
- The MCP server receives requests like "run this command" or "read this file" and sends back results

**The protocol is JSON-RPC 2.0 over stdio.** That means:
- Claude sends a JSON message to your server's stdin
- Your server processes it and writes a JSON response to stdout
- That's literally it. It's just JSON in, JSON out.

### Real-World Analogy

Imagine Claude is a brain in a jar. The MCP server is a robot body you plug the brain into. The brain says "move left hand" (JSON request), the body moves the hand and reports back "done, hand moved" (JSON response).

---

## Why C++ and MSVC?

You could write an MCP server in Python, Node.js, Rust, whatever. But C++ with MSVC gives you:

- **Speed**: Native compiled code, no interpreter overhead. Your server responds in microseconds.
- **Low memory**: A C++ MCP server uses like 2-5 MB of RAM. A Node.js one uses 50-100 MB.
- **Windows-native**: Direct access to Win32 APIs -- registry, processes, services, screenshots, everything.
- **No runtime dependencies**: The .exe just works. No "install Node" or "install Python" first.

MSVC (Microsoft Visual C++) is the compiler that comes with Visual Studio. We use `cl.exe` directly from a Developer Command Prompt -- no need to open the full Visual Studio IDE.

---

## The Big Picture (Architecture)

```
+------------------+         stdin (JSON-RPC)        +------------------+
|                  | ------------------------------> |                  |
|  Claude Desktop  |                                 |  Your MCP Server |
|  (the AI)        | <------------------------------ |  (titan.exe)     |
|                  |         stdout (JSON-RPC)       |                  |
+------------------+                                 +------------------+
                                                            |
                                                            | calls Win32 APIs
                                                            v
                                                     +------------------+
                                                     |  Your Computer   |
                                                     |  (files, shell,  |
                                                     |   registry, etc) |
                                                     +------------------+
```

### The MCP Lifecycle

1. Claude Desktop launches your .exe as a child process
2. Your server sends an `initialize` response (tells Claude what tools are available)
3. Claude sends `tools/list` -- your server responds with all available tools
4. Claude sends `tools/call` with a tool name and arguments -- your server executes it and responds
5. This loop continues until Claude Desktop closes the process

---

## Prerequisites

1. **Visual Studio 2026 Community Edition** (free) -- you need the "Desktop development with C++" workload installed
2. **Claude Desktop** installed and running
3. A text editor (VS Code, Notepad++, whatever)
4. Basic understanding of C++ (variables, functions, if/else, strings)

### Finding Your MSVC Path

After installing Visual Studio, your compiler lives somewhere like:

```
C:\Program Files\Microsoft Visual Studio\2026\Community\VC\Auxiliary\Build\vcvarsall.bat
```

The `vcvarsall.bat` script sets up all the environment variables so `cl.exe` works from the command line.

---

## Step-by-Step Breakdown

### Step 1: Understand the JSON-RPC Protocol

Every message between Claude and your server looks like this:

**Request from Claude:**
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "tools/call",
  "params": {
    "name": "exec",
    "arguments": {
      "command": "dir C:\\"
    }
  }
}
```

**Response from your server:**
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "content": [
      {
        "type": "text",
        "text": "Volume in drive C has no label..."
      }
    ]
  }
}
```

Messages are separated by `Content-Length: <number>\r\n\r\n` headers (like HTTP). This is how your server knows where one message ends and the next begins.

### Step 2: Set Up Your Project Structure

```
titan-mcp/
  server.cpp       <-- The entire server (single file for simplicity)
  build.bat        <-- Compiles with MSVC
  install.bat      <-- Copies exe + updates Claude config
```

### Step 3: Write the Core Server Loop

The heart of every MCP server is this loop:

```cpp
int main() {
    // Set stdin/stdout to binary mode (Windows line ending stuff)
    _setmode(_fileno(stdin), _O_BINARY);
    _setmode(_fileno(stdout), _O_BINARY);

    while (true) {
        // 1. Read Content-Length header from stdin
        std::string header = read_line();
        int content_length = parse_content_length(header);
        read_line(); // consume empty line

        // 2. Read the JSON body
        std::string body = read_bytes(content_length);

        // 3. Parse JSON, figure out what method was called
        auto request = parse_json(body);
        std::string method = request["method"];

        // 4. Handle the method
        std::string response;
        if (method == "initialize") {
            response = handle_initialize(request);
        } else if (method == "tools/list") {
            response = handle_tools_list(request);
        } else if (method == "tools/call") {
            response = handle_tools_call(request);
        }

        // 5. Send response back with Content-Length header
        send_response(response);
    }
}
```

That's it. That's the skeleton. Everything else is just implementing the individual tools.

### Step 4: Implement Tools

Each tool is basically a function that:
1. Takes some arguments (from the JSON params)
2. Does something on the system (Win32 API calls)
3. Returns a result string

**Example -- exec tool:**
```cpp
std::string tool_exec(const std::string& command) {
    // Use _popen to run a command and capture output
    FILE* pipe = _popen(command.c_str(), "r");
    if (!pipe) return "Error: failed to execute command";

    std::string result;
    char buffer[4096];
    while (fgets(buffer, sizeof(buffer), pipe)) {
        result += buffer;
    }

    int exit_code = _pclose(pipe);
    return result;
}
```

**Example -- read_file tool:**
```cpp
std::string tool_read_file(const std::string& path) {
    std::ifstream file(path, std::ios::binary);
    if (!file.is_open()) return "Error: cannot open file";

    std::string content((std::istreambuf_iterator<char>(file)),
                         std::istreambuf_iterator<char>());
    return content;
}
```

**Example -- sys_info tool (using Win32 API):**
```cpp
std::string tool_sys_info() {
    // Get computer name
    char computerName[256];
    DWORD size = sizeof(computerName);
    GetComputerNameA(computerName, &size);

    // Get OS version
    OSVERSIONINFOA osvi = { sizeof(osvi) };
    GetVersionExA(&osvi);

    // Get memory info
    MEMORYSTATUSEX mem = { sizeof(mem) };
    GlobalMemoryStatusEx(&mem);

    // Format and return
    std::string result;
    result += "Computer: " + std::string(computerName) + "\n";
    result += "OS: Windows " + std::to_string(osvi.dwMajorVersion) + "\n";
    result += "RAM: " + std::to_string(mem.ullTotalPhys / (1024*1024*1024)) + " GB\n";
    return result;
}
```

### Step 5: Register Tools in tools/list

When Claude asks for the tool list, you return JSON describing each tool:

```cpp
std::string handle_tools_list(/* ... */) {
    return R"({
        "jsonrpc": "2.0",
        "id": 1,
        "result": {
            "tools": [
                {
                    "name": "exec",
                    "description": "Execute a shell command",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "command": {
                                "type": "string",
                                "description": "The command to execute"
                            }
                        },
                        "required": ["command"]
                    }
                },
                {
                    "name": "read_file",
                    "description": "Read a file's contents",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "path": {
                                "type": "string",
                                "description": "Path to the file"
                            }
                        },
                        "required": ["path"]
                    }
                }
            ]
        }
    })";
}
```

### Step 6: Handle JSON Without External Libraries

Since we want zero dependencies, we write a minimal JSON parser. You don't need a full parser -- just enough to:
- Extract string values by key
- Build JSON response strings

A simple approach is string manipulation:

```cpp
// Extract a string value from JSON by key
std::string json_get_string(const std::string& json, const std::string& key) {
    std::string search = "\"" + key + "\"";
    size_t pos = json.find(search);
    if (pos == std::string::npos) return "";

    // Find the colon, then the opening quote of the value
    pos = json.find(':', pos);
    pos = json.find('"', pos);
    size_t end = json.find('"', pos + 1);

    return json.substr(pos + 1, end - pos - 1);
}
```

For production, you'd want something more robust, but this works for an MCP server where you control the input format.

---

## The Code Structure Explained

Here's how a complete server.cpp is organized:

```
[Lines 1-20]     #includes and #pragmas (link Windows libraries)
[Lines 20-80]    JSON helper functions (parse, build, escape)
[Lines 80-120]   MCP protocol I/O (read headers, send responses)
[Lines 120-180]  Tool: exec (run shell commands)
[Lines 180-220]  Tool: read_file / write_file
[Lines 220-260]  Tool: delete_file / copy_file / move_file
[Lines 260-300]  Tool: sys_info / get_time / disk_info
[Lines 300-350]  Tool: process_list / process_kill
[Lines 350-400]  Tool: registry_read / registry_write
[Lines 400-430]  Tool: download_file
[Lines 430-470]  Tool: network_info
[Lines 470-520]  Tool: window_list / screenshot
[Lines 520-560]  tools/list handler (returns all tool definitions)
[Lines 560-600]  tools/call dispatcher (routes to correct tool)
[Lines 600-650]  initialize handler + main() loop
```

### Key Windows Libraries You'll Link

```cpp
#pragma comment(lib, "advapi32.lib")   // Registry APIs
#pragma comment(lib, "user32.lib")     // Window/screenshot APIs
#pragma comment(lib, "gdi32.lib")      // Graphics (screenshots)
#pragma comment(lib, "shell32.lib")    // Shell operations
#pragma comment(lib, "winhttp.lib")    // HTTP downloads
#pragma comment(lib, "iphlpapi.lib")   // Network info
#pragma comment(lib, "psapi.lib")      // Process info
```

These `#pragma comment(lib, ...)` directives tell MSVC to link these libraries automatically -- no need to specify them in the build command.

---

## Building It

### build.bat

```bat
@echo off
:: Find and set up MSVC environment
call "C:\Program Files\Microsoft Visual Studio\2026\Community\VC\Auxiliary\Build\vcvarsall.bat" x64

:: Compile with optimizations
cl.exe /O2 /EHsc /Fe:titan.exe server.cpp /link /SUBSYSTEM:CONSOLE

echo Build complete!
```

**What the flags mean:**
- `/O2` -- Maximum speed optimization
- `/EHsc` -- Enable C++ exception handling
- `/Fe:titan.exe` -- Output filename
- `/SUBSYSTEM:CONSOLE` -- It's a console app (uses stdin/stdout)

### Running the build

Open a regular Command Prompt (not PowerShell) and run:
```
cd C:\path\to\titan-mcp
build.bat
```

If it works, you get `titan.exe`. If it fails, you'll see error messages -- usually missing includes or typos.

---

## Installing It into Claude Desktop

Claude Desktop reads its MCP config from:
```
%APPDATA%\Claude\claude_desktop_config.json
```

You need to add your server to the `mcpServers` section:

```json
{
  "mcpServers": {
    "titan": {
      "command": "C:\\Users\\YourName\\AppData\\Local\\Programs\\TitanMCP\\titan.exe",
      "args": []
    }
  }
}
```

### install.bat

```bat
@echo off
:: Copy the exe
mkdir "%LOCALAPPDATA%\Programs\TitanMCP" 2>nul
copy /Y titan.exe "%LOCALAPPDATA%\Programs\TitanMCP\titan.exe"

:: Tell user to update Claude config
echo.
echo titan.exe installed to %LOCALAPPDATA%\Programs\TitanMCP\
echo.
echo Add this to your claude_desktop_config.json:
echo {
echo   "mcpServers": {
echo     "titan": {
echo       "command": "%LOCALAPPDATA%\Programs\TitanMCP\titan.exe"
echo     }
echo   }
echo }
```

After updating the config, **restart Claude Desktop** and your MCP server will be available.

---

## Common Pitfalls

### 1. "unresolved external symbol _main"
Your `server.cpp` is missing a `main()` function. Or it has `main()` but you're compiling a different/old file. Delete all `.obj` files and rebuild clean.

### 2. Large file writes getting truncated
When writing the server code via tools/scripts, PowerShell heredocs and file writes can silently truncate. Use Python to write large files, or write in chunks.

### 3. stdin/stdout mode issues on Windows
Windows translates `\n` to `\r\n` by default. MCP protocol needs exact byte counts. Always set binary mode:
```cpp
_setmode(_fileno(stdin), _O_BINARY);
_setmode(_fileno(stdout), _O_BINARY);
```

### 4. JSON escaping
Backslashes in Windows paths (`C:\Users\...`) will break JSON if not escaped. Always escape `\` to `\\` and `"` to `\"` in your JSON string builder.

### 5. stderr for logging
MCP uses stdout for protocol messages. If you want to log debug info, write to stderr:
```cpp
fprintf(stderr, "DEBUG: received method %s\n", method.c_str());
```
Claude Desktop captures stderr as server logs.

---

## The Prompt to Build It

See the companion file: [MSVC-MCP-SERVER-PROMPT.md](./MSVC-MCP-SERVER-PROMPT.md)

This is a ready-to-use prompt you can paste into Claude Desktop (or any AI coding assistant) to have it generate the complete server for you.
