//! Built-in Model Context Protocol (MCP) stdio server (JSON-RPC 2.0).
//! Plug `nano-chrome mcp` directly into Claude Desktop, Cursor, Antigravity, or Codex.

use std::io::{self, BufRead, Write};

use serde_json::{json, Value};

use crate::{run_download, run_open, run_search};

pub fn serve_stdio() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(req) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        let id = req.get("id").cloned();
        let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

        let Some(id_val) = id else {
            // JSON-RPC notification (e.g. notifications/initialized) — no response expected.
            continue;
        };

        let response = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": id_val,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": { "tools": {} },
                    "serverInfo": {
                        "name": "nano-chrome",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }
            }),
            "tools/list" => json!({
                "jsonrpc": "2.0",
                "id": id_val,
                "result": {
                    "tools": [
                        {
                            "name": "nano_search",
                            "description": "Fast, token-efficient web search (GitHub or Hacker News) returning structured [e1..eN] agent refs.",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "query": { "type": "string", "description": "Search query" },
                                    "engine": { "type": "string", "enum": ["github", "hn"], "default": "github" },
                                    "limit": { "type": "integer", "default": 8 }
                                },
                                "required": ["query"]
                            }
                        },
                        {
                            "name": "nano_open",
                            "description": "Open a URL with scheme-gate safety and return compressed, agent-ready text + extracted [e1..eN] links.",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "url": { "type": "string", "description": "URL or hostname to open" },
                                    "max_chars": { "type": "integer", "default": 2000 },
                                    "include_links": { "type": "boolean", "default": true }
                                },
                                "required": ["url"]
                            }
                        },
                        {
                            "name": "nano_download",
                            "description": "Download a public file or image safely through the scheme gate.",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "url": { "type": "string" },
                                    "out_path": { "type": "string" }
                                },
                                "required": ["url", "out_path"]
                            }
                        }
                    ]
                }
            }),
            "tools/call" => {
                let name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                let call_res = match name {
                    "nano_search" => {
                        let q = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
                        let eng = args.get("engine").and_then(|v| v.as_str()).unwrap_or("github");
                        let lim = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(8) as usize;
                        run_search(eng, q, lim).map(|r| serde_json::to_string_pretty(&r).unwrap())
                    }
                    "nano_open" => {
                        let u = args.get("url").and_then(|v| v.as_str()).unwrap_or("");
                        let max_c = args.get("max_chars").and_then(|v| v.as_u64()).unwrap_or(2000) as usize;
                        let links = args.get("include_links").and_then(|v| v.as_bool()).unwrap_or(true);
                        run_open(u, max_c, links).map(|r| serde_json::to_string_pretty(&r).unwrap())
                    }
                    "nano_download" => {
                        let u = args.get("url").and_then(|v| v.as_str()).unwrap_or("");
                        let out = args.get("out_path").and_then(|v| v.as_str()).unwrap_or("/tmp/nano-out.bin");
                        run_download(u, out).map(|r| serde_json::to_string_pretty(&r).unwrap())
                    }
                    _ => Err(format!("unknown tool: {name}")),
                };

                match call_res {
                    Ok(text) => json!({
                        "jsonrpc": "2.0",
                        "id": id_val,
                        "result": {
                            "content": [{ "type": "text", "text": text }]
                        }
                    }),
                    Err(e) => json!({
                        "jsonrpc": "2.0",
                        "id": id_val,
                        "result": {
                            "isError": true,
                            "content": [{ "type": "text", "text": e }]
                        }
                    }),
                }
            }
            _ => json!({
                "jsonrpc": "2.0",
                "id": id_val,
                "error": { "code": -32601, "message": format!("method not found: {method}") }
            }),
        };

        let _ = writeln!(stdout, "{response}");
        let _ = stdout.flush();
    }
}
