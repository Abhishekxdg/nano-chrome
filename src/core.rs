//! Core URL normalization, scheme safety gate, and privacy seed utilities.
//! Adapted from RustChrome's `rc-core` (MIT License) with a macOS microsecond-clock
//! fix for `SessionSeed`.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static SEED_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Per-session random seed (always odd, collision-free even on macOS microsecond clocks).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionSeed(pub u32);

impl SessionSeed {
    pub fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9e37_79b9_7f4a_7c15);
        let ctr = SEED_COUNTER.fetch_add(1, Ordering::Relaxed);
        let mut x = nanos ^ ((std::process::id() as u64) << 32) ^ ctr.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        x ^= x >> 33;
        x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
        x ^= x >> 29;
        SessionSeed((x as u32) | 1)
    }
}

impl Default for SessionSeed {
    fn default() -> Self {
        Self::new()
    }
}

pub const SEARCH_ENGINES: &[(&str, &str, &str)] = &[
    ("ddg", "DuckDuckGo", "https://duckduckgo.com/?q={q}"),
    ("google", "Google", "https://www.google.com/search?q={q}"),
    ("brave", "Brave Search", "https://search.brave.com/search?q={q}"),
];

pub fn encode_query(q: &str) -> String {
    let mut out = String::with_capacity(q.len());
    for b in q.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char)
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

pub fn search_url(engine: &str, query: &str) -> String {
    let tpl = SEARCH_ENGINES
        .iter()
        .find(|e| e.0 == engine)
        .map(|e| e.2)
        .unwrap_or(SEARCH_ENGINES[0].2);
    tpl.replace("{q}", &encode_query(query))
}

/// Normalize omnibox input into a safe URL.
/// Dangerous schemes (`javascript:`, `ms-settings:`, `data:`) are routed to search instead of executed.
pub fn normalize(input: &str, engine: &str) -> String {
    let t = input.trim();
    if t.is_empty() {
        return String::new();
    }
    let lower = t.to_ascii_lowercase();
    for scheme in ["https://", "http://"] {
        if lower.starts_with(scheme) {
            return t.to_string();
        }
    }
    let looks_like_host = !t.contains(' ')
        && !t.starts_with('-')
        && (t.contains('.') || lower == "localhost" || lower.starts_with("localhost:"));
    if looks_like_host {
        return format!("https://{t}");
    }
    search_url(engine, t)
}

/// Strict scheme allow-list for agent network requests (blocks `javascript:`, `file:`, `data:`, etc.).
pub fn is_allowed_navigation(url: &str) -> bool {
    let l = url.to_ascii_lowercase();
    l.starts_with("https://") || l.starts_with("http://")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_becomes_https() {
        assert_eq!(normalize("example.com", "ddg"), "https://example.com");
        assert_eq!(normalize("servo.org/docs", "ddg"), "https://servo.org/docs");
    }

    #[test]
    fn blocks_dangerous_schemes() {
        assert!(is_allowed_navigation("https://example.com"));
        assert!(!is_allowed_navigation("javascript:alert(1)"));
        assert!(!is_allowed_navigation("file:///etc/passwd"));
        assert!(!is_allowed_navigation("data:text/html,<h1>x</h1>"));
    }

    #[test]
    fn javascript_input_routed_to_search() {
        let out = normalize("javascript:alert(1)", "ddg");
        assert!(out.starts_with("https://duckduckgo.com/?q="));
    }

    #[test]
    fn session_seeds_never_collide_on_fast_clocks() {
        let a = SessionSeed::new();
        let b = SessionSeed::new();
        let c = SessionSeed::new();
        assert_eq!(a.0 % 2, 1);
        assert_ne!(a.0, b.0);
        assert_ne!(b.0, c.0);
    }
}
