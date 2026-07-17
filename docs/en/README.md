# Lingshu 🧠

> **A Super AI Agent Built with Rust**

[![License](https://img.shields.io/badge/License-AGPL%20v3-blue.svg)](../../LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.95%2B-orange.svg)](https://www.rust-lang.org/)
[![Changelog](https://img.shields.io/badge/Changelog-CHANGELOG.md-blue.svg)](../../CHANGELOG.md)

Lingshu is a single static binary that runs a ReAct tool loop, talks to all major LLM providers, and serves three frontends (terminal TUI, gateway, editor ACP) from a shared runtime.

**Key Features:**
- 🚀 **Blazing Fast** — Rust-native compilation, no Python/Node.js runtime required
- 🎯 **Smart Agent** — ReAct tool loop, automatically completes complex tasks
- 🔒 **Security First** — Compile-time security checks, path isolation, command scanning
- 🌍 **Multi-Platform** — 17+ messaging platforms supported, run anywhere
- 🧩 **Highly Extensible** — MCP tool servers, plugin system, skill library

---

## Table of Contents

- [Quick Start](#quick-start)
- [Core Features](#core-features)
- [Installation](#installation)
- [Usage Guide](#usage-guide)
- [Configuration](#configuration)
- [Security Model](#security-model)
- [Architecture Overview](#architecture-overview)

---

## Quick Start (90 Seconds)

```bash
# Install
npm install -g lingshu-cli

# Configure
lingshu setup               # Interactive configuration wizard
lingshu doctor              # Verify health status

# Launch
lingshu                     # Start interactive TUI
```

**First Use Examples:**

```bash
lingshu "summarize today's git log"
lingshu --model openai/gpt-5 "review this codebase for security issues"
lingshu --model ollama/llama3.3 "explain this code offline"
lingshu --quiet "count lines in src/**/*.rs"
```

---

## Core Features

### ReAct Tool Loop

Lingshu uses a **Reason → Act → Observe** loop, automatically reasoning, calling tools, observing results until the task is complete.

### 50+ Built-in Tools

Covering file operations, terminal, web, code, AI, and management:

- **File Operations**: `file_read`, `file_write`, `file_patch`, `file_search`
- **Terminal**: `terminal`, `process`
- **Web**: `web_search`, `browser`
- **Code**: `execute_code`, `lsp_definition`, `lsp_references`
- **AI**: `delegate_task`, `mixture_of_agents`, `vision`, `tts`
- **Management**: `memory`, `skills`, `todo`, `kanban`, `checkpoint`

### 17+ Messaging Gateways

Supports Feishu, DingTalk, WeCom, Telegram, Discord, Slack, WhatsApp, and more.

### Persistent Memory

Three-layer memory system:
- MEMORY.md — Free-form notes
- SQLite session history — Full-text search support
- Honcho cross-session user model — Semantic memory

### Plugin System

Four plugin types supported:
- `skill` — Skill plugins
- `tool-server` — Tool server plugins
- `script` — Script plugins (Rhai)
- `hermes` — Hermes-compatible plugins

### MCP Integration

Full support for Model Context Protocol. Connect any MCP server to use its tools.

---

## Installation

### Method 1: npm (Recommended, no Rust needed)

```bash
npm install -g lingshu-cli
lingshu update              # Update to latest version
lingshu setup               # Configure
```

### Method 2: pip (no Rust needed)

```bash
pip install lingshu-cli
# Or install in isolation with pipx
pipx install lingshu-cli
```

### Method 3: cargo

```bash
cargo install lingshu-cli
lingshu setup && lingshu doctor && lingshu
```

### Method 4: Build from Source

```bash
git clone https://github.com/970205011/lingshu
cd lingshu
cargo build --workspace --release         # ~15 minutes for first build
./target/release/lingshu setup
```

---

## Usage Guide

### Interactive TUI

Launch into the interactive terminal interface:

```
┌────────────────────────────────────────────────────────────┐
│  output area (markdown-rendered, mouse-scrollable)          │
│  ⚙  file_read  src/main.rs                                  │
│     → 342 lines read                                        │
│                                                             │
│  The `main` function initializes the agent loop and...      │
├────────────────────────────────────────────────────────────┤
│ ● openai/gpt-5              1,234t  $0.023  [/commands]  │
├────────────────────────────────────────────────────────────┤
│ ❯ Type your message…                                        │
└────────────────────────────────────────────────────────────┘
```

### Slash Commands

Enter these commands in the TUI:

| Command | Function |
|---------|----------|
| `/help` | Show help |
| `/model [provider/model]` | Switch LLM model |
| `/retry` | Retry last message |
| `/undo` | Undo last turn |
| `/stop` | Abort current operation |
| `/tools` | List available tools |
| `/plugins` | Manage plugins |
| `/skills` | Manage skills |
| `/memory` | View/edit memory |
| `/cost` | Show session cost |

### Command Line Mode

```bash
lingshu "prompt here"            # Launch TUI and auto-submit
lingshu --quiet "prompt"         # Banner-free, pipe-safe output
lingshu --model openai/gpt-5 "deep code review"
lingshu --toolset web,file "research task"
lingshu -S skill1,skill2 "use these skills"
```

---

## Configuration

Configuration file is located at `~/.lingshu/config.yaml`:

```yaml
model:
  default: "openai/gpt-5"
  max_iterations: 90

security:
  path_jail: true
  ssrf_protection: true

terminal:
  backend: local

mcp_servers:
  filesystem:
    command: "npx"
    args: ["-y", "@modelcontextprotocol/server-filesystem", "/tmp/workspace"]

plugins:
  enabled:
    - github-tools
```

---

## Security Model

Security is compiled in, not patched on:

| Layer | Mechanism |
|-------|-----------|
| **File I/O** | Path normalization, `allowed_roots` check |
| **Web Tools** | SSRF protection, blocks private IP ranges |
| **Terminal** | Command injection scanning, 8 dangerous categories |
| **Context Files** | Prompt injection pattern scanning |
| **Code Execution** | API key stripping, whitelist tools |
| **Skill Installation** | 23-pattern threat scanner |
| **LLM Output** | Automatic secret and token redaction |

---

## Architecture Overview

Lingshu uses a strict layered architecture following DAG principles:

```
┌─────────────────────────────────────────────────────────────┐
│  lingshu-cli (TUI)  │  lingshu-gateway  │  lingshu-acp   │
└──────────────────────┴────────────────────┴─────────────────┘
                                  │
                    ┌─────────────▼──────────────┐
                    │        lingshu-core        │
                    │  Agent · Loop · Prompt ·   │
                    └─────────────┬──────────────┘
          ┌──────────────────────┬┴───────────────────────┐
          │                      │                        │
  ┌───────▼───────┐   ┌──────────▼──────┐   ┌────────────▼────┐
  │ lingshu-tools │   │  lingshu-state   │   │ lingshu-security │
  └───────────────┘   └──────────────────┘   └─────────────────┘
          │
  ┌───────▼───────────────────────┐
  │        lingshu-types          │
  │  Message · Tool · Error ·      │
  └───────────────────────────────┘
```

For detailed architecture documentation, see [Project Overview](./project-overview.md).

---

## License

This project is derived from [EdgeCrab](https://github.com/raphaelmansuy/edgecrab). The original project code is licensed under Apache-2.0; modifications and new code in this project are released under the GNU Affero General Public License v3.0 (AGPLv3) or later.