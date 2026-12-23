mod core;
mod extract;
mod mcp;
mod net;

use serde::Serialize;

use crate::core::{encode_query, is_allowed_navigation, normalize};
use crate::extract::{extract_links, strip_html, ExtractedLink};

#[derive(Debug, Serialize)]
pub struct SearchHit {
    pub id: String,
    pub title: String,
    pub url: String,
    pub meta: String,
}

#[derive(Debug, Serialize)]
pub struct SearchResult {
    pub engine: String,
    pub query: String,
    pub status: u16,
    pub elapsed_ms: u128,
    pub transport: String,
    pub hits: Vec<SearchHit>,
}

#[derive(Debug, Serialize)]
pub struct OpenResult {
    pub url: String,
    pub status: u16,
    pub elapsed_ms: u128,
    pub transport: String,
    pub raw_bytes: usize,
    pub text_bytes: usize,
    pub compression_ratio: f64,
    pub text: String,
    pub links: Vec<ExtractedLink>,
}

#[derive(Debug, Serialize)]
pub struct DownloadResult {
    pub url: String,
    pub status: u16,
    pub elapsed_ms: u128,
    pub transport: String,
    pub bytes: usize,
    pub saved_to: String,
}

pub fn run_search(engine: &str, query: &str, limit: usize) -> Result<SearchResult, String> {
    let encoded = encode_query(query);
    let limit = limit.clamp(1, 20);
    match engine {
        "hn" => {
            let api_url = format!(
                "https://hn.algolia.com/api/v1/search?query={encoded}&tags=story&hitsPerPage={limit}"
            );
            let (status, body, elapsed_ms, transport) = net::get_text(&api_url)?;
            let mut hits = Vec::new();
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body) {
                if let Some(arr) = v.get("hits").and_then(|h| h.as_array()) {
                    for (idx, h) in arr.iter().enumerate() {
                        let title = h.get("title").and_then(|x| x.as_str()).unwrap_or("").to_string();
                        let obj_id = h.get("objectID").and_then(|x| x.as_str()).unwrap_or("");
                        let fallback = format!("https://news.ycombinator.com/item?id={obj_id}");
                        let url = h
                            .get("url")
                            .and_then(|x| x.as_str())
                            .filter(|s| !s.is_empty())
                            .unwrap_or(&fallback)
                            .to_string();
                        let pts = h.get("points").and_then(|x| x.as_i64()).unwrap_or(0);
                        hits.push(SearchHit {
                            id: format!("e{}", idx + 1),
                            title,
                            url,
                            meta: format!("{pts} pts"),
                        });
                    }
                }
            }
            Ok(SearchResult {
                engine: "hn".into(),
                query: query.into(),
                status,
                elapsed_ms,
                transport: transport.into(),
                hits,
            })
        }
        _ => {
            let api_url = format!(
                "https://api.github.com/search/repositories?q={encoded}&sort=stars&per_page={limit}"
            );
            let (status, body, elapsed_ms, transport) = net::get_text(&api_url)?;
            let mut hits = Vec::new();
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body) {
                if let Some(arr) = v.get("items").and_then(|x| x.as_array()) {
                    for (idx, it) in arr.iter().enumerate() {
                        let name = it.get("full_name").and_then(|x| x.as_str()).unwrap_or("");
                        let html_url = it.get("html_url").and_then(|x| x.as_str()).unwrap_or("");
                        let stars = it.get("stargazers_count").and_then(|x| x.as_u64()).unwrap_or(0);
                        let lang = it.get("language").and_then(|x| x.as_str()).unwrap_or("?");
                        let pushed = it
                            .get("pushed_at")
                            .and_then(|x| x.as_str())
                            .unwrap_or("")
                            .split('T')
                            .next()
                            .unwrap_or("");
                        let desc = it.get("description").and_then(|x| x.as_str()).unwrap_or("");
                        hits.push(SearchHit {
                            id: format!("e{}", idx + 1),
                            title: name.to_string(),
                            url: html_url.to_string(),
                            meta: format!("★{stars} | {lang} | {pushed} | {desc}"),
                        });
                    }
                }
            }
            Ok(SearchResult {
                engine: "github".into(),
                query: query.into(),
                status,
                elapsed_ms,
                transport: transport.into(),
                hits,
            })
        }
    }
}

pub fn run_open(raw_input: &str, max_chars: usize, include_links: bool) -> Result<OpenResult, String> {
    let url = normalize(raw_input, "ddg");
    if !is_allowed_navigation(&url) {
        return Err(format!("blocked by scheme gate: {url}"));
    }
    let (status, body, elapsed_ms, transport) = net::get_text(&url)?;
    let full_text = strip_html(&body);
    let ratio = if full_text.is_empty() {
        0.0
    } else {
        (body.len() as f64 / full_text.len() as f64 * 10.0).round() / 10.0
    };
    let links = if include_links {
        extract_links(&body, 20)
    } else {
        Vec::new()
    };
    let preview: String = full_text.chars().take(max_chars).collect();
    Ok(OpenResult {
        url,
        status,
        elapsed_ms,
        transport: transport.into(),
        raw_bytes: body.len(),
        text_bytes: full_text.len(),
        compression_ratio: ratio,
        text: preview,
        links,
    })
}

pub fn run_download(url: &str, out_path: &str) -> Result<DownloadResult, String> {
    let resp = net::get_bytes(url)?;
    if resp.status != 200 {
        return Err(format!("HTTP {} for {url}", resp.status));
    }
    std::fs::write(out_path, &resp.bytes).map_err(|e| format!("write error: {e}"))?;
    Ok(DownloadResult {
        url: url.into(),
        status: resp.status,
        elapsed_ms: resp.elapsed_ms,
        transport: resp.transport.into(),
        bytes: resp.bytes.len(),
        saved_to: out_path.into(),
    })
}

fn run_bench() {
    let seed = core::SessionSeed::new();
    println!(
        "nano-chrome v{} — live speed benchmark (session seed: 0x{:08x})\n",
        env!("CARGO_PKG_VERSION"),
        seed.0
    );
    if let Ok(r) = run_open("https://example.com", 120, false) {
        println!(
            "[open]   example.com         -> HTTP {} | {:>4} ms | {} B -> {} B ({:.1}x smaller) [{}]",
            r.status, r.elapsed_ms, r.raw_bytes, r.text_bytes, r.compression_ratio, r.transport
        );
    }
    if let Ok(r) = run_search("github", "rust browser engine", 5) {
        println!(
            "[search] github (5 hits)     -> HTTP {} | {:>4} ms | {} hits [{}]",
            r.status,
            r.elapsed_ms,
            r.hits.len(),
            r.transport
        );
    }
    if let Ok(r) = run_open("https://servo.org", 120, true) {
        println!(
            "[open]   servo.org           -> HTTP {} | {:>4} ms | {} B -> {} B ({:.1}x smaller, {} links) [{}]",
            r.status, r.elapsed_ms, r.raw_bytes, r.text_bytes, r.compression_ratio, r.links.len(), r.transport
        );
    }
}

fn print_usage() {
    eprintln!("nano-chrome v{} — tiny Rust browser & MCP server for AI agents", env!("CARGO_PKG_VERSION"));
    eprintln!();
    eprintln!("USAGE:");
    eprintln!("  nano-chrome search [--engine github|hn] [--limit N] [--json] <query>");
    eprintln!("  nano-chrome open [--links] [--max-chars N] [--json] <url>");
    eprintln!("  nano-chrome download <url> <out_path>");
    eprintln!("  nano-chrome bench");
    eprintln!("  nano-chrome mcp                Start stdio MCP server (JSON-RPC 2.0)");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("mcp") => mcp::serve_stdio(),
        Some("bench") => run_bench(),
        Some("search") => {
            let mut engine = "github";
            let mut limit = 8usize;
            let mut as_json = false;
            let mut q_parts = Vec::new();
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--engine" if i + 1 < args.len() => {
                        engine = &args[i + 1];
                        i += 2;
                    }
                    "--limit" if i + 1 < args.len() => {
                        limit = args[i + 1].parse().unwrap_or(8);
                        i += 2;
                    }
                    "--json" => {
                        as_json = true;
                        i += 1;
                    }
                    other => {
                        q_parts.push(other);
                        i += 1;
                    }
                }
            }
            let query = q_parts.join(" ");
            if query.is_empty() {
                print_usage();
                std::process::exit(2);
            }
            match run_search(engine, &query, limit) {
                Ok(res) => {
                    if as_json {
                        println!("{}", serde_json::to_string_pretty(&res).unwrap());
                    } else {
                        println!(
                            "[nano-chrome:{}] HTTP {} | {} ms | {} hits [{}]",
                            res.engine, res.status, res.elapsed_ms, res.hits.len(), res.transport
                        );
                        for h in res.hits {
                            println!("[{}] {} ({})\n     {}", h.id, h.title, h.meta, h.url);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("open") => {
            let mut max_chars = 1200usize;
            let mut include_links = false;
            let mut as_json = false;
            let mut target = String::new();
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--links" => {
                        include_links = true;
                        i += 1;
                    }
                    "--json" => {
                        as_json = true;
                        i += 1;
                    }
                    "--max-chars" if i + 1 < args.len() => {
                        max_chars = args[i + 1].parse().unwrap_or(1200);
                        i += 2;
                    }
                    other => {
                        if target.is_empty() {
                            target = other.to_string();
                        }
                        i += 1;
                    }
                }
            }
            if target.is_empty() {
                print_usage();
                std::process::exit(2);
            }
            match run_open(&target, max_chars, include_links) {
                Ok(res) => {
                    if as_json {
                        println!("{}", serde_json::to_string_pretty(&res).unwrap());
                    } else {
                        println!(
                            "[nano-chrome:open] {} -> HTTP {} | {} ms | {} B -> {} B ({:.1}x smaller) [{}]\n",
                            res.url, res.status, res.elapsed_ms, res.raw_bytes, res.text_bytes, res.compression_ratio, res.transport
                        );
                        println!("{}", res.text);
                        if !res.links.is_empty() {
                            println!("\n--- Links ---");
                            for l in res.links {
                                println!("[{}] {} -> {}", l.id, l.text, l.href);
                            }
                        }
                    }
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("download") => {
            let url = args.get(2).map(|s| s.as_str()).unwrap_or("");
            let out = args.get(3).map(|s| s.as_str()).unwrap_or("/tmp/nano-out.bin");
            if url.is_empty() {
                print_usage();
                std::process::exit(2);
            }
            match run_download(url, out) {
                Ok(res) => println!(
                    "[nano-chrome:download] {} -> HTTP {} | {} ms | {} bytes -> {} [{}]",
                    res.url, res.status, res.elapsed_ms, res.bytes, res.saved_to, res.transport
                ),
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        _ => {
            print_usage();
            std::process::exit(2);
        }
    }
}
