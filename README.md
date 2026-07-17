# Lingshu 灵枢 🧠

> **A Super AI Agent Built with Rust**

[![License](https://img.shields.io/badge/License-AGPL%20v3-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.95%2B-orange.svg)](https://www.rust-lang.org/)
[![Changelog](https://img.shields.io/badge/Changelog-CHANGELOG.md-blue.svg)](CHANGELOG.md)

---

## Documentation

- [English Documentation](./docs/en/README.md)
- [中文文档](./docs/zh/README.md)

Lingshu is a single static binary that runs a ReAct tool loop, talks to all major LLM providers, and serves three frontends (terminal TUI, gateway, editor ACP) from a shared runtime.

**Key Features:**
- 🚀 **Blazing Fast** — Rust-native compilation, no Python/Node.js runtime required
- 🎯 **Smart Agent** — ReAct tool loop, automatically completes complex tasks
- 🔒 **Security First** — Compile-time security checks, path isolation, command scanning
- 🌍 **Multi-Platform** — 17+ messaging platforms supported, run anywhere
- 🧩 **Highly Extensible** — MCP tool servers, plugin system, skill library

---

## Quick Start

### Install

```bash
# npm (no Rust needed)
npm install -g lingshu-cli

# pip (no Rust needed)
pip install lingshu-cli

# cargo
cargo install lingshu-cli

# Build from source
git clone https://github.com/970205011/lingshu
cd lingshu
cargo build --workspace --release
```

### Use

```bash
lingshu setup               # Interactive configuration wizard
lingshu doctor              # Verify health status
lingshu                     # Start interactive TUI
```

### Quick Examples

```bash
lingshu "summarize today's git log"
lingshu --model openai/gpt-5 "review this codebase for security issues"
lingshu --model ollama/llama3.3 "explain this code offline"
lingshu --quiet "count lines in src/**/*.rs"
```

---

This project is derived from [EdgeCrab](https://github.com/raphaelmansuy/edgecrab). The original project code is licensed under Apache-2.0; modifications and new code in this project are released under the GNU Affero General Public License v3.0 (AGPLv3) or later.