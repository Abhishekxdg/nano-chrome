# Product Hunt Launch Kit — `nano-chrome`

## 1. Name & Tagline (≤ 60 chars)
* **Name:** `nano-chrome`
* **Tagline:** `Tiny Rust browser & MCP server for AI agents (9 MB RAM)`
* **Alt Tagline:** `10× faster, 30× cheaper web browser for AI agents in Rust`

## 2. Short Description (≤ 260 chars)
`Stop booting 500 MB Chromium just to read docs or search GitHub. nano-chrome is a single Rust binary + MCP server for AI agents: ~3 ms overhead, 3–30× smaller LLM context, built-in scheme safety, and instant Pataka Linux microVM sandboxing.`

## 3. Maker's First Comment
> Hey Product Hunt! 👋
>
> I built **nano-chrome** because I got tired of watching AI agents spin up a 500 MB headless Chrome instance, wait 3 seconds, and burn thousands of tokens on raw HTML just to read a docs page or search GitHub.
>
> **What nano-chrome does:**
> - **Single Rust binary** — works out-of-the-box on macOS/Linux/Windows (`rustls`) or inside an isolated **Pataka Linux microVM** (~9 MB RAM, 0% idle CPU).
> - **3×–30× token compression** — strips scripts, styles, and boilerplate into clean text + numbered `[e1..eN]` links before the LLM ever sees it.
> - **Built-in MCP server (`nano-chrome mcp`)** — plug into Claude Desktop, Cursor, Antigravity, or Codex in 5 lines of JSON.
> - **Honest benchmarks** — run `nano-chrome bench` locally to verify the numbers on your own machine.
>
> Built on top of RustChrome's MIT-licensed URL/scheme-gate core (we even caught and fixed a real Apple Silicon clock-collision bug along the way).
>
> Would love your feedback — what engines or agent tools should we add next?

## 4. Suggested Gallery Slides (5 images)
1. **Hero Card:** `"9 MB RAM vs 500 MB Chromium"` — side-by-side speed & memory bars.
2. **Terminal GIF / Screenshot:** Running `nano-chrome bench` + `nano-chrome open servo.org --links` showing `23.8 KB -> 3.0 KB (7.7× smaller)`.
3. **5-Line MCP Setup:** Claude / Cursor / Antigravity `mcp_config.json` snippet.
4. **Architecture Diagram:** `Agent -> MCP -> nano-chrome -> [Fast Path: 9 MB Pataka/Rust] + [Fallback: JS WebView]`.
5. **Pricing / Open Core:** Free Apache-2.0 CLI/MCP forever + Hosted Cloud API (`us-east-1`, 30–120 ms fetches, \$0.001/1k pages).

## 5. Monetization Model (Open-Core Tool)
* **Free / Apache-2.0 Open Source:** Local CLI + stdio MCP server + self-hosted Pataka binary.
* **Pro Cloud API (\$19/mo):** Hosted multi-region `us-east-1` microVM pool (30–120 ms fetches), proxy rotation, batch parallel search endpoint, and automatic JS-rendering escalation (`WKWebView`/Chromium) only when a page needs JS.
* **Team / Enterprise (\$99+/mo):** Dedicated isolated microVM pools, audit logs (causal network receipts), custom domain allowlists, and SLA.
