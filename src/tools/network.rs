use crate::protocol::*;
use super::{arg_str, arg_str_opt, arg_bool, arg_i64, arg_u64, run_cmd};
use serde_json::Value;

pub fn definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition { name: "http_get".into(), description: "HTTP GET request".into(),
            input_schema: schema_object(vec![
                ("url", prop_string("URL")), ("headers", serde_json::json!({"type": "object", "description": "Headers"})),
                ("timeout_secs", prop_integer("Timeout in seconds")),
                ("follow_redirects", prop_boolean("Follow redirects (default true)")),
            ], vec!["url"]),
        },
        ToolDefinition { name: "http_post".into(), description: "HTTP POST request".into(),
            input_schema: schema_object(vec![
                ("url", prop_string("URL")), ("body", prop_string("Request body")),
                ("content_type", prop_string("Content-Type header")),
                ("headers", serde_json::json!({"type": "object", "description": "Headers"})),
                ("timeout_secs", prop_integer("Timeout")),
            ], vec!["url"]),
        },
        ToolDefinition { name: "http_put".into(), description: "HTTP PUT request".into(),
            input_schema: schema_object(vec![
                ("url", prop_string("URL")), ("body", prop_string("Request body")),
                ("content_type", prop_string("Content-Type")),
                ("headers", serde_json::json!({"type": "object", "description": "Headers"})),
            ], vec!["url"]),
        },
        ToolDefinition { name: "http_patch".into(), description: "HTTP PATCH request".into(),
            input_schema: schema_object(vec![
                ("url", prop_string("URL")), ("body", prop_string("Request body")),
                ("content_type", prop_string("Content-Type")),
                ("headers", serde_json::json!({"type": "object", "description": "Headers"})),
            ], vec!["url"]),
        },
        ToolDefinition { name: "http_delete".into(), description: "HTTP DELETE request".into(),
            input_schema: schema_object(vec![
                ("url", prop_string("URL")),
                ("headers", serde_json::json!({"type": "object", "description": "Headers"})),
            ], vec!["url"]),
        },
        ToolDefinition { name: "http_head".into(), description: "HTTP HEAD request (headers only)".into(),
            input_schema: schema_object(vec![("url", prop_string("URL"))], vec!["url"]),
        },
        ToolDefinition { name: "http_download".into(), description: "Download a file from URL".into(),
            input_schema: schema_object(vec![
                ("url", prop_string("URL to download")),
                ("output", prop_string("Output file path")),
                ("resume", prop_boolean("Resume partial download")),
            ], vec!["url", "output"]),
        },
        ToolDefinition { name: "dns_lookup".into(), description: "DNS lookup for a domain".into(),
            input_schema: schema_object(vec![
                ("domain", prop_string("Domain name")),
                ("record_type", prop_string_enum("Record type", &["A", "AAAA", "MX", "TXT", "NS", "SOA", "CNAME", "SRV", "PTR"])),
            ], vec!["domain"]),
        },
        ToolDefinition { name: "dns_reverse".into(), description: "Reverse DNS lookup (IP to hostname)".into(),
            input_schema: schema_object(vec![("ip", prop_string("IP address"))], vec!["ip"]),
        },
        ToolDefinition { name: "dns_flush".into(), description: "Flush DNS cache".into(),
            input_schema: schema_object(vec![], vec![]),
        },
        ToolDefinition { name: "ping".into(), description: "Ping a host".into(),
            input_schema: schema_object(vec![
                ("host", prop_string("Host or IP")),
                ("count", prop_integer("Number of pings (default 4)")),
                ("timeout_secs", prop_integer("Timeout per ping")),
            ], vec!["host"]),
        },
        ToolDefinition { name: "traceroute".into(), description: "Trace route to a host".into(),
            input_schema: schema_object(vec![
                ("host", prop_string("Destination host")),
                ("max_hops", prop_integer("Max hops (default 30)")),
            ], vec!["host"]),
        },
        ToolDefinition { name: "port_scan".into(), description: "Scan ports on a host".into(),
            input_schema: schema_object(vec![
                ("host", prop_string("Target host")),
                ("start_port", prop_integer("Start port (default 1)")),
                ("end_port", prop_integer("End port (default 1024)")),
                ("timeout_ms", prop_integer("Timeout per port in ms")),
                ("common_only", prop_boolean("Only scan common ports")),
            ], vec!["host"]),
        },
        ToolDefinition { name: "network_interfaces".into(), description: "List network interfaces".into(),
            input_schema: schema_object(vec![], vec![]),
        },
        ToolDefinition { name: "network_connections".into(), description: "List active network connections".into(),
            input_schema: schema_object(vec![
                ("state", prop_string_enum("Filter by state", &["all", "listening", "established", "time_wait"])),
                ("protocol", prop_string_enum("Protocol", &["all", "tcp", "udp"])),
            ], vec![]),
        },
        ToolDefinition { name: "network_stats".into(), description: "Get network statistics".into(),
            input_schema: schema_object(vec![], vec![]),
        },
        ToolDefinition { name: "public_ip".into(), description: "Get public IP address".into(),
            input_schema: schema_object(vec![
                ("ipv6", prop_boolean("Get IPv6 address")),
            ], vec![]),
        },
        ToolDefinition { name: "whois".into(), description: "WHOIS lookup for a domain".into(),
            input_schema: schema_object(vec![("domain", prop_string("Domain name"))], vec!["domain"]),
        },
        ToolDefinition { name: "arp_table".into(), description: "List ARP cache".into(),
            input_schema: schema_object(vec![], vec![]),
        },
        ToolDefinition { name: "route_table".into(), description: "List routing table".into(),
            input_schema: schema_object(vec![], vec![]),
        },
        ToolDefinition { name: "hosts_file_read".into(), description: "Read the hosts file".into(),
            input_schema: schema_object(vec![], vec![]),
        },
        ToolDefinition { name: "hosts_file_add".into(), description: "Add entry to hosts file".into(),
            input_schema: schema_object(vec![
                ("ip", prop_string("IP address")),
                ("hostname", prop_string("Hostname")),
            ], vec!["ip", "hostname"]),
        },
        ToolDefinition { name: "hosts_file_remove".into(), description: "Remove entry from hosts file".into(),
            input_schema: schema_object(vec![("hostname", prop_string("Hostname to remove"))], vec!["hostname"]),
        },
        ToolDefinition { name: "url_check".into(), description: "Check if a URL is reachable and get status".into(),
            input_schema: schema_object(vec![
                ("url", prop_string("URL to check")),
                ("timeout_secs", prop_integer("Timeout")),
            ], vec!["url"]),
        },
        ToolDefinition { name: "ssl_cert_info".into(), description: "Get SSL certificate info for a domain".into(),
            input_schema: schema_object(vec![("domain", prop_string("Domain name"))], vec!["domain"]),
        },
        ToolDefinition { name: "network_speed_test".into(), description: "Simple download speed test".into(),
            input_schema: schema_object(vec![
                ("url", prop_string("URL to download for testing (optional)")),
            ], vec![]),
        },
        ToolDefinition { name: "websocket_send".into(), description: "Send a message via WebSocket".into(),
            input_schema: schema_object(vec![
                ("url", prop_string("WebSocket URL (ws:// or wss://)")),
                ("message", prop_string("Message to send")),
                ("wait_response", prop_boolean("Wait for response")),
                ("timeout_secs", prop_integer("Timeout")),
            ], vec!["url", "message"]),
        },
        ToolDefinition { name: "ip_info".into(), description: "Get geolocation and info for an IP".into(),
            input_schema: schema_object(vec![("ip", prop_string("IP address (empty for own IP)"))], vec![]),
        },
        ToolDefinition { name: "http_serve".into(), description: "Get info about serving (not a running server)".into(),
            input_schema: schema_object(vec![
                ("directory", prop_string("Directory to serve")),
                ("port", prop_integer("Port number")),
            ], vec!["directory"]),
        },
        ToolDefinition { name: "network_bandwidth".into(), description: "Monitor network bandwidth usage".into(),
            input_schema: schema_object(vec![
                ("duration_secs", prop_integer("Monitoring duration in seconds")),
            ], vec![]),
        },
        ToolDefinition { name: "curl".into(), description: "Execute a curl-like request with full control".into(),
            input_schema: schema_object(vec![
                ("url", prop_string("URL")),
                ("method", prop_string_enum("HTTP method", &["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"])),
                ("body", prop_string("Request body")),
                ("headers", serde_json::json!({"type": "object", "description": "Headers map"})),
                ("auth_user", prop_string("Basic auth username")),
                ("auth_pass", prop_string("Basic auth password")),
                ("bearer_token", prop_string("Bearer token")),
                ("timeout_secs", prop_integer("Timeout")),
                ("follow_redirects", prop_boolean("Follow redirects")),
                ("insecure", prop_boolean("Skip TLS verification")),
            ], vec!["url"]),
        },
        ToolDefinition { name: "proxy_detect".into(), description: "Detect system proxy settings".into(),
            input_schema: schema_object(vec![], vec![]),
        },
        ToolDefinition { name: "network_latency".into(), description: "Measure network latency to multiple hosts".into(),
            input_schema: schema_object(vec![
                ("hosts", prop_array("List of hosts to ping", prop_string_item())),
                ("count", prop_integer("Pings per host")),
            ], vec!["hosts"]),
        },
        ToolDefinition { name: "port_check".into(), description: "Check if a specific port is open on a host".into(),
            input_schema: schema_object(vec![
                ("host", prop_string("Target host")),
                ("port", prop_integer("Port number")),
                ("timeout_ms", prop_integer("Timeout in ms")),
            ], vec!["host", "port"]),
        },
        ToolDefinition { name: "mac_lookup".into(), description: "Look up MAC address vendor".into(),
            input_schema: schema_object(vec![("mac", prop_string("MAC address"))], vec!["mac"]),
        },
        ToolDefinition { name: "http_headers".into(), description: "Get response headers for a URL".into(),
            input_schema: schema_object(vec![("url", prop_string("URL"))], vec!["url"]),
        },
        ToolDefinition { name: "network_dns_servers".into(), description: "List configured DNS servers".into(),
            input_schema: schema_object(vec![], vec![]),
        },
        ToolDefinition { name: "network_gateway".into(), description: "Get default gateway".into(),
            input_schema: schema_object(vec![], vec![]),
        },
        ToolDefinition { name: "network_hostname".into(), description: "Get or set system hostname".into(),
            input_schema: schema_object(vec![("hostname", prop_string("New hostname (omit to get current)"))], vec![]),
        },
    ]
}

pub fn dispatch(name: &str, args: &Value) -> Option<CallToolResult> {
    match name {
        "http_get" => Some(http_request(args, "GET")),
        "http_post" => Some(http_request(args, "POST")),
        "http_put" => Some(http_request(args, "PUT")),
        "http_patch" => Some(http_request(args, "PATCH")),
        "http_delete" => Some(http_request(args, "DELETE")),
        "http_head" => Some(http_request(args, "HEAD")),
        "http_download" => Some(http_download(args)),
        "dns_lookup" => Some(dns_lookup(args)),
        "dns_reverse" => Some(dns_reverse(args)),
        "dns_flush" => Some(dns_flush(args)),
        "ping" => Some(ping(args)),
        "traceroute" => Some(traceroute(args)),
        "port_scan" => Some(port_scan(args)),
        "network_interfaces" => Some(network_interfaces(args)),
        "network_connections" => Some(network_connections(args)),
        "network_stats" => Some(network_stats(args)),
        "public_ip" => Some(public_ip(args)),
        "whois" => Some(whois(args)),
        "arp_table" => Some(arp_table(args)),
        "route_table" => Some(route_table(args)),
        "hosts_file_read" => Some(hosts_file_read(args)),
        "hosts_file_add" => Some(hosts_file_add(args)),
        "hosts_file_remove" => Some(hosts_file_remove(args)),
        "url_check" => Some(url_check(args)),
        "ssl_cert_info" => Some(ssl_cert_info(args)),
        "network_speed_test" => Some(network_speed_test(args)),
        "websocket_send" => Some(websocket_send(args)),
        "ip_info" => Some(ip_info(args)),
        "http_serve" => Some(http_serve(args)),
        "network_bandwidth" => Some(network_bandwidth(args)),
        "curl" => Some(http_request(args, arg_str_opt(args, "method").unwrap_or("GET"))),
        "proxy_detect" => Some(proxy_detect(args)),
        "network_latency" => Some(network_latency(args)),
        "port_check" => Some(port_check(args)),
        "mac_lookup" => Some(mac_lookup(args)),
        "http_headers" => Some(http_headers(args)),
        "network_dns_servers" => Some(network_dns_servers(args)),
        "network_gateway" => Some(network_gateway(args)),
        "network_hostname" => Some(network_hostname(args)),
        _ => None,
    }
}

fn http_request(args: &Value, method: &str) -> CallToolResult {
    let url = match arg_str(args, "url") { Ok(u) => u.to_string(), Err(e) => return CallToolResult::error(e) };
    let body = arg_str_opt(args, "body").map(|s| s.to_string());
    let timeout = arg_i64(args, "timeout_secs").unwrap_or(30) as u64;

    // Use blocking reqwest in a simple way
    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => return CallToolResult::error(format!("Runtime error: {}", e)),
    };

    rt.block_on(async {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(timeout))
            .build()
            .unwrap_or_default();

        let mut req = match method {
            "GET" => client.get(&url),
            "POST" => client.post(&url),
            "PUT" => client.put(&url),
            "PATCH" => client.patch(&url),
            "DELETE" => client.delete(&url),
            "HEAD" => client.head(&url),
            "OPTIONS" => client.request(reqwest::Method::OPTIONS, &url),
            _ => client.get(&url),
        };

        // Add headers
        if let Some(headers) = args.get("headers").and_then(|h| h.as_object()) {
            for (k, v) in headers {
                if let Some(val) = v.as_str() {
                    req = req.header(k.as_str(), val);
                }
            }
        }
        if let Some(ct) = arg_str_opt(args, "content_type") {
            req = req.header("Content-Type", ct);
        }
        if let Some(token) = arg_str_opt(args, "bearer_token") {
            req = req.header("Authorization", format!("Bearer {}", token));
        }
        if let (Some(user), Some(pass)) = (arg_str_opt(args, "auth_user"), arg_str_opt(args, "auth_pass")) {
            req = req.basic_auth(user, Some(pass));
        }

        if let Some(b) = &body {
            req = req.body(b.clone());
        }

        match req.send().await {
            Ok(resp) => {
                let status = resp.status().as_u16();
                let headers: serde_json::Map<String, Value> = resp.headers().iter()
                    .map(|(k, v)| (k.to_string(), Value::String(v.to_str().unwrap_or("").to_string())))
                    .collect();
                let body_text = resp.text().await.unwrap_or_default();

                // Try to parse as JSON
                let body_value = serde_json::from_str::<Value>(&body_text).ok();

                CallToolResult::text(serde_json::json!({
                    "status": status,
                    "headers": headers,
                    "body": if body_value.is_some() { body_value.unwrap() } else { Value::String(body_text) },
                }).to_string())
            }
            Err(e) => CallToolResult::error(format!("Request failed: {}", e)),
        }
    })
}

fn http_download(args: &Value) -> CallToolResult {
    let url = match arg_str(args, "url") { Ok(u) => u.to_string(), Err(e) => return CallToolResult::error(e) };
    let output = match arg_str(args, "output") { Ok(o) => o.to_string(), Err(e) => return CallToolResult::error(e) };

    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => return CallToolResult::error(format!("Runtime error: {}", e)),
    };

    rt.block_on(async {
        let client = reqwest::Client::new();
        match client.get(&url).send().await {
            Ok(resp) => {
                let status = resp.status().as_u16();
                let content_length = resp.content_length();
                match resp.bytes().await {
                    Ok(bytes) => {
                        if let Some(parent) = std::path::Path::new(&output).parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        match std::fs::write(&output, &bytes) {
                            Ok(_) => CallToolResult::text(serde_json::json!({
                                "status": status,
                                "path": output,
                                "size": bytes.len(),
                                "content_length": content_length,
                            }).to_string()),
                            Err(e) => CallToolResult::error(format!("Failed to save: {}", e)),
                        }
                    }
                    Err(e) => CallToolResult::error(format!("Failed to read body: {}", e)),
                }
            }
            Err(e) => CallToolResult::error(format!("Download failed: {}", e)),
        }
    })
}

fn dns_lookup(args: &Value) -> CallToolResult {
    let domain = match arg_str(args, "domain") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    let record_type = arg_str_opt(args, "record_type").unwrap_or("A");

    // Use system DNS tools
    #[cfg(target_os = "windows")]
    { match run_cmd("nslookup", &["-type", record_type, domain]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    {
        match run_cmd("dig", &[domain, record_type, "+short"]) {
            Ok(o) => CallToolResult::text(serde_json::json!({
                "domain": domain,
                "type": record_type,
                "records": o.lines().filter(|l| !l.is_empty()).collect::<Vec<_>>(),
            }).to_string()),
            Err(_) => {
                // Fallback to nslookup
                match run_cmd("nslookup", &["-type", record_type, domain]) {
                    Ok(o) => CallToolResult::text(o),
                    Err(e) => CallToolResult::error(e),
                }
            }
        }
    }
}

fn dns_reverse(args: &Value) -> CallToolResult {
    let ip = match arg_str(args, "ip") { Ok(i) => i, Err(e) => return CallToolResult::error(e) };
    match run_cmd("nslookup", &[ip]) {
        Ok(o) => CallToolResult::text(o),
        Err(e) => CallToolResult::error(e),
    }
}

fn dns_flush(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "windows")]
    { match run_cmd("ipconfig", &["/flushdns"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "linux")]
    {
        let _ = run_cmd("systemd-resolve", &["--flush-caches"]);
        let _ = run_cmd("resolvectl", &["flush-caches"]);
        CallToolResult::text("DNS cache flush attempted".into())
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    { CallToolResult::text("DNS flush: platform-specific".into()) }
}

fn ping(args: &Value) -> CallToolResult {
    let host = match arg_str(args, "host") { Ok(h) => h, Err(e) => return CallToolResult::error(e) };
    let count = arg_i64(args, "count").unwrap_or(4).to_string();
    #[cfg(target_os = "windows")]
    { match run_cmd("ping", &["-n", &count, host]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    { match run_cmd("ping", &["-c", &count, host]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
}

fn traceroute(args: &Value) -> CallToolResult {
    let host = match arg_str(args, "host") { Ok(h) => h, Err(e) => return CallToolResult::error(e) };
    let max_hops = arg_i64(args, "max_hops").unwrap_or(30).to_string();
    #[cfg(target_os = "windows")]
    { match run_cmd("tracert", &["-h", &max_hops, host]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    { match run_cmd("traceroute", &["-m", &max_hops, host]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
}

fn port_scan(args: &Value) -> CallToolResult {
    let host = match arg_str(args, "host") { Ok(h) => h.to_string(), Err(e) => return CallToolResult::error(e) };
    let start = arg_i64(args, "start_port").unwrap_or(1) as u16;
    let end = arg_i64(args, "end_port").unwrap_or(1024) as u16;
    let timeout_ms = arg_i64(args, "timeout_ms").unwrap_or(200) as u64;
    let common_only = arg_bool(args, "common_only", false);

    let common_ports = vec![21, 22, 23, 25, 53, 80, 110, 135, 139, 143, 443, 445, 993, 995, 1433, 1521, 3306, 3389, 5432, 5900, 6379, 8080, 8443, 27017];

    let ports: Vec<u16> = if common_only {
        common_ports.into_iter().filter(|p| *p >= start && *p <= end).collect()
    } else {
        (start..=end).collect()
    };

    let mut open_ports = Vec::new();
    let timeout = std::time::Duration::from_millis(timeout_ms);

    for port in &ports {
        let addr = format!("{}:{}", host, port);
        if let Ok(addr) = addr.parse::<std::net::SocketAddr>() {
            if std::net::TcpStream::connect_timeout(&addr, timeout).is_ok() {
                open_ports.push(*port);
            }
        } else if let Ok(addrs) = std::net::ToSocketAddrs::to_socket_addrs(&addr.as_str()) {
            for a in addrs {
                if std::net::TcpStream::connect_timeout(&a, timeout).is_ok() {
                    open_ports.push(*port);
                    break;
                }
            }
        }
    }

    CallToolResult::text(serde_json::json!({
        "host": host,
        "scanned": ports.len(),
        "open_count": open_ports.len(),
        "open_ports": open_ports,
    }).to_string())
}

fn network_interfaces(_args: &Value) -> CallToolResult {
    use sysinfo::Networks;
    let networks = Networks::new_with_refreshed_list();
    let mut ifaces: Vec<Value> = Vec::new();
    for (name, data) in networks.list() {
        ifaces.push(serde_json::json!({
            "name": name,
            "mac": format!("{:?}", data.mac_address()),
            "received": data.total_received(),
            "transmitted": data.total_transmitted(),
            "packets_in": data.total_packets_received(),
            "packets_out": data.total_packets_transmitted(),
        }));
    }
    CallToolResult::text(serde_json::to_string_pretty(&ifaces).unwrap_or_default())
}

fn network_connections(args: &Value) -> CallToolResult {
    let state = arg_str_opt(args, "state").unwrap_or("all");
    let protocol = arg_str_opt(args, "protocol").unwrap_or("all");
    #[cfg(target_os = "windows")]
    {
        let mut cmd_args = vec!["-ano"];
        match run_cmd("netstat", &cmd_args) {
            Ok(o) => {
                let lines: Vec<&str> = o.lines().filter(|l| {
                    let lower = l.to_lowercase();
                    let state_match = match state {
                        "listening" => lower.contains("listening"),
                        "established" => lower.contains("established"),
                        "time_wait" => lower.contains("time_wait"),
                        _ => true,
                    };
                    let proto_match = match protocol {
                        "tcp" => lower.trim_start().starts_with("tcp"),
                        "udp" => lower.trim_start().starts_with("udp"),
                        _ => true,
                    };
                    state_match && proto_match
                }).collect();
                CallToolResult::text(lines.join("\n"))
            }
            Err(e) => CallToolResult::error(e),
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut cmd_args = vec!["-tunap"];
        match run_cmd("ss", &cmd_args) {
            Ok(o) => {
                let lines: Vec<&str> = o.lines().filter(|l| {
                    let lower = l.to_lowercase();
                    let state_match = match state {
                        "listening" => lower.contains("listen"),
                        "established" => lower.contains("estab"),
                        _ => true,
                    };
                    state_match
                }).collect();
                CallToolResult::text(lines.join("\n"))
            }
            Err(_) => {
                match run_cmd("netstat", &["-tunap"]) {
                    Ok(o) => CallToolResult::text(o),
                    Err(e) => CallToolResult::error(e),
                }
            }
        }
    }
}

fn network_stats(_args: &Value) -> CallToolResult {
    use sysinfo::Networks;
    let networks = Networks::new_with_refreshed_list();
    let mut total_rx = 0u64;
    let mut total_tx = 0u64;
    for (_, data) in networks.list() {
        total_rx += data.total_received();
        total_tx += data.total_transmitted();
    }
    CallToolResult::text(serde_json::json!({
        "total_received": total_rx,
        "total_transmitted": total_tx,
        "total_received_human": format_bytes(total_rx),
        "total_transmitted_human": format_bytes(total_tx),
    }).to_string())
}

fn public_ip(args: &Value) -> CallToolResult {
    let ipv6 = arg_bool(args, "ipv6", false);
    let url = if ipv6 { "https://api6.ipify.org" } else { "https://api.ipify.org" };
    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => return CallToolResult::error(format!("Runtime error: {}", e)),
    };
    rt.block_on(async {
        match reqwest::get(url).await {
            Ok(resp) => match resp.text().await {
                Ok(ip) => CallToolResult::text(serde_json::json!({"ip": ip.trim()}).to_string()),
                Err(e) => CallToolResult::error(format!("Failed: {}", e)),
            },
            Err(e) => CallToolResult::error(format!("Failed: {}", e)),
        }
    })
}

fn whois(args: &Value) -> CallToolResult {
    let domain = match arg_str(args, "domain") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    match run_cmd("whois", &[domain]) {
        Ok(o) => CallToolResult::text(o),
        Err(_) => CallToolResult::text("whois command not available. Install whois package.".into()),
    }
}

fn arp_table(_args: &Value) -> CallToolResult {
    match run_cmd("arp", &["-a"]) {
        Ok(o) => CallToolResult::text(o),
        Err(e) => CallToolResult::error(e),
    }
}

fn route_table(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "windows")]
    { match run_cmd("route", &["print"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } }
    #[cfg(not(target_os = "windows"))]
    { match run_cmd("ip", &["route", "show"]) { Ok(o) => CallToolResult::text(o), Err(e) => match run_cmd("route", &["-n"]) { Ok(o) => CallToolResult::text(o), Err(e) => CallToolResult::error(e) } } }
}

fn hosts_file_read(_args: &Value) -> CallToolResult {
    let path = if cfg!(windows) { r"C:\Windows\System32\drivers\etc\hosts" } else { "/etc/hosts" };
    match std::fs::read_to_string(path) {
        Ok(content) => CallToolResult::text(content),
        Err(e) => CallToolResult::error(format!("Failed to read hosts file: {}", e)),
    }
}

fn hosts_file_add(args: &Value) -> CallToolResult {
    let ip = match arg_str(args, "ip") { Ok(i) => i, Err(e) => return CallToolResult::error(e) };
    let hostname = match arg_str(args, "hostname") { Ok(h) => h, Err(e) => return CallToolResult::error(e) };
    let path = if cfg!(windows) { r"C:\Windows\System32\drivers\etc\hosts" } else { "/etc/hosts" };
    let entry = format!("\n{} {}", ip, hostname);
    match std::fs::OpenOptions::new().append(true).open(path) {
        Ok(mut f) => {
            use std::io::Write;
            match f.write_all(entry.as_bytes()) {
                Ok(_) => CallToolResult::text(format!("Added {} {} to hosts file", ip, hostname)),
                Err(e) => CallToolResult::error(format!("Failed to write: {}", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("Failed to open hosts file: {} (may need admin)", e)),
    }
}

fn hosts_file_remove(args: &Value) -> CallToolResult {
    let hostname = match arg_str(args, "hostname") { Ok(h) => h, Err(e) => return CallToolResult::error(e) };
    let path = if cfg!(windows) { r"C:\Windows\System32\drivers\etc\hosts" } else { "/etc/hosts" };
    match std::fs::read_to_string(path) {
        Ok(content) => {
            let new_content: Vec<&str> = content.lines()
                .filter(|line| !line.contains(hostname))
                .collect();
            match std::fs::write(path, new_content.join("\n")) {
                Ok(_) => CallToolResult::text(format!("Removed {} from hosts file", hostname)),
                Err(e) => CallToolResult::error(format!("Failed to write: {} (may need admin)", e)),
            }
        }
        Err(e) => CallToolResult::error(format!("Failed to read hosts file: {}", e)),
    }
}

fn url_check(args: &Value) -> CallToolResult {
    let url = match arg_str(args, "url") { Ok(u) => u.to_string(), Err(e) => return CallToolResult::error(e) };
    let timeout = arg_i64(args, "timeout_secs").unwrap_or(10) as u64;
    let rt = match tokio::runtime::Runtime::new() { Ok(rt) => rt, Err(e) => return CallToolResult::error(format!("{}", e)) };
    rt.block_on(async {
        let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(timeout)).build().unwrap_or_default();
        let start = std::time::Instant::now();
        match client.head(&url).send().await {
            Ok(resp) => {
                let elapsed = start.elapsed().as_millis();
                CallToolResult::text(serde_json::json!({
                    "url": url, "reachable": true, "status": resp.status().as_u16(),
                    "latency_ms": elapsed,
                }).to_string())
            }
            Err(e) => CallToolResult::text(serde_json::json!({"url": url, "reachable": false, "error": e.to_string()}).to_string()),
        }
    })
}

fn ssl_cert_info(args: &Value) -> CallToolResult {
    let domain = match arg_str(args, "domain") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    match run_cmd("openssl", &["s_client", "-connect", &format!("{}:443", domain), "-servername", domain, "-showcerts"]) {
        Ok(o) => {
            let relevant: Vec<&str> = o.lines().take(30).collect();
            CallToolResult::text(relevant.join("\n"))
        }
        Err(_) => CallToolResult::text(serde_json::json!({"domain": domain, "note": "openssl not available, install OpenSSL for cert info"}).to_string()),
    }
}

fn network_speed_test(args: &Value) -> CallToolResult {
    let url = arg_str_opt(args, "url").unwrap_or("https://speed.cloudflare.com/__down?bytes=10000000");
    let rt = match tokio::runtime::Runtime::new() { Ok(rt) => rt, Err(e) => return CallToolResult::error(format!("{}", e)) };
    rt.block_on(async {
        let start = std::time::Instant::now();
        match reqwest::get(url).await {
            Ok(resp) => match resp.bytes().await {
                Ok(bytes) => {
                    let elapsed = start.elapsed().as_secs_f64();
                    let mbps = (bytes.len() as f64 * 8.0) / (elapsed * 1_000_000.0);
                    CallToolResult::text(serde_json::json!({
                        "bytes": bytes.len(),
                        "duration_secs": elapsed,
                        "speed_mbps": format!("{:.2}", mbps),
                    }).to_string())
                }
                Err(e) => CallToolResult::error(format!("Failed: {}", e)),
            },
            Err(e) => CallToolResult::error(format!("Failed: {}", e)),
        }
    })
}

fn websocket_send(args: &Value) -> CallToolResult {
    let url = match arg_str(args, "url") { Ok(u) => u, Err(e) => return CallToolResult::error(e) };
    let message = match arg_str(args, "message") { Ok(m) => m, Err(e) => return CallToolResult::error(e) };
    CallToolResult::text(serde_json::json!({
        "note": "WebSocket support requires tungstenite. Use http_get/http_post for HTTP-based APIs.",
        "url": url,
        "message": message,
    }).to_string())
}

fn ip_info(args: &Value) -> CallToolResult {
    let ip = arg_str_opt(args, "ip");
    let url = match ip {
        Some(ip) => format!("http://ip-api.com/json/{}", ip),
        None => "http://ip-api.com/json/".into(),
    };
    let rt = match tokio::runtime::Runtime::new() { Ok(rt) => rt, Err(e) => return CallToolResult::error(format!("{}", e)) };
    rt.block_on(async {
        match reqwest::get(&url).await {
            Ok(resp) => match resp.text().await {
                Ok(body) => CallToolResult::text(body),
                Err(e) => CallToolResult::error(format!("Failed: {}", e)),
            },
            Err(e) => CallToolResult::error(format!("Failed: {}", e)),
        }
    })
}

fn http_serve(args: &Value) -> CallToolResult {
    let dir = match arg_str(args, "directory") { Ok(d) => d, Err(e) => return CallToolResult::error(e) };
    let port = arg_i64(args, "port").unwrap_or(8080);
    CallToolResult::text(serde_json::json!({
        "note": "MCP servers cannot run persistent HTTP servers. Use these alternatives:",
        "python": format!("python -m http.server {} --directory {}", port, dir),
        "npx": format!("npx serve {}", dir),
        "directory": dir,
        "port": port,
    }).to_string())
}

fn network_bandwidth(args: &Value) -> CallToolResult {
    use sysinfo::Networks;
    let duration = arg_i64(args, "duration_secs").unwrap_or(3) as u64;
    let mut networks = Networks::new_with_refreshed_list();
    let initial: std::collections::HashMap<String, (u64, u64)> = networks.list().iter()
        .map(|(n, d)| (n.clone(), (d.total_received(), d.total_transmitted())))
        .collect();
    std::thread::sleep(std::time::Duration::from_secs(duration));
    networks.refresh(true);
    let mut results = Vec::new();
    for (name, data) in networks.list() {
        if let Some((init_rx, init_tx)) = initial.get(name.as_str()) {
            let rx = data.total_received() - init_rx;
            let tx = data.total_transmitted() - init_tx;
            if rx > 0 || tx > 0 {
                results.push(serde_json::json!({
                    "interface": name,
                    "received_bytes": rx,
                    "transmitted_bytes": tx,
                    "rx_speed_bps": rx / duration,
                    "tx_speed_bps": tx / duration,
                }));
            }
        }
    }
    CallToolResult::text(serde_json::to_string_pretty(&results).unwrap_or_default())
}

fn proxy_detect(_args: &Value) -> CallToolResult {
    let http_proxy = std::env::var("HTTP_PROXY").or_else(|_| std::env::var("http_proxy")).ok();
    let https_proxy = std::env::var("HTTPS_PROXY").or_else(|_| std::env::var("https_proxy")).ok();
    let no_proxy = std::env::var("NO_PROXY").or_else(|_| std::env::var("no_proxy")).ok();
    CallToolResult::text(serde_json::json!({
        "http_proxy": http_proxy,
        "https_proxy": https_proxy,
        "no_proxy": no_proxy,
    }).to_string())
}

fn network_latency(args: &Value) -> CallToolResult {
    let hosts = match args.get("hosts").and_then(|v| v.as_array()) {
        Some(h) => h,
        None => return CallToolResult::error("Missing hosts array".into()),
    };
    let count = arg_i64(args, "count").unwrap_or(3).to_string();
    let mut results = Vec::new();
    for host in hosts {
        if let Some(h) = host.as_str() {
            #[cfg(target_os = "windows")]
            let output = run_cmd("ping", &["-n", &count, h]);
            #[cfg(not(target_os = "windows"))]
            let output = run_cmd("ping", &["-c", &count, h]);
            results.push(serde_json::json!({
                "host": h,
                "result": output.unwrap_or_else(|e| e),
            }));
        }
    }
    CallToolResult::text(serde_json::to_string_pretty(&results).unwrap_or_default())
}

fn port_check(args: &Value) -> CallToolResult {
    let host = match arg_str(args, "host") { Ok(h) => h, Err(e) => return CallToolResult::error(e) };
    let port = match arg_i64(args, "port") { Some(p) => p as u16, None => return CallToolResult::error("Missing port".into()) };
    let timeout_ms = arg_i64(args, "timeout_ms").unwrap_or(3000) as u64;
    let addr = format!("{}:{}", host, port);
    let timeout = std::time::Duration::from_millis(timeout_ms);
    let open = if let Ok(addr) = addr.parse::<std::net::SocketAddr>() {
        std::net::TcpStream::connect_timeout(&addr, timeout).is_ok()
    } else {
        use std::net::ToSocketAddrs;
        addr.to_socket_addrs().ok().and_then(|mut addrs| addrs.next())
            .map(|a| std::net::TcpStream::connect_timeout(&a, timeout).is_ok())
            .unwrap_or(false)
    };
    CallToolResult::text(serde_json::json!({"host": host, "port": port, "open": open}).to_string())
}

fn mac_lookup(args: &Value) -> CallToolResult {
    let mac = match arg_str(args, "mac") { Ok(m) => m, Err(e) => return CallToolResult::error(e) };
    let rt = match tokio::runtime::Runtime::new() { Ok(rt) => rt, Err(e) => return CallToolResult::error(format!("{}", e)) };
    rt.block_on(async {
        let url = format!("https://api.macvendors.com/{}", mac);
        match reqwest::get(&url).await {
            Ok(resp) => match resp.text().await {
                Ok(vendor) => CallToolResult::text(serde_json::json!({"mac": mac, "vendor": vendor}).to_string()),
                Err(e) => CallToolResult::error(format!("Failed: {}", e)),
            },
            Err(e) => CallToolResult::error(format!("Failed: {}", e)),
        }
    })
}

fn http_headers(args: &Value) -> CallToolResult {
    let url = match arg_str(args, "url") { Ok(u) => u.to_string(), Err(e) => return CallToolResult::error(e) };
    let rt = match tokio::runtime::Runtime::new() { Ok(rt) => rt, Err(e) => return CallToolResult::error(format!("{}", e)) };
    rt.block_on(async {
        match reqwest::Client::new().head(&url).send().await {
            Ok(resp) => {
                let headers: serde_json::Map<String, Value> = resp.headers().iter()
                    .map(|(k, v)| (k.to_string(), Value::String(v.to_str().unwrap_or("").to_string())))
                    .collect();
                CallToolResult::text(serde_json::json!({"url": url, "status": resp.status().as_u16(), "headers": headers}).to_string())
            }
            Err(e) => CallToolResult::error(format!("Failed: {}", e)),
        }
    })
}

fn network_dns_servers(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    {
        match std::fs::read_to_string("/etc/resolv.conf") {
            Ok(content) => {
                let servers: Vec<&str> = content.lines()
                    .filter(|l| l.starts_with("nameserver"))
                    .map(|l| l.split_whitespace().nth(1).unwrap_or(""))
                    .collect();
                CallToolResult::text(serde_json::json!({"dns_servers": servers}).to_string())
            }
            Err(e) => CallToolResult::error(format!("Failed: {}", e)),
        }
    }
    #[cfg(target_os = "windows")]
    {
        match run_cmd("ipconfig", &["/all"]) {
            Ok(o) => {
                let dns_lines: Vec<&str> = o.lines().filter(|l| l.contains("DNS") && l.contains(":")).collect();
                CallToolResult::text(dns_lines.join("\n"))
            }
            Err(e) => CallToolResult::error(e),
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn network_gateway(_args: &Value) -> CallToolResult {
    #[cfg(target_os = "linux")]
    { match run_cmd("ip", &["route", "show", "default"]) { Ok(o) => CallToolResult::text(o.trim().to_string()), Err(e) => CallToolResult::error(e) } }
    #[cfg(target_os = "windows")]
    { match run_cmd("ipconfig", &[]) { Ok(o) => { let gw: Vec<&str> = o.lines().filter(|l| l.contains("Gateway") || l.contains("gateway")).collect(); CallToolResult::text(gw.join("\n")) } Err(e) => CallToolResult::error(e) } }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    { CallToolResult::error("Not supported".into()) }
}

fn network_hostname(args: &Value) -> CallToolResult {
    if let Some(new_name) = arg_str_opt(args, "hostname") {
        match run_cmd("hostname", &[new_name]) {
            Ok(_) => CallToolResult::text(format!("Hostname set to {}", new_name)),
            Err(e) => CallToolResult::error(e),
        }
    } else {
        match run_cmd("hostname", &[]) {
            Ok(o) => CallToolResult::text(serde_json::json!({"hostname": o.trim()}).to_string()),
            Err(e) => CallToolResult::error(e),
        }
    }
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    for unit in UNITS {
        if size < 1024.0 { return format!("{:.1} {}", size, unit); }
        size /= 1024.0;
    }
    format!("{:.1} PB", size)
}
