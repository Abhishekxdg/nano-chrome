# Replacing Docker & Code-Isolation Containers with Pataka

AI coding agents traditionally use **Docker / DevContainers** to isolate code execution and test runs. Docker works, but it costs **2–6 GB of RAM**, requires a background VM daemon, takes seconds per container start, and gives you no built-in undo or live branching.

**Pataka** replaces Docker for AI-agent isolation with **instant Copy-on-Write Linux microVMs** (~4.5 MB RAM per warm world, `0.0%` idle CPU, ~1 ms turn overhead).

---

## 1. Docker vs. Pataka for AI Agents

| Capability | Docker / DevContainers | Pataka MicroVMs |
| --- | --- | --- |
| **Idle RAM overhead** | 2–6 GB (Docker Desktop / Colima) | **~4.5 MB** MCP + **~4.5 MB** per warm world |
| **Idle CPU** | 1–5% | **0.0%** |
| **Turn / start latency** | 500 ms–5 s | **~1–3 ms** warm turn |
| **Undo a broken edit / bad install** | Rebuild container | **`world_rewind`** (instant checkpoint restore) |
| **Test 3 fixes in parallel** | 3 containers + port conflicts | **`world_fork` / `world_race`** (O(1) CoW, each has its own `localhost:3000`) |
| **Crash debugging** | Read stdout logs after exit | **`world_inspect_crash`** (frozen Python stack & live variables) |
| **Outbound network safety** | All-or-nothing `--network none` | **`--shadow-net`** (reads allowed + logged; writes held in `world_outbox`) |
| **Host file safety** | Bind mount mutates host directly | **`world_diff` → `world_apply`** (conflict-checked explicit apply) |

---

## 2. Keeping `nano-chrome` Warm Inside Pataka

Pataka worlds are lazy and ultra-cheap:
* Start Pataka MCP with `--state=~/.local/share/pataka/worlds` so your warm worlds persist cleanly across agent restarts.
* Reuse **one** persistent world (`world: "nano-chrome"`) for all web lookups, and **one** world per code repository (`world: "<repo-name>"`) for builds and tests.
* Measured live on Apple Silicon (M2):
  * `pataka mcp` process: **~4.5 MB RSS**, `0.0%` CPU
  * `pataka world-vm` (`nano-chrome`): **~4.5 MB RSS**, `0.0%` CPU
  * Snapshot capture per turn: **0.03–0.3 ms**

---

## 3. Running All Tests Inside Pataka

Instead of running `docker run ... pytest` or mutating your host environment directly:

1. **Bind your project workspace** on the first turn:
   ```text
   world_exec(world="my-app", workspace="/path/to/my-app", command="pytest -q")
   ```
2. **Fork to try risky refactors safely:**
   ```text
   world_fork(src_world="my-app", new_world="fix-a")
   world_fork(src_world="my-app", new_world="fix-b")
   ```
3. **Inspect & apply only passing changes back to your Mac:**
   ```text
   world_diff(world="fix-a")
   world_apply(world="fix-a")
   ```
4. **Clean up temporary branches:**
   ```text
   world_delete(world="fix-b")
   ```

---

## 4. Security Checklist
* **Zero host leakage:** Code running inside a Pataka world cannot touch files outside `/workspace` or mutate host files without `world_apply`.
* **Zero secret leakage:** Pass API keys via `--secret=KEY=val@host` so the microVM never sees the raw secret.
* **No raw TLS tunneling:** Under `--shadow-net`, raw TCP/TLS tunnels are blocked; L7 HTTP requests go through Pataka's proxy and produce a **causal network receipt** on every turn.
