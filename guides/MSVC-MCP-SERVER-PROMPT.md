# Ready-to-Use Prompt: Build a Complete MSVC MCP Server

Copy everything below the line and paste it into Claude Desktop (or any AI assistant with file access).

---

## THE PROMPT

```
I need you to build a complete, production-ready MCP (Model Context Protocol) server in C++ that compiles with MSVC (Visual Studio 2026 Community Edition). This server will run as a stdio-based MCP server for Claude Desktop on Windows.

## Requirements

### Architecture
- Single-file C++ server (server.cpp) -- no external dependencies, no third-party JSON libraries
- Communicates over stdin/stdout using JSON-RPC 2.0 with Content-Length headers
- Must set stdin/stdout to binary mode (_setmode + _O_BINARY) to avoid Windows line-ending issues
- All debug/log output goes to stderr only -- stdout is exclusively for MCP protocol messages
- Must handle the full MCP lifecycle: initialize, notifications/initialized, tools/list, tools/call

### Tools to Implement (ALL of these)
1. **exec** -- Execute shell commands via _popen, return stdout + exit code
2. **read_file** -- Read a file's contents (text, binary-safe with base64 option)
3. **write_file** -- Write/overwrite a file with given content
4. **delete_file** -- Delete a file by path
5. **copy_file** -- Copy a file from source to destination
6. **move_file** -- Move/rename a file
7. **list_directory** -- List files and folders in a directory
8. **get_file_info** -- Get file size, dates, attributes
9. **sys_info** -- Computer name, OS version, CPU, RAM, username
10. **get_time** -- Current date/time in ISO 8601
11. **disk_info** -- Drive letters, total/free space
12. **network_info** -- IP addresses, adapters, hostname (use iphlpapi)
13. **process_list** -- List running processes with PID, name, memory usage
14. **process_kill** -- Kill a process by PID
15. **registry_read** -- Read a Windows registry value (HKLM, HKCU, etc.)
16. **registry_write** -- Write a Windows registry value
17. **registry_delete** -- Delete a registry key or value
18. **download_file** -- Download a file from a URL (use WinHTTP)
19. **window_list** -- List visible windows with titles and handles
20. **clipboard_get** -- Get current clipboard text
21. **clipboard_set** -- Set clipboard text
22. **screenshot** -- Take a screenshot, save as BMP/PNG, return the path
23. **env_get** -- Get an environment variable
24. **env_set** -- Set an environment variable for the server process
25. **service_list** -- List Windows services and their status
26. **find_files** -- Recursive file search by name/pattern in a directory

### JSON Handling
- Write a minimal inline JSON parser -- just enough to extract string/number/bool/object values by key
- Write a JSON builder that properly escapes strings (backslashes, quotes, newlines, tabs, control chars)
- No need for a full recursive parser -- MCP requests have a predictable structure

### Windows Libraries to Link (via #pragma comment)
- advapi32.lib (registry, services)
- user32.lib (windows, clipboard, screenshots)
- gdi32.lib (screenshot rendering)
- shell32.lib (shell operations)
- winhttp.lib (HTTP downloads)
- iphlpapi.lib (network adapter info)
- psapi.lib (process info)
- ole32.lib (COM for clipboard)

### Performance
- Use /O2 optimization flag
- Minimize allocations in the main loop
- Pre-allocate read buffers (at least 4096 bytes)
- The server must respond to tool calls in under 10ms for non-I/O tools

### Build System
Create a build.bat that:
1. Calls vcvarsall.bat for x64 from VS 2026 Community path
2. Deletes old .obj files (clean build every time)
3. Compiles with: cl.exe /O2 /EHsc /Fe:titan.exe server.cpp /link /SUBSYSTEM:CONSOLE
4. Reports success or failure

### Install System
Create an install.bat that:
1. Copies titan.exe to %LOCALAPPDATA%\Programs\TitanMCP\
2. Reads existing %APPDATA%\Claude\claude_desktop_config.json (if it exists)
3. Merges the "titan" entry into mcpServers without overwriting other existing servers
4. If no config exists, creates one with just the titan entry
5. Tells the user to restart Claude Desktop

### Error Handling
- Every tool must catch exceptions and return error messages instead of crashing
- If a tool gets invalid arguments, return a clear error in the MCP response (not an exception)
- The main loop must never crash -- wrap everything in try/catch
- If stdin reaches EOF, exit cleanly with code 0

### MCP Protocol Details
- Requests come as: Content-Length: <N>\r\n\r\n<JSON body of N bytes>
- Responses go as: Content-Length: <N>\r\n\r\n<JSON body of N bytes>  
- The initialize response must include: protocolVersion "2024-11-05", serverInfo with name and version, and capabilities with tools support
- Notifications (methods without "id") don't get responses -- just acknowledge and continue
- The tools/list response must include name, description, and inputSchema for every tool
- The tools/call response must include content array with type "text" entries

### File Layout
Write these files:
1. server.cpp -- The complete server (expect 500-800 lines)
2. build.bat -- The build script
3. install.bat -- The install script

Write ALL the code. Do not use placeholders, do not skip tools, do not say "similar to above." Every single tool must be fully implemented. Write the complete server.cpp in one go.
```

---

## How to Use This Prompt

1. Open Claude Desktop (make sure you have an AI assistant with file-writing MCP tools, or just ask it to output the code)
2. Paste the prompt above
3. The AI will generate three files: `server.cpp`, `build.bat`, `install.bat`
4. Save them to a folder (e.g., `C:\Users\YourName\Downloads\titan-mcp\`)
5. Open a **Developer Command Prompt for VS 2026** (search for it in Start menu)
6. Navigate to your folder: `cd C:\Users\YourName\Downloads\titan-mcp`
7. Run `build.bat`
8. If it compiles, run `install.bat`
9. Restart Claude Desktop
10. In Claude Desktop, the AI now has access to all Titan tools

## Troubleshooting Tips to Include

If the AI generates code that doesn't compile, tell it:

```
The build failed with this error: [paste the error here]

Fix server.cpp. Remember:
- Must have a main() function
- Must link all required Windows libraries via #pragma comment
- Must use _setmode for binary stdin/stdout
- All Win32 API calls must use the A (ANSI) versions, not W (wide char)
```

If the AI's file write gets truncated (common with very large files), tell it:

```
The file got truncated at line [X]. Write the rest of server.cpp starting from [last complete function]. 
Do NOT repeat what's already written -- just continue from where it cut off.
```

If the server compiles but Claude Desktop doesn't see it, check:

```
1. Is the path in claude_desktop_config.json correct? (use double backslashes in JSON paths)
2. Did you restart Claude Desktop after updating the config?
3. Open Task Manager -- is titan.exe running as a child process of Claude?
```
