# 002 — Architecture & Runtime

Brutal comparison of how each agent is **built**, **shipped**, and **run**.

---

## Stack at a glance

| Dimension | Hermes | Lingshu |
|-----------|--------|----------|
| Language | Python 3.11+ | Rust (edition 2024, MSRV 1.95) |
| Package manager | uv / pip | cargo |
| LLM abstraction | In-tree + provider plugins | `edgequake-llm` crate |
| UI (modern) | React/Ink (`ui-tui/`) + WS gateway | ratatui + crossterm |
| UI (classic) | prompt_toolkit (`cli.py`) | Same TUI (no separate classic) |
| Agent ↔ UI coupling | **Out-of-process** JSON-RPC (`tui_gateway/`) | **In-process** `StreamEvent` channel |
| Desktop | Electron app | None |
| Default binary | `hermes` (Python entry) | `lingshu` (static release) |

---

## Process model

### Hermes: multi-process, UI-survivable

```text
┌─────────────┐     JSON-RPC      ┌──────────────────┐
│  ui-tui     │ ◄──────────────► │ tui_gateway      │
│  (Node/React)│                  │ (Python server)  │
└─────────────┘                   └────────┬─────────┘
                                           │
                                           ▼
                                  ┌──────────────────┐
                                  │ AIAgent          │
                                  │ (run_agent.py)   │
                                  └──────────────────┘
```

**Pros**
- UI crash ≠ agent death (`gatewayRecovery.ts`)
- Same gateway serves TUI, desktop, web dashboard PTY
- React component testability (71 test files under `ui-tui/src/__tests__/`)

**Cons**
- Startup latency + Node memory footprint
- Documented OOM from verbose tool trails → Ink render explosion (`ui-tui/src/config/limits.ts`)
- RPC boundary complexity (`turnController.ts`, `STREAM_BATCH_MS`)

### Lingshu: single binary, direct dispatch

```text
┌─────────────────────────────────────────────┐
│ lingshu-cli (one process)                  │
│  app.rs ──► StreamEvent ──► ratatui frame   │
│       └──► Agent::run_conversation (core)   │
└─────────────────────────────────────────────┘
```

**Pros**
- No JSON-RPC hop; lower latency
- Rust avoids Node-style render-tree OOM
- Simpler deploy (one artifact)

**Cons**
- **`app.rs` monolith ~34k lines** (June 2026; partial extraction to `app/` submodules)
- UI regression risk — hard to unit-test full render stack
- No "restart UI only" without killing agent

**Verdict:** **Different tradeoffs (≠)**. Hermes optimizes **surface area + resilience**. Lingshu optimizes **simplicity + resource use**.

---

## Module / crate map

### Hermes (Python monolith + packages)

| Area | Path | Lines (order of magnitude) |
|------|------|---------------------------|
| Agent core | `run_agent.py`, `agent/` | Central |
| Tools | `tools/*.py`, `tools/environments/` | 40+ modules |
| CLI | `hermes_cli/main.py`, `commands.py` | Large |
| Gateway | `gateway/run.py`, `gateway/platforms/` | 20+ adapters |
| Plugins | `plugins/**` | 100+ dirs |
| TUI | `ui-tui/`, `tui_gateway/server.py` | 10k+ in gateway alone |
| State | `hermes_state.py` | SQLite FTS5 |

### Lingshu (Rust workspace — 20 crates)

Dependency waist (from `AGENTS.md`):

```text
lingshu-types → security → tools → state → core → {cli, gateway, acp, migrate, proxy}
```

| Crate | Responsibility |
|-------|----------------|
| `lingshu-core` | Agent, loop, compression, goals, steering, routing |
| `lingshu-tools` | 80+ tools, registry, toolsets |
| `lingshu-gateway` | 17 platform adapters, delivery, pairing |
| `lingshu-cli` | TUI + subcommands (largest crate) |
| `lingshu-state` | SQLite WAL + FTS5 |
| `lingshu-proxy` | OpenAI-compat subscription bridge |
| `lingshu-acp` | VS Code JSON-RPC stdio |
| `lingshu-lsp` | 25 LSP tools |
| `lingshu-plugins` | Plugin discovery (subprocess JSON-RPC ADR) |
| `lingshu-migrate` | Hermes + OpenClaw import |
| `lingshu-sdk-core` + Python/Node SDKs | Programmatic API |

**Verdict:** **Lingshu leads internal boundaries** (explicit crates, `#![deny(clippy::unwrap_used)]` in prod). **Hermes leads horizontal extensibility** (plugins without recompile).

---

## Configuration & state layout

| Asset | Hermes | Lingshu |
|-------|--------|----------|
| Main config | `~/.hermes/config.yaml` | `~/.lingshu/config.yaml` |
| Gateway config | `~/.hermes/gateway-config.yaml` | `gateway.*` section in main config |
| Secrets | `~/.hermes/.env`, `auth.json` | `~/.lingshu/.env`, `auth.json` |
| Sessions DB | `hermes_state.py` → SQLite | `lingshu-state` → `sessions.db` |
| Memories | `~/.hermes/memories/` | `~/.lingshu/memories/` |
| Skills | `~/.hermes/skills/` + bundled | `~/.lingshu/skills/` + sync |
| Checkpoints | `~/.hermes/checkpoints/` (shadow git) | `~/.lingshu/checkpoints/` |
| Profiles | `~/.hermes/profiles/<name>/` | `~/.lingshu/profiles/<name>/` (`profile.rs`) |
| Skin | `~/.hermes/skin.yaml` | `~/.lingshu/skin.yaml` |

**Verdict:** **Parity** on layout — Lingshu deliberately mirrors Hermes for migration (`lingshu-migrate`).

---

## Deployment profiles

| Profile | Hermes | Lingshu |
|---------|--------|----------|
| Developer laptop | `hermes` / `hermes --tui` | `lingshu` / `cargo run` |
| Always-on gateway | `hermes gateway` | `lingshu gateway` |
| IDE agent | `hermes acp` | `lingshu acp` |
| Android/Termux | Supported | `termux` feature flag + compact UI |
| Docker | Documented | Less first-class |
| Windows native | First-class + WSL docs | Rust cross-compile possible; Hermes more mature |

**Verdict:** **Hermes leads platform docs & Windows story**. **Lingshu leads binary deploy & Termux**.

---

## Hot-swap & runtime mutation

| Capability | Hermes | Lingshu |
|------------|--------|----------|
| Model switch mid-session | `/model` | `/model` + instant hot-swap |
| Provider switch | `/model --provider` | `/provider`, `/model` |
| Tool enable/disable | `/tools disable` | `/tools`, toolset policy |
| MCP reload | `/reload-mcp` | `/reload-mcp` |
| Config reload | Partial (`/reload`) | Partial |

Lingshu `Agent` uses `Arc<RwLock<>>` for hot-swap without process restart.

**Verdict:** **Parity** with Lingshu slight edge on **model hot-swap UX** (spec 002-tui parity work).

---

## Technical debt (honest)

| Debt | Hermes | Lingshu |
|------|--------|----------|
| Largest file | `tui_gateway/server.py` (~10k) | `lingshu-cli/src/app.rs` (~34k) |
| Plugin security | skills_guard + scanner | skills_guard + plugin guard |
| i18n | zh-Hans docs exist | Not started (gap 025) |
| Provider plugin API | Mature | Compile-time catalog (gap 009) |

**Grades**

| Dimension | Hermes | Lingshu |
|-----------|--------|----------|
| Modular boundaries | B | A− |
| Deploy simplicity | C (Python+Node) | A |
| UI architecture | A− (multi-surface) | B (monolith debt) |
| Extension without fork | A | C+ |

See also: [specs/002-tui-hemes-vs-lingshu/001-architecture-and-stack.md](../002-tui-hemes-vs-lingshu/001-architecture-and-stack.md)
