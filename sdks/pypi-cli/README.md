# lingshu-cli (PyPI)

> **Lingshu** — Super Powerful Personal Assistant inspired by **NousHermes** and **OpenClaw**.  
> Blazing-fast TUI · ReAct tool loop · Multi-provider LLM · ACP protocol · Rust-native prebuilt binary.

[![PyPI](https://img.shields.io/pypi/v/lingshu-cli.svg)](https://pypi.org/project/lingshu-cli/)
[![License](https://img.shields.io/badge/License-MIT-blue.svg)](https://github.com/970205011/lingshu/blob/main/LICENSE)

---

## Installation

```bash
pip install lingshu-cli
```

On first run, the package automatically downloads the correct pre-built Rust binary for
your platform (macOS arm64/x64, Linux x64/arm64, Windows x64) from
[GitHub Releases](https://github.com/970205011/lingshu/releases).

No Rust, GCC, or build tools are required.

---

## Quick Start

```bash
# First-run setup wizard — detects API keys, writes ~/.lingshu/config.yaml
lingshu setup

# Verify your environment
lingshu doctor

# Start the interactive TUI
lingshu

# One-shot query (pipe-friendly)
lingshu "summarise the git log for today"

# Pick a specific LLM provider
lingshu --model anthropic/claude-opus-4 "explain this codebase"

# Quiet / pipe mode
lingshu --quiet "write a Rust hello-world"
```

---

## Why Lingshu?

Lingshu is a **Rust-native** autonomous coding agent and personal assistant, inspired by
the reasoning depth of **NousHermes** and the tool-use power of **OpenClaw**.

| Feature | Detail |
|---------|--------|
| **Single binary** | Self-contained prebuilt binary, < 50 ms startup, measured macOS release artifact is about 49 MB |
| **Multi-provider LLM** | Copilot · OpenAI · Anthropic · Gemini · xAI · DeepSeek · Ollama |
| **ReAct tool loop** | File, terminal, web search, memory, process, skill tools |
| **ratatui TUI** | 60 fps capable terminal UI with streaming output |
| **ACP protocol** | Built-in JSON-RPC 2.0 stdio adapter for VS Code Copilot |
| **Built-in security** | Path safety, SSRF protection, command scanning, output redaction |

---

## Supported Providers

`copilot` · `openai` · `anthropic` · `gemini` · `xai` · `deepseek` · `huggingface` · `zai` · `openrouter` · `ollama` · `lmstudio`

---

## Alternative Installation Methods

| Method | Command |
|--------|---------|
| **PyPI** | `pip install lingshu-cli` |
| **npm** | `npm install -g lingshu-cli` |
| **Cargo** | `cargo install lingshu-cli` |
| **Docker** | `docker pull ghcr.io/raphaelmansuy/lingshu:latest` |
| **Pre-built binary** | [GitHub Releases](https://github.com/970205011/lingshu/releases) |

---

## Documentation

Full docs: **[lingshu.com](https://docs.rs/lingshu-security)**

- [Quick Start](https://www.lingshu.com/getting-started/quick-start/)
- [Installation Guide](https://www.lingshu.com/getting-started/installation/)
- [CLI Commands Reference](https://www.lingshu.com/reference/cli-commands/)

---

## License

MIT © [zhou@linger](https://github.com/970205011/lingshu)
