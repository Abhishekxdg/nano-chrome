<h1 align="center">nano-chrome</h1>

<p align="center">
  <b>A tiny Rust browser &amp; MCP server for AI agents — 10× faster, 30× cheaper, 9 MB RAM instead of 500 MB Chromium.</b>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT"></a>
  <img src="https://img.shields.io/badge/built%20with-Rust-orange.svg" alt="Rust">
  <img src="https://img.shields.io/badge/MCP-stdio%20JSON--RPC%202.0-brightgreen.svg" alt="MCP">
  <img src="https://img.shields.io/badge/sandbox-Pataka%20MicroVM-purple.svg" alt="Pataka">
</p>

---

## Why nano-chrome?

Most AI agents spin up a **500 MB headless Chromium** just to search GitHub, read docs, or fetch a page. That burns RAM, takes 2–4 seconds to cold-start, and dumps bloated HTML into your LLM context window.

**nano-chrome** is a single, self-contained Rust binary built on [RustChrome](https://github.com/RustChrome/RustChrome)'s URL/scheme-gate core:

* **~3 ms local overhead** — instant cold start, zero browser daemon.
* **3×–30× fewer LLM tokens** — strips scripts, styles, SVGs, and boilerplate into clean text + numbered `[e1]..[eN]` links.
* **Built-in MCP server (`nano-chrome mcp`)** — plug directly into Claude Desktop, Cursor, Antigravity, Windsurf, or Codex in 5 lines of JSON.
* **Dual-mode transport** — works standalone over pure-Rust `rustls` HTTPS on macOS/Linux/Windows, or inside a **Pataka Linux microVM** (`HTTP_PROXY` L7 Shadow-Internet mode with ~9 MB RAM, 0% idle CPU, and causal network receipts).
* **Safe by default** — strict scheme allow-list blocks `javascript:`, `file://`, and `data:` navigation attacks.
* **Replaces Docker for AI code isolation** — paired with [Pataka](https://github.com/2090-labs/pataka), run all builds and test suites (`pytest`, `cargo test`, `npm test`) inside instant CoW Linux microVMs with undo (`world_rewind`) and parallel fix racing (`world_fork` / `world_race`).

---

## One-Click Setup (Paste into Your Coding Agent)

Want Claude Code, Cursor, Antigravity, Windsurf, or Codex to **install Pataka, build `nano-chrome`, switch your default browser, replace Docker test containers, and keep the warm ~9 MB world running** automatically?

👉 **Copy and paste the prompt from [`docs/ONE_CLICK_PROMPT.md`](docs/ONE_CLICK_PROMPT.md)** directly into your agent.

### Documentation
* **[Product Overview & Benchmarks](docs/PRODUCT.md)** — architecture, speed/RAM/cost numbers, and when to escalate to a JS browser.
* **[Agent Setup Guide](docs/SETUP_AGENTS.md)** — configs for Claude Code, Claude Desktop, Cursor, Antigravity, Windsurf, and Codex.
* **[Replacing Docker with Pataka](docs/PATAKA_SANDBOX.md)** — running all tests & untrusted code in instant CoW Linux microVMs.
* **[One-Click Copy-Paste Setup Prompt](docs/ONE_CLICK_PROMPT.md)** — fully automated setup prompt for any coding agent.
* **[Product Hunt Launch Kit](LAUNCH_PH.md)** — tagline, description, maker comment, gallery plan, and pricing model.

---

## Speed & Cost vs Headless Chromium

| Metric | `nano-chrome` (standalone / Pataka) | Headless Chromium / Playwright |
| --- | --- | --- |
| **Cold start** | **~3–200 ms** | 1,500–4,000 ms |
| **Page fetch (cloud `us-east-1`)** | **30–120 ms** | 1,500–5,000 ms |
| **RAM per session** | **~5–9 MB** | 250–500 MB |
| **Sessions per 1 GB RAM** | **100+** | 2–4 |
| **LLM input tokens / page** | **3×–30× smaller** | Raw DOM / bloated AXTree |

---

## Quick Start

### Install from source
```bash
git clone https://github.com/Abhishekxdg/nano-chrome
cd nano-chrome
cargo build --release
```

### Run the built-in benchmark
```bash
./target/release/nano-chrome bench
```

### CLI Usage
```bash
# Search GitHub or Hacker News with structured [e1..eN] agent refs
nano-chrome search --engine github "rust browser engine"
nano-chrome search --engine hn "AI coding agents" --json

# Open a page -> clean agent text + extracted links + compression stats
nano-chrome open https://servo.org --links --max-chars 1500

# Download a public file or image safely
nano-chrome download https://upload.wikimedia.org/wikipedia/commons/6/66/OpenAI_logo_2025_%28symbol%29.svg /tmp/openai.svg
```

---

## Plug into Any AI Agent (MCP)

Add `nano-chrome` to your MCP config (Claude Desktop, Cursor, Antigravity, Windsurf, Codex):

```json
{
  "mcpServers": {
    "nano-chrome": {
      "command": "/path/to/nano-chrome",
      "args": ["mcp"]
    }
  }
}
```

Exposes 3 tools over stdio JSON-RPC 2.0:
* `nano_search` — live GitHub & Hacker News search (`[e1..eN]` refs)
* `nano_open` — scheme-gated page fetch with HTML-to-text compression + link extraction
* `nano_download` — binary-safe file/image download

---

## Running Inside a Pataka MicroVM (Sandboxed Agent Mode)

When `HTTP_PROXY` is set (such as Pataka's Shadow-Internet L7 proxy at `http://127.0.0.1:8888`), `nano-chrome` automatically switches to its zero-overhead L7 transport — giving every agent request full microVM isolation and causal network receipts at ~9 MB RAM and 0% idle CPU.

---

## Roadmap

* [x] Pure-Rust dual transport (`rustls` standalone + Pataka L7 proxy)
* [x] Scheme-gate security + macOS microsecond-clock `SessionSeed` fix
* [x] HTML-to-text compression + `[e1..eN]` link extractor
* [x] Built-in stdio MCP server (`nano-chrome mcp`)
* [ ] HTTP keep-alive connection pool for sub-50 ms cloud batches
* [ ] Optional `WKWebView` / headless JS fallback tier for React/SPA pages
* [ ] Hosted `nano-chrome` Cloud API (multi-region `us-east-1` microVM pool)

## License

MIT — see [LICENSE](LICENSE). Core URL/scheme-gate logic adapted from [RustChrome](https://github.com/RustChrome/RustChrome) (MIT).
