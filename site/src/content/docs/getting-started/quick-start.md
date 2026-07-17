---
title: Quick Start
description: Get Lingshu running in under 90 seconds. Install via npm, pip, or cargo. Run the setup wizard and launch your first autonomous coding session.
sidebar:
  order: 1
---

Lingshu is a **Super Powerful Personal Assistant** inspired by NousHermes and OpenClaw —
a single static binary, no runtime dependencies, no daemon, no Python venv required.

```
Install --> lingshu setup --> lingshu doctor --> lingshu
   |              |                  |                |
npm/pip/cargo  writes config     verifies keys    TUI starts
```

---

## Prerequisites

- At least one LLM access method: GitHub Copilot subscription, an API key, or a local Ollama instance
- **For npm install:** Node.js 18+
- **For pip install:** Python 3.10+
- **For cargo install:** Rust 1.86+ (optional — only needed for building from source)

---

## Installation

### Option A: npm (no Rust required)

```bash
npm install -g lingshu-cli
```

Downloads a pre-built native binary for your platform automatically. This is the fastest path if you already have Node.js.

### Option B: pip (no Rust required)

```bash
pip install lingshu-cli
```

Downloads a pre-built native binary on first run. Use `pipx install lingshu-cli` for an isolated install.

### Option C: cargo (compile from source)

```bash
cargo install lingshu-cli
```

### Option D: Build from source

```bash
git clone https://github.com/970205011/lingshu
cd lingshu
cargo build --release
# Binary is at ./target/release/lingshu
cp ./target/release/lingshu ~/.local/bin/  # add to PATH
```

### Option E: Docker

```bash
docker pull ghcr.io/raphaelmansuy/lingshu:latest
docker run -it --rm \
  -e GITHUB_TOKEN="$GITHUB_TOKEN" \
  -v "$HOME/.lingshu:/root/.lingshu" \
  ghcr.io/raphaelmansuy/lingshu:latest
```

See [Docker guide](/user-guide/docker/) for full production setup.

---

## Step 1 — Guided Setup

```bash
lingshu setup
```

The wizard detects your API keys from the environment, lets you choose a provider, and writes `~/.lingshu/config.yaml`:

```
Lingshu Setup Wizard
──────────────────────────────────────────────────────────
✓ Detected GitHub Copilot (GITHUB_TOKEN)
✓ Detected OpenAI (OPENAI_API_KEY)

Choose LLM provider:
  [1] copilot      (GitHub Copilot — gpt-4.1-mini)  <- auto-detected
  [2] openai       (OpenAI — GPT-4.1, GPT-5, o3/o4)
  [3] anthropic    (Anthropic — Claude 4.5/4.6)
  [4] ollama       (local Ollama — llama3.3)
  ...

Provider [1]: 1

✓ Config written to ~/.lingshu/config.yaml
✓ Created ~/.lingshu/memories/
✓ Created ~/.lingshu/skills/
```

Supported providers: `copilot` · `openai` · `anthropic` · `google` (Gemini) · `vertexai` · `xai` (Grok) · `deepseek` · `mistral` · `groq` · `huggingface` · `zai` · `openrouter` · `ollama` · `lmstudio`. See [Provider Overview](/providers/overview/).

:::note[Already have hermes-agent config?]
Run `lingshu migrate` to import Hermes state, or `lingshu claw migrate` to
import the Lingshu-native subset of an OpenClaw home.
:::

---

## Step 2 — Verify Health

```bash
lingshu doctor
```

```
Lingshu Doctor
──────────────────────────────────────────────────────────
✓  Config file         ~/.lingshu/config.yaml
✓  State directory     ~/.lingshu/
✓  Memories            ~/.lingshu/memories/
✓  Skills              ~/.lingshu/skills/
✓  GitHub Copilot      GITHUB_TOKEN set
✓  OpenAI              OPENAI_API_KEY set
✓  Provider ping       copilot/gpt-4.1-mini --> OK (312 ms)
──────────────────────────────────────────────────────────
All checks passed.
```

If a check fails, see [Configuration](/user-guide/configuration/) or [Provider Overview](/providers/overview/).

---

## Step 3 — Start Chatting

### Interactive TUI (default)

```bash
lingshu
```

The TUI opens with a full-screen editor. Type your prompt and press **Enter**. Use **Shift+Enter** for multi-line input.

### One-shot prompt (headless)

```bash
lingshu "summarise the git log for today"
lingshu --quiet "count lines in src/**/*.rs"   # no banner, pipe-safe
```

### Specify model

```bash
lingshu --model openai/gpt-4o "review this PR"
lingshu --model ollama/llama3.3 "run completely offline"
```

### Continue the last session

```bash
lingshu -C                          # resume last CLI session
lingshu -C "refactor-api"           # resume named session
lingshu --session <id>              # resume by exact session ID
```

### Preload skills

```bash
lingshu -S git-workflow "review this branch"
lingshu -S security,refactor        # comma-separated
```

See [Skills](/features/skills/) for creating your own.

### Parallel isolation with worktrees

```bash
lingshu -w "explore performance improvements"
# Opens Lingshu in an isolated git worktree so changes don't pollute main
```

See [Worktrees](/user-guide/worktrees/) for the full workflow.

---

## TUI Quick Reference

Once inside the TUI, type `/help` to see all commands. Key shortcuts:

| Key | Action |
|-----|--------|
| `Enter` | Submit prompt |
| `Shift+Enter` | Insert newline |
| `Ctrl+C` | Interrupt running tool |
| `Ctrl+L` | Clear screen |
| `Ctrl+U` | Clear input line |
| `Alt+Up/Down` | Scroll output |
| `Ctrl+Home` / `Ctrl+End` | Jump to top / bottom |

| Slash command | Action |
|---------------|--------|
| `/model provider/model` | Hot-swap LLM mid-session |
| `/new` | Start a fresh session |
| `/help` | Full command reference |
| `/skin [name]` | Browse or switch skin preset (`/theme` alias) |
| `/memory` | View loaded memories |
| `/tools` | List active tools |

Full slash command reference: [Slash Commands](/reference/slash-commands/).

---

## SDK Quick Start

### Python SDK

```bash
pip install lingshu-sdk
```

```python
from lingshu import Agent

agent = Agent(model="openai/gpt-4o")
reply = agent.chat("Explain Rust ownership in 3 sentences")
print(reply)
```

Full docs: [Python SDK](/integrations/python-sdk/).

### Node.js / TypeScript SDK

```bash
npm install lingshu-sdk
```

```typescript
import { Agent } from "lingshu-sdk";

const agent = new Agent({ model: "openai/gpt-4o" });
const reply = await agent.chat("Write a TypeScript hello-world");
console.log(reply);
```

Full docs: [Node.js SDK](/integrations/node-sdk/).

---

## Next Steps

```
Quick Start --> Configuration --> Features --> Reference
                     |                |
               providers/          skills/
               overview.md        tools.md
```

| Goal | Where to go |
|------|-------------|
| Configure providers, toolsets, memory | [Configuration](/user-guide/configuration/) |
| Switch or add providers | [Provider Overview](/providers/overview/) |
| Understand the TUI in depth | [TUI Interface](/features/tui/) |
| Enable messaging platforms | [Messaging Gateways](/user-guide/messaging/) |
| Create custom skills | [Your First Skill](/guides/first-skill/) |
| Run on a server | [Self-Hosting](/guides/self-hosting/) |
| All CLI flags | [CLI Reference](/reference/cli-commands/) |

---

## Pro Tips

**Write better prompts.** Include context upfront: "In this Rust workspace using tokio 1.x, add a health-check endpoint to the axum server in crates/api/src/main.rs." The agent reads your AGENTS.md automatically, so put project conventions there once.

**Use one-shot mode for scripts.** `lingshu --quiet "count total test files"` pipes perfectly into shell scripts — no banner, no TUI, just the answer.

**Alias common invocations.** Add to your shell config:
```bash
alias ec='lingshu'
alias ecs='lingshu --quiet'
alias ecc='lingshu -C'   # continue last session
```

**Let the agent see your codebase.** Start `lingshu` from your project root — it auto-loads `AGENTS.md` from the current directory and all parent directories. The more context it has, the fewer clarifying questions it asks.

**Control costs.** Add `display: { show_cost: true }` to `config.yaml` to see token usage after every response. Use `copilot` or `ollama` for exploration, and `openai/gpt-5` or `openai/gpt-4o` for deeper review.

---

## Frequently Asked Questions

**Q: I ran `lingshu setup` but `lingshu doctor` shows my API key is missing.**

Check that you exported the key in the same shell session (or have it in `~/.lingshu/.env`). `lingshu` reads `~/.lingshu/.env` automatically at startup — add `OPENAI_API_KEY=sk-...` there for a persistent solution.

**Q: The agent ran a command that changed my files. How do I undo?**

All file writes use atomic operations (write temp → rename). Undo is via git: `git diff` to see changes, `git checkout -- .` to revert. Use `lingshu -w` (worktree mode) for risky operations — changes are isolated to a separate branch.

**Q: How do I stop the agent mid-task?**

Press `Ctrl+C`. This cancels the current tool execution and LLM generation. The session history is preserved — you can continue from where you left off.

**Q: Can I use Lingshu without an internet connection?**

Yes. Point it at a local Ollama instance:
```bash
# Start Ollama with any model
ollama pull llama3.3
lingshu --model ollama/llama3.3 "explain this code"
```
Set `LINGSHU_MODEL=ollama/llama3.3` in `~/.lingshu/.env` for a permanent default.

**Q: How do I run the same prompt on multiple files?**

Write a prompt that uses tool calls, or use the `--quiet` flag in a shell loop:
```bash
for f in src/**/*.rs; do
  lingshu --quiet "summarise $f in one sentence" >> summaries.txt
done
```

**Q: The agent keeps exceeding the context window.**

Reduce `model.max_iterations` or break the prompt into smaller steps. For large codebases, use [Worktrees](/user-guide/worktrees/) to scope each session or preload only the relevant [Skills](/features/skills/).

**Q: Where are my conversation logs stored?**

In `~/.lingshu/state.db` (SQLite). Browse them with `lingshu sessions list` and search with `lingshu sessions browse --query "auth bug"`.
