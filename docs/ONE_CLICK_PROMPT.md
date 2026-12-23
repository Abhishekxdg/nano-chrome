# One-Click Copy-Paste Setup Prompt

Paste the prompt below into **Claude Code, Cursor, Antigravity, Windsurf, or Codex**. Your coding agent will automatically install **Pataka**, install **`nano-chrome`**, configure MCP, keep the warm microVM world running (~9 MB RAM), switch your default browser to `nano-chrome`, replace Docker/code-isolation containers with Pataka for all tests, and verify everything end-to-end.

---

## Copy & Paste This Prompt

````text
Set up `nano-chrome` + `Pataka` on this computer as my default AI-agent browser and isolated code/test sandbox (replacing heavy Chromium browsers and Docker code-isolation containers). Execute every step autonomously and verify at the end:

1. **Check environment:**
   - Detect OS and CPU architecture (`uname -s`, `uname -m`). Confirm Apple Silicon macOS or x86_64 Linux with `/dev/kvm`, plus `git`, `cargo`, and `rustup` (install Rust via rustup if missing).

2. **Install Pataka (Linux microVM sandbox):**
   - If `~/.local/bin/pataka` is not installed, run:
     `curl -fsSL https://raw.githubusercontent.com/2090-labs/pataka/main/install.sh | sh`
   - Verify `~/.local/bin/pataka --version` and confirm the snapshot exists at `~/.local/share/pataka/snap`.
   - Create `~/.local/share/pataka/worlds` so warm worlds persist cleanly across restarts.

3. **Install `nano-chrome` (standalone + static Linux binary for Pataka):**
   - Clone `https://github.com/Abhishekxdg/nano-chrome` to `~/.local/src/nano-chrome` (or `git pull` if it already exists).
   - Build the native release binary (`cargo build --release`) and install it to `~/.local/bin/nano-chrome`.
   - Also build a static Linux musl binary for running directly inside Pataka microVMs:
     - On Apple Silicon Mac: `rustup target add aarch64-unknown-linux-musl` and build with `RUSTFLAGS="-C linker=rust-lld -C linker-flavor=ld.lld" cargo build --release --target aarch64-unknown-linux-musl`, then copy to `~/.local/bin/nano-chrome-linux`.
     - On x86_64 Linux: `rustup target add x86_64-unknown-linux-musl` and build with `RUSTFLAGS="-C linker=rust-lld -C linker-flavor=ld.lld" cargo build --release --target x86_64-unknown-linux-musl`, then copy to `~/.local/bin/nano-chrome-linux`.

4. **Configure MCP servers for my coding agent (detect which agent config exists and update safely without deleting existing servers):**
   - Add `pataka`:
     - command: `$HOME/.local/bin/pataka`
     - args: `["mcp", "$HOME/.local/share/pataka/snap", "--allow-net=*", "--shadow-net", "--state=$HOME/.local/share/pataka/worlds"]`
   - Add `nano-chrome`:
     - command: `$HOME/.local/bin/nano-chrome`
     - args: `["mcp"]`
   - Check and update the relevant config file(s) present on this machine:
     - Antigravity: `~/.gemini/config/mcp_config.json`
     - Claude Code: run `claude mcp add ...` if `claude` CLI is installed
     - Claude Desktop: `~/Library/Application Support/Claude/claude_desktop_config.json`
     - Cursor: `~/.cursor/mcp.json`
     - Windsurf: `~/.codeium/windsurf/mcp_config.json`
     - Codex: `~/.codex/config.toml`

5. **Switch my default browser & replace Docker/container test isolation in my global agent rules** (`~/.gemini/GEMINI.md`, `~/.claude/CLAUDE.md`, or equivalent):
   - Append a clearly delimited rule block instructing the agent to:
     a) **Default browser (`nano-chrome` + Pataka):** Use `nano-chrome` (`nano_search`, `nano_open`, `nano_download` or `pataka.world_exec` with `world: "nano-chrome"`, `workspace: "$HOME/.local/bin"`) as the default fast path for web search, GitHub/HN lookups, reading docs/pages, and downloading files. Reuse the single warm `world: "nano-chrome"` (~9 MB RAM, 0% idle CPU) — do not spawn new worlds per query. Escalate to a full JS browser only when client-side JS, logins, or visual UI clicks/screenshots are required.
     b) **Default code isolation & test runner (Pataka replaces Docker):** Run all untrusted code, builds, and test suites (`pytest`, `npm test`, `cargo test`, `go test`, etc.) inside Pataka microVMs (`pataka.world_exec` / `pataka.sandbox_exec`) instead of Docker containers or directly on the host. Use `world_fork` / `world_race` for parallel fix attempts, `world_rewind` for undo, and `world_diff` + `world_apply` before writing changes back to host files.

6. **Warm up & verify end-to-end:**
   - Run `~/.local/bin/nano-chrome bench` and report live timings + token compression.
   - Verify the MCP stdio handshake (`initialize` + `tools/list`) on `~/.local/bin/nano-chrome mcp`.
   - Start/warm `world: "nano-chrome"` in Pataka (if Pataka MCP is already active in this session) and run:
     - a live search (`/workspace/nano-chrome-linux search --engine github "rust browser"`)
     - a live page open (`/workspace/nano-chrome-linux open "https://example.com"`)
     - a quick isolated test inside Pataka (`python3 -c "assert 1 + 1 == 2; print('pataka test ok')"`)
   - Print a concise summary table with binary paths, updated config files, warm RAM usage, and live timings.
````

---

## Short Version (For Already-Installed Pataka Users)

````text
Install https://github.com/Abhishekxdg/nano-chrome to ~/.local/bin/nano-chrome (plus static musl binary for Pataka), add both `nano-chrome` and `pataka` (--allow-net=* --shadow-net --state=~/.local/share/pataka/worlds) to my MCP config, update my global agent rules so `nano-chrome` is my default browser tool and Pataka replaces Docker for all code isolation & tests, keep one warm `nano-chrome` world running, and run `nano-chrome bench` + a Pataka test to verify.
````
