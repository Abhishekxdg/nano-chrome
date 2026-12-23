# One-Click Copy-Paste Setup Prompt

Paste the prompt below into **Claude Code, Cursor, Antigravity, Windsurf, or Codex**.

It doesn't just install two binaries — it **rewires your coding agent's default settings and workflow** so that:
1. **`nano-chrome` + Pataka** becomes your **default browser tool** (replacing 500 MB Chromium / Playwright / WebFetch for search, docs, GitHub, and page reading).
2. **Pataka Linux microVMs** become your **default code-isolation & test environment** (replacing Docker containers and raw host execution for all builds, installs, and test runs).
3. Your **agent workflow** permanently upgrades to **branch, test, undo, diff, and apply** (`world_exec` → `world_fork`/`world_race` → `world_rewind` → `world_diff` → `world_apply`) with one warm ~9 MB `nano-chrome` world kept running at 0% idle CPU.

---

## Copy & Paste This Prompt

````text
Reconfigure my computer and my coding agent's **default settings and workflow** to use `nano-chrome` + `Pataka` as my default browser tool and default code-isolation / test-execution sandbox (replacing headless Chromium/Playwright for standard browsing and replacing Docker/code-isolation containers for running builds and tests).

Execute every step autonomously and do not stop until all settings, rules, and live verifications pass:

### Phase 1 — Install Pataka & `nano-chrome`
1. **Check environment:** Detect OS & arch (`uname -s`, `uname -m`). Confirm Apple Silicon macOS or x86_64 Linux with `/dev/kvm`, plus `git`, `cargo`, and `rustup` (install Rust if missing).
2. **Install Pataka:** If `~/.local/bin/pataka` is missing, run:
   `curl -fsSL https://raw.githubusercontent.com/2090-labs/pataka/main/install.sh | sh`
   Confirm `~/.local/share/pataka/snap` exists and create `~/.local/share/pataka/worlds` so warm worlds persist across restarts.
3. **Install `nano-chrome` (native + static Linux binary for Pataka):**
   - Clone `https://github.com/Abhishekxdg/nano-chrome` to `~/.local/src/nano-chrome` (or `git pull`).
   - Build native release (`cargo build --release`) -> copy to `~/.local/bin/nano-chrome`.
   - Build static Linux musl binary for Pataka (`aarch64-unknown-linux-musl` on Apple Silicon, `x86_64-unknown-linux-musl` on x86_64 Linux) with `RUSTFLAGS="-C linker=rust-lld -C linker-flavor=ld.lld"` -> copy to `~/.local/bin/nano-chrome-linux`.

### Phase 2 — Change My Agent's Default Settings (MCP Configs)
Detect every installed coding agent on this machine and add BOTH MCP servers (preserving existing servers):
- `pataka`: command `$HOME/.local/bin/pataka`, args `["mcp", "$HOME/.local/share/pataka/snap", "--allow-net=*", "--shadow-net", "--state=$HOME/.local/share/pataka/worlds"]`
- `nano-chrome`: command `$HOME/.local/bin/nano-chrome`, args `["mcp"]`

Update all applicable config files present on this machine:
- Claude Code (`claude mcp add ...` if `claude` CLI is installed)
- Antigravity (`~/.gemini/config/mcp_config.json`)
- Cursor (`~/.cursor/mcp.json`)
- Claude Desktop (`~/Library/Application Support/Claude/claude_desktop_config.json`)
- Windsurf (`~/.codeium/windsurf/mcp_config.json`)
- Codex (`~/.codex/config.toml`)

### Phase 3 — Override My Global Agent Workflow & Rules
Update my global agent instruction files (every one that exists, or create the one for the agent I am currently using: `~/.gemini/GEMINI.md`, `~/.claude/CLAUDE.md`, `~/.cursor/rules/nano-chrome-pataka.mdc`, `~/.codex/AGENTS.md`) by adding this permanent workflow override:

1. **Default Browser Override (`nano-chrome` + Pataka):**
   - ALWAYS use `nano-chrome` (`nano_search`, `nano_open`, `nano_download` or `pataka.world_exec` with `world: "nano-chrome"`, `workspace: "$HOME/.local/bin"`) as the **default browser tool** for web search, GitHub/HN lookups, docs, static pages, and downloads — BEFORE built-in web fetch, Playwright, or Chromium.
   - Keep the single `world: "nano-chrome"` warm (~9 MB RAM, 0% idle CPU); NEVER spawn a new world per query.
   - Escalate to a full JS browser ONLY when a page strictly requires client-side JavaScript rendering, login sessions, or visual UI clicks/screenshots.

2. **Default Code-Isolation & Test Workflow Override (Pataka Replaces Docker):**
   - NEVER spin up Docker containers or run untrusted installs/builds/tests directly on the host when Pataka is available.
   - Route ALL builds, dependency installs, scripts, and test suites (`pytest`, `npm test`, `cargo test`, `go test`, etc.) into a Pataka project world (`pataka.world_exec` / `pataka.sandbox_exec`).
   - Follow the **Pataka-first engineering loop** by default:
     1. Run & test inside `world: "<project>"` (persistent state, ~1 ms turn overhead).
     2. For risky changes or competing approaches, use `world_fork` / `world_race` in parallel (zero port conflicts).
     3. On failure or crash, use `world_inspect_crash` or `world_rewind` instead of rebuilding from scratch.
     4. Review with `world_diff` and sync passing edits back to host files with `world_apply`.
     5. Keep `--shadow-net` active so external writes are staged in `world_outbox` for explicit approval.

### Phase 4 — Keep Warm & Verify Everything Live
1. Run `~/.local/bin/nano-chrome bench` and report live timings + token compression.
2. Verify `~/.local/bin/nano-chrome mcp` responds cleanly to `initialize` + `tools/list`.
3. Warm `world: "nano-chrome"` in Pataka (if Pataka MCP is active in this session) and verify:
   - Live search (`/workspace/nano-chrome-linux search --engine github "rust browser"`)
   - Live page open (`/workspace/nano-chrome-linux open "https://example.com"`)
   - Isolated test execution inside Pataka (`python3 -c "assert 2 + 2 == 4; print('PATAKA_TESTS_OK')"`)
4. Summarize every config file and global rule file updated, confirm the warm world RAM (~9 MB), and tell me if I need to restart my agent IDE once to activate the new MCP servers.
````

---

## Ultra-Short Copy-Paste Version

````text
Switch my coding agent's default settings and workflow to `nano-chrome` + `Pataka`: install Pataka (`https://raw.githubusercontent.com/2090-labs/pataka/main/install.sh`) and `nano-chrome` (`https://github.com/Abhishekxdg/nano-chrome`, native + static Linux musl binary), register both MCP servers (`pataka` with `--allow-net=* --shadow-net --state=~/.local/share/pataka/worlds` and `nano-chrome mcp`), update my global agent rules so `nano-chrome` replaces my default browser and Pataka replaces Docker/code-isolation containers for all builds and tests (`world_exec` / `world_fork` / `world_rewind` / `world_diff` -> `world_apply`), keep one warm ~9 MB `nano-chrome` world running, and run live browser + Pataka test verifications.
````
