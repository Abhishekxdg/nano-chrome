//! Dual-mode HTTP transport:
//! - Inside Pataka (`HTTP_PROXY` set): raw L7 HTTP over TcpStream (zero TLS overhead in microVM,
//!   full Pataka Shadow-Internet causal network receipts).
//! - Standalone (macOS / Linux / Windows): direct HTTPS via `ureq` + pure-Rust `rustls`.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use crate::core::is_allowed_navigation;

pub const USER_AGENT: &str =
    "nano-chrome/0.1.0 (+https://github.com/Abhishekxdg/nano-chrome)";

#[derive(Debug)]
pub struct FetchResponse {
    pub status: u16,
    pub bytes: Vec<u8>,
    pub elapsed_ms: u128,
    pub transport: &'static str,
}

fn parse_host_port(proxy: &str) -> (&str, u16) {
    let s = proxy
        .strip_prefix("http://")
        .or_else(|| proxy.strip_prefix("https://"))
        .unwrap_or(proxy)
        .trim_end_matches('/');
    if let Some((h, p)) = s.rsplit_once(':') {
        if let Ok(port) = p.parse::<u16>() {
            return (h, port);
        }
    }
    (s, 8888)
}

fn host_of_url(url: &str) -> String {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url);
    rest.split('/').next().unwrap_or("").to_string()
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn decode_chunked_bytes(mut s: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let Some(pos) = s.windows(2).position(|w| w == b"\r\n") else {
            break;
        };
        let len_line = String::from_utf8_lossy(&s[..pos]);
        let len_hex = len_line.split(';').next().unwrap_or("").trim();
        let Ok(n) = usize::from_str_radix(len_hex, 16) else {
            break;
        };
        let rest = &s[pos + 2..];
        if n == 0 || rest.len() < n {
            break;
        }
        out.extend_from_slice(&rest[..n]);
        s = if rest.len() >= n + 2 && &rest[n..n + 2] == b"\r\n" {
            &rest[n + 2..]
        } else {
            &rest[n..]
        };
    }
    out
}

fn fetch_via_l7_proxy(url: &str, proxy: &str) -> Result<FetchResponse, String> {
    let start = Instant::now();
    let (phost, pport) = parse_host_port(proxy);
    let mut stream = TcpStream::connect((phost, pport))
        .map_err(|e| format!("proxy connect {phost}:{pport} failed: {e}"))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));

    let target_host = host_of_url(url);
    let req = format!(
        "GET {url} HTTP/1.1\r\n\
         Host: {target_host}\r\n\
         User-Agent: {USER_AGENT}\r\n\
         Accept: application/vnd.github+json, application/json, text/html;q=0.9, image/*;q=0.8, */*;q=0.7\r\n\
         Accept-Encoding: identity\r\n\
         Connection: close\r\n\r\n"
    );
    stream
        .write_all(req.as_bytes())
        .map_err(|e| format!("write failed: {e}"))?;

    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .map_err(|e| format!("read failed: {e}"))?;
    let elapsed_ms = start.elapsed().as_millis();

    let end = find_header_end(&raw).ok_or_else(|| "malformed HTTP response".to_string())?;
    let head = String::from_utf8_lossy(&raw[..end]);
    let body_raw = &raw[end + 4..];

    let status = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|c| c.parse::<u16>().ok())
        .unwrap_or(0);

    let is_chunked = head
        .lines()
        .any(|l| l.to_ascii_lowercase().contains("transfer-encoding: chunked"));
    let bytes = if is_chunked {
        decode_chunked_bytes(body_raw)
    } else {
        body_raw.to_vec()
    };
    Ok(FetchResponse {
        status,
        bytes,
        elapsed_ms,
        transport: "pataka-l7-proxy",
    })
}

fn fetch_direct(url: &str) -> Result<FetchResponse, String> {
    let start = Instant::now();
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .http_status_as_error(false)
        .build();
    let agent: ureq::Agent = config.into();
    let mut resp = agent
        .get(url)
        .header("User-Agent", USER_AGENT)
        .header(
            "Accept",
            "application/vnd.github+json, application/json, text/html;q=0.9, image/*;q=0.8, */*;q=0.7",
        )
        .call()
        .map_err(|e| format!("request failed: {e}"))?;

    let status = resp.status().as_u16();
    let bytes = resp
        .body_mut()
        .read_to_vec()
        .map_err(|e| format!("body read failed: {e}"))?;
    let elapsed_ms = start.elapsed().as_millis();
    Ok(FetchResponse {
        status,
        bytes,
        elapsed_ms,
        transport: "direct-rustls",
    })
}

pub fn get_bytes(url: &str) -> Result<FetchResponse, String> {
    if !is_allowed_navigation(url) {
        return Err(format!("blocked by nano-chrome scheme gate: {url}"));
    }
    if let Ok(proxy) = std::env::var("HTTP_PROXY").or_else(|_| std::env::var("http_proxy")) {
        if !proxy.trim().is_empty() {
            return fetch_via_l7_proxy(url, proxy.trim());
        }
    }
    fetch_direct(url)
}

pub fn get_text(url: &str) -> Result<(u16, String, u128, &'static str), String> {
    let r = get_bytes(url)?;
    let text = String::from_utf8_lossy(&r.bytes).into_owned();
    Ok((r.status, text, r.elapsed_ms, r.transport))
}
