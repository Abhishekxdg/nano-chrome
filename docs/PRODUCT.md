# `nano-chrome` + Pataka — Product Overview

> **A tiny Rust browser & MCP server inside an instant Linux microVM that replaces 500 MB headless Chromium *and* heavy Docker code-isolation containers for AI agents.**

---

## 1. The Problem

Modern coding agents and AI apps have two massive bottlenecks:

1. **Bloated Agent Browsing:** Booting headless Chromium (Playwright / Puppeteer / Selenium) just to search GitHub, read docs, or fetch an API takes **1.5–4 seconds**, consumes **250–500 MB RAM per session**, and dumps raw HTML into the LLM context window.
2. **Slow, Heavy Code Isolation:** Running untrusted agent code and test suites in Docker containers requires a heavy daemon (Docker Desktop / Colima: 2–6 GB RAM), slow image builds, and no built-in undo, memory branching, or network write-staging.

---

## 2. The Solution: One Lightweight Stack

Pairing **`nano-chrome`** (a single Rust binary built on [RustChrome](https://github.com/RustChrome/RustChrome)'s MIT-licensed URL/scheme-gate core) with **[Pataka](https://github.com/2090-labs/pataka)** (instant Copy-on-Write Linux microVMs) gives AI agents both **fast web access** and **isolated code execution** in ~9 MB of RAM:

```mermaid
flowchart LR
    Agent["Coding Agent / AI App\n(Claude Code, Cursor, Antigravity, Codex)"]
    Agent -->|MCP stdio| Pataka["Pataka MCP Server\n(~4.5 MB RAM, 0% idle CPU)"]
    Pataka --> WebWorld["Warm World: nano-chrome\n(~4.5 MB RAM)\nsearch / open / download"]
    Pataka --> CodeWorld["Project World: main / forks\npytest, cargo test, npm test\nundo + branch + diff + apply"]
    WebWorld -->|L7 Shadow-Net\nCausal Receipts| Internet["Public Web / APIs"]
    CodeWorld -.->|Held Writes\n--shadow-net| Outbox["User Approval Outbox"]
```

---

## 3. Core Capabilities

### A. `nano-chrome` Browser Tool
* **~3 ms local overhead:** Launches, normalizes URLs, parses JSON/HTML, and exits in milliseconds.
* **3×–30× token compression:** Strips `<script>`, `<style>`, `<svg>`, and boilerplate into clean text + numbered `[e1]..[eN]` links before the LLM sees it.
* **Strict scheme-gate safety:** Blocks `javascript:`, `file://`, and `data:` navigation attacks by default.
* **Dual-mode transport:**
  * **Inside Pataka (`HTTP_PROXY`):** Raw L7 HTTP over `TcpStream` — zero TLS overhead inside the microVM, with full Pataka causal network receipts.
  * **Standalone (macOS / Linux / Windows):** Direct HTTPS via pure-Rust `rustls` (no OpenSSL dependency).
* **Built-in MCP server (`nano-chrome mcp`):** Exposes `nano_search`, `nano_open`, and `nano_download` over stdio JSON-RPC 2.0.

### B. Pataka Sandbox (Replacing Docker / Code-Isolation Containers)
* **Persistent CoW microVMs:** Memory, files, installed packages, and localhost servers survive between turns (~1 ms turn overhead).
* **Instant undo & post-mortem crash inspection:** Every turn is a checkpoint (`world_rewind`, `world_inspect_crash`).
* **Parallel fix racing (`world_fork`, `world_race`):** Fork a running environment (including live `localhost` servers with zero port collisions) to test multiple fixes side by side.
* **Safe host sync (`world_diff`, `world_apply`):** Host files never change until you inspect the diff and explicitly apply it.
* **Shadow-Internet (`--shadow-net`):** Read requests execute with audit receipts; mutating outbound requests (`POST`/`PUT`/`PATCH`/`DELETE`) are held for approval (`world_outbox`).

---

## 4. Measured Speed & Cost Benchmarks

Measured on **Apple M2 (macOS, arm64)** and projected for **AWS `us-east-1`** hosting:

| Metric | `nano-chrome` + Pataka | Headless Chromium / Docker |
| --- | --- | --- |
| **Warm world RAM** | **~9 MB** (`4.5 MB` MCP + `4.5 MB` VM) | 250–500 MB (browser) + 2–6 GB (Docker) |
| **Idle CPU** | **0.0%** | 1–5% |
| **Local execution overhead** | **~3 ms / call** | 1,500–4,000 ms cold start |
| **Page open (`example.com` / `servo.org`)** | **200–600 ms** (local) · **30–120 ms** (AWS `us-east-1`) | 1,500–5,000 ms |
| **GitHub / API search** | **750–1,100 ms** (local) · **150–350 ms** (AWS `us-east-1`) | 2,000–5,000 ms |
| **HTML → Agent Text compression** | **3.4×–29.9× smaller** | Raw DOM |
| **Sessions per 1 GB RAM** | **100+ concurrent** | 2–4 concurrent |

---

## 5. When to Escalate to a Full JS Browser
Use `nano-chrome` + Pataka as the **default fast path** (~80% of agent tasks: search, docs, GitHub, APIs, static pages, downloads, and all code/test execution). Escalate to a full JS browser (`WKWebView` / Chromium) only for the ~20% of pages that require client-side JS rendering, login sessions, or visual UI clicks/screenshots.
