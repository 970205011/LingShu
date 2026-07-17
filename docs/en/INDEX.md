# Lingshu Documentation

> **Code is law.** Every statement in this tree should be traceable to the source code under `crates/`. If a statement conflicts with the code, the code wins.

Lingshu (灵枢) is a Rust-native AI agent: a single static binary that runs a ReAct tool loop, talks to all major LLM providers, and serves three frontends (terminal TUI, gateway, editor ACP) from a shared runtime.

## Table of Contents

### Quick Start

- [README.md](./README.md) — Installation and usage instructions

### Architecture

- [Project Overview](./project-overview.md) — Complete architecture overview

### Crate Documentation

#### Foundation Types Layer
- [lingshu-types](./crates/lingshu-types.md) — Shared type definitions

#### Foundation Service Layer
- [lingshu-security](./crates/lingshu-security.md) — Security protection module
- [lingshu-llm](./crates/lingshu-llm.md) — LLM abstraction layer
- [lingshu-embedding](./crates/lingshu-embedding.md) — Vectorization service
- [lingshu-state](./crates/lingshu-state.md) — Storage layer
- [lingshu-cron](./crates/lingshu-cron.md) — Scheduled task scheduling
- [lingshu-mcp](./crates/lingshu-mcp.md) — MCP tool server integration

#### Tools Layer
- [lingshu-tools](./crates/lingshu-tools.md) — Tool implementation layer (50+ tools)
- [lingshu-lsp](./crates/lingshu-lsp.md) — Language Server Protocol integration

#### Core Layer
- [lingshu-core](./crates/lingshu-core.md) — Core orchestration layer
- [lingshu-plugins](./crates/lingshu-plugins.md) — Plugin system

#### Gateway Layer
- [lingshu-gateway](./crates/lingshu-gateway.md) — Messaging gateway
- [lingshu-acp](./crates/lingshu-acp.md) — ACP protocol integration
- [lingshu-sdk-core](./crates/lingshu-sdk-core.md) — SDK core

#### Entry Layer
- [lingshu-cli](./crates/lingshu-cli.md) — CLI interface
- [lingshu-sdk](./crates/lingshu-sdk.md) — Unified SDK entry

---

This project is derived from [EdgeCrab](https://github.com/raphaelmansuy/edgecrab). The original project code is licensed under Apache-2.0; modifications and new code in this project are released under the GNU Affero General Public License v3.0 (AGPLv3) or later.