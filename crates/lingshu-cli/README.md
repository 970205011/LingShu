# lingshu-cli

> **Why this crate?** The most capable agent in the world is useless if interacting with it  
> feels like work. `lingshu-cli` is the face of Lingshu: a full-screen ratatui TUI, guided  
> setup wizard, 42 slash commands, YAML theming, live streaming output, and instant startup  
> (< 50 ms). It packages the `Agent` from `lingshu-core` into a self-contained release binary  
> with zero runtime dependencies.

Part of [Lingshu](https://docs.rs/lingshu-security) — the Rust SuperAgent.

---

## Install

```bash
# npm (no Rust required)
npm install -g lingshu-cli

# pip (no Rust required)
pip install lingshu-cli

# cargo
cargo install lingshu-cli

# build from source
git clone https://github.com/970205011/lingshu
cd lingshu
cargo build --release
./target/release/lingshu --version
```

## First run

```bash
lingshu                  # launches guided setup on first run
lingshu --model anthropic/claude-opus-4.6
lingshu --profile work   # isolated config + memory namespace
lingshu migrate          # import hermes-agent config/sessions/skills
```

## Key slash commands

| Category | Commands |
|----------|----------|
| Session | `/new` `/retry` `/undo` `/history` `/save` `/export` `/resume` |
| Model | `/model [provider/model]` `/reasoning [effort]` |
| Config | `/config` `/prompt` `/personality` `/verbose` |
| Tools | `/tools` `/toolsets` `/reload-mcp` `/mcp-token` |
| Skills | `/skills list\|view\|install\|remove\|hub` |
| Memory | `/memory` |
| Analysis | `/cost` `/usage` `/compress` `/insights` |
| Gateway | `/platforms` `/approve` `/deny` |
| Scheduling | `/cron` |
| Media | `/voice on\|off\|status` |
| Misc | `/rollback [checkpoint]` `/background` `/queue` `/theme` `/paste` |

Full list: type `/help` inside the TUI.

## Theming

Create `~/.lingshu/skin.yaml` to customise colors, spinner text, prompt symbol, and tool prefix:

```yaml
name: cyberpunk
colors:
  banner_border: "#FF00FF"
  banner_title:  "#00FFFF"
spinner:
  thinking_verbs: ["jacking in", "decrypting"]
branding:
  agent_name: "Cyber Agent"
  prompt_symbol: "⚡ "
```

Activate with `/theme cyberpunk`.

## Configuration

`~/.lingshu/config.yaml` — key options:

```yaml
model: anthropic/claude-opus-4.6
max_iterations: 90
streaming: true
save_trajectories: false
skip_context_files: false   # set true to skip AGENTS.md / SOUL.md injection
skip_memory: false
```

Override any option via env var: `LINGSHU_MODEL`, `LINGSHU_SAVE_TRAJECTORIES`, etc.

---

> Full docs, guides, and release notes → [lingshu.com](https://docs.rs/lingshu-security)
