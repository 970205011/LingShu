# Lingshu Documentation

> **Code is law.** Every statement in this tree should be traceable to the source code under `crates/`. If a statement conflicts with the code, the code wins.

Lingshu (灵枢) is a Rust-native AI agent: a single static binary that runs a ReAct tool loop, talks to all major LLM providers, and serves three frontends (terminal TUI, gateway, editor ACP) from a shared runtime.

## Workspace Overview

```
  ┌─────────────────────────────────────────────────────────────┐
  │                       User Interface                          │
  │  lingshu-cli (TUI)  │  lingshu-gateway  │  lingshu-acp    │
  └──────────────────────┴────────────────────┴──────────────────┘
                                  │
                    ┌─────────────▼──────────────┐
                    │        lingshu-core        │
                    │  Agent · Loop · Prompt ·   │
                    │  Compression · Routing      │
                    └─────────────┬──────────────┘
          ┌──────────────────────┬┴───────────────────────┐
          │                      │                        │
  ┌───────▼───────┐   ┌──────────▼──────┐   ┌────────────▼────┐
  │ lingshu-tools │   │  lingshu-state   │   │ lingshu-security │
  │ tool registry │   │ session store,   │   │ safety scanner  │
  │ toolsets      │   │ search, analytics │   │ policy engine   │
  └───────────────┘   └──────────────────┘   └─────────────────┘
          │
  ┌───────▼───────────────────────┐
  │        lingshu-types          │
  │  Message · Tool · Error ·      │
  │  Usage · Cost · Trajectory     │
  └───────────────────────────────┘

  lingshu-cron —— cron schedule parsing and job store
  lingshu-migrate —— Hermes/OpenClaw → Lingshu import helper
```

## Crate Quick Reference

| Crate | Owns | Key Public Types |
|---|---|---|
| `lingshu-types` | Shared message/tool/error/cost types | `Message`, `AgentError`, `ToolError` |
| `lingshu-security` | Path jail, command scan, injection check | `CommandScanner`, `ApprovalPolicy` |
| `lingshu-state` | Session store, FTS search, analytics | `SessionDb` |
| `lingshu-cron` | Cron schedule parsing, job store, delivery | `CronJob`, `CronStore` |
| `lingshu-tools` | Tool registry, toolsets, backends | `ToolRegistry`, `ToolHandler` |
| `lingshu-core` | Agent, conversation loop, prompt builder, routing | `Agent`, `AgentBuilder` |
| `lingshu-cli` | TUI, clap commands, setup wizard, doctor | `CliArgs`, all subcommands |
| `lingshu-gateway` | Gateway adapters, delivery, hooks, pairing | `PlatformAdapter`, `HookRegistry` |
| `lingshu-acp` | JSON-RPC 2.0 stdio server for VS Code / Zed | `AcpServer` |
| `lingshu-migrate` | One-time Hermes/OpenClaw migration helper | `MigrationReport` |

## Editing Rules

- Every claim must be traceable to source code.
- Diagrams show what exists, not what is planned.
- Delete outdated sections rather than leaving "TODO" comments.
- When in doubt, read the code.

---

This project is derived from [EdgeCrab](https://github.com/raphaelmansuy/edgecrab). The original project code is licensed under Apache-2.0; modifications and new code in this project are released under the GNU Affero General Public License v3.0 (AGPLv3) or later.
