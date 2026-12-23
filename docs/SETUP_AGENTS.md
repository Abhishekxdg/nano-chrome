# Switching Browsers & Sandboxes Inside Coding Agents

This guide shows how to make **`nano-chrome` + Pataka** the default browser tool and isolated test runner across popular coding agents and AI apps.

> **Want to skip manual steps?** Paste the [One-Click Setup Prompt](./ONE_CLICK_PROMPT.md) directly into your coding agent — it installs Pataka, builds `nano-chrome`, configures MCP, keeps the warm world running, and verifies everything automatically.

---

## 1. Prerequisites

Install **Pataka** (Apple Silicon Mac or x86-64 Linux with KVM, ~2.5 GB disk, no root):

```sh
curl -fsSL https://raw.githubusercontent.com/2090-labs/pataka/main/install.sh | sh
```

Build and install **`nano-chrome`** (native + static Linux binary for Pataka):

```sh
git clone https://github.com/Abhishekxdg/nano-chrome ~/.local/src/nano-chrome
cd ~/.local/src/nano-chrome
cargo build --release
mkdir -p ~/.local/bin
cp target/release/nano-chrome ~/.local/bin/nano-chrome
```

*(Optional — for running `nano-chrome` directly inside Pataka's Linux microVM from macOS):*

```sh
rustup target add aarch64-unknown-linux-musl
RUSTFLAGS="-C linker=rust-lld -C linker-flavor=ld.lld" \
  cargo build --release --target aarch64-unknown-linux-musl
cp target/aarch64-unknown-linux-musl/release/nano-chrome ~/.local/bin/nano-chrome-linux-arm64
```

---

## 2. Configure Your Coding Agent / AI App

### Option A: Claude Code (CLI)
Register both **Pataka** (code isolation + warm microVMs) and **`nano-chrome`** (standalone MCP browser):

```sh
# 1. Pataka microVM sandbox (persists worlds across restarts, Shadow-Net enabled)
claude mcp add pataka -- ~/.local/bin/pataka mcp ~/.local/share/pataka/snap \
  --allow-net=* --shadow-net --state=~/.local/share/pataka/worlds

# 2. nano-chrome standalone MCP browser (works even without Pataka)
claude mcp add nano-chrome -- ~/.local/bin/nano-chrome mcp
```

### Option B: Cursor / Windsurf / Claude Desktop / Antigravity (`mcp_config.json`)
Add to your MCP config file (replace `/Users/YOU` with your actual home directory):

* **Antigravity:** `~/.gemini/config/mcp_config.json`
* **Cursor:** `~/.cursor/mcp.json`
* **Claude Desktop (macOS):** `~/Library/Application Support/Claude/claude_desktop_config.json`
* **Windsurf:** `~/.codeium/windsurf/mcp_config.json`

```json
{
  "mcpServers": {
    "pataka": {
      "command": "/Users/YOU/.local/bin/pataka",
      "args": [
        "mcp",
        "/Users/YOU/.local/share/pataka/snap",
        "--allow-net=*",
        "--shadow-net",
        "--state=/Users/YOU/.local/share/pataka/worlds"
      ]
    },
    "nano-chrome": {
      "command": "/Users/YOU/.local/bin/nano-chrome",
      "args": ["mcp"]
    }
  }
}
```

### Option C: OpenAI Codex CLI (`~/.codex/config.toml`)
```toml
[mcp_servers.pataka]
command = "/Users/YOU/.local/bin/pataka"
args = ["mcp", "/Users/YOU/.local/share/pataka/snap", "--allow-net=*", "--shadow-net", "--state=/Users/YOU/.local/share/pataka/worlds"]

[mcp_servers.nano-chrome]
command = "/Users/YOU/.local/bin/nano-chrome"
args = ["mcp"]
```

---

## 3. Add the Global Agent Rule (Switch Browser + Replace Docker Containers)

Add this snippet to your agent's global instructions (`~/.gemini/GEMINI.md`, `~/.claude/CLAUDE.md`, or Cursor User Rules):

```markdown
## Default Browser & Code Isolation (nano-chrome + Pataka)

1. **Web & Research Default (`nano-chrome`):**
   - Prefer `nano_search` / `nano_open` / `nano_download` (or `pataka.world_exec` with `world: "nano-chrome"`, `workspace: "~/.local/bin"`) for GitHub/HN lookups, documentation, static web pages, and file downloads.
   - Keep the single `world: "nano-chrome"` warm (~9 MB RAM, 0% idle CPU); do not spawn new worlds per query.
   - Fall back to a full JS browser only when a page requires client-side JS rendering, login sessions, or visual UI interaction.

2. **Code Isolation & Tests Default (Pataka replaces Docker):**
   - Run all untrusted code, dependency installs, builds, and test suites (`pytest`, `npm test`, `cargo test`, `go test`) inside Pataka microVMs (`pataka.world_exec` / `pataka.sandbox_exec`) instead of Docker containers or running directly on the host.
   - Use `world_fork` / `world_race` to test competing fixes in parallel, `world_rewind` to undo bad edits, and `world_diff` + `world_apply` before modifying host files.
```

---

## 4. Verify It Works

Run these two checks in your agent:
1. **Browser check:** Ask your agent to run `nano_open` on `https://servo.org` — it should return compressed text + `[e1..eN]` links in `< 1s`.
2. **Sandbox test check:** Ask your agent to run your project's unit tests inside Pataka (`pataka.world_exec`) — it should execute inside the isolated Linux microVM and return clean output without Docker running.
