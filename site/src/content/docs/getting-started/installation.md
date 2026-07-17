---
title: Installation
description: Install Lingshu on macOS, Linux, or Windows. Choose from npm, pip, crates.io, pre-built binaries, Docker, or build from source. Full prerequisites and verification guide.
sidebar:
  order: 2
---

Get Lingshu up and running in under two minutes. Choose the method that fits your environment.
Always verify the install path and version you actually resolved after installation.

---

## Release-Channel Verification

For every install method, check both the resolved executable and its version:

```bash
which lingshu
lingshu --version
```

If `which lingshu` points somewhere unexpected, you are testing the wrong install.
Use `which -a lingshu` to find all candidates on your `PATH`.

---

## Option A — npm (recommended, no Rust required)

```bash
npm install -g lingshu-cli
```

The postinstall script automatically downloads the correct pre-built native binary for your platform.
If an older cached binary is already present, the wrapper now replaces it automatically instead of silently keeping the stale binary.
Requires **Node.js 18+**. No Rust, GCC, or build tools needed.

Verify:

```bash
which lingshu
lingshu --version
# lingshu <current-version>
```

You can also run without a global install:

```bash
npx lingshu-cli setup
npx lingshu-cli "summarise the git log for today"
```

---

## Option B — pip (recommended, no Rust required)

```bash
python -m pip install --upgrade lingshu-cli
```

On first run the package downloads the correct pre-built binary for your platform.
The wrapper now treats the package-managed binary as authoritative, so an unrelated older native `lingshu` already on your `PATH` does not override the version you just installed.
Requires **Python 3.10+**. No Rust or build tools needed.

```bash
which lingshu
lingshu --version
lingshu setup
lingshu "explain this codebase"
```

> **Tip:** Use a virtual environment or `pipx` to keep the install isolated:
> ```bash
> pipx install lingshu-cli
> ```

---

## Option C — cargo install

```bash
cargo install lingshu-cli
```

Pulls and compiles the latest stable release from [crates.io](https://crates.io/crates/lingshu-cli).
Requires **Rust 1.86+**. The binary is placed in `~/.cargo/bin/lingshu`.

> **No Rust?** Install it in one command:
> ```bash
> curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
> ```

Verify:

```bash
which lingshu
lingshu --version
# lingshu <current-version>
```

---

## Option D — Pre-built Binary

Download the archive for your platform from [GitHub Releases](https://github.com/970205011/lingshu/releases):

| Platform | Archive |
|----------|---------|
| macOS arm64 (Apple Silicon) | `lingshu-aarch64-apple-darwin.tar.gz` |
| macOS x86_64 (Intel) | `lingshu-x86_64-apple-darwin.tar.gz` |
| Linux x86_64 | `lingshu-x86_64-unknown-linux-gnu.tar.gz` |
| Linux arm64 | `lingshu-aarch64-unknown-linux-gnu.tar.gz` |
| Windows x86_64 | `lingshu-x86_64-pc-windows-msvc.zip` |

```bash
# macOS example
curl -L https://github.com/970205011/lingshu/releases/latest/download/lingshu-aarch64-apple-darwin.tar.gz \
  | tar -xz -C /usr/local/bin
chmod +x /usr/local/bin/lingshu
```

---

## Option E — Docker

```bash
docker pull ghcr.io/raphaelmansuy/lingshu:latest
docker run --rm -it \
  -e OPENAI_API_KEY="$OPENAI_API_KEY" \
  -v ~/.lingshu:/root/.lingshu \
  ghcr.io/raphaelmansuy/lingshu:latest
```

See [Docker Deployment](/user-guide/docker/) for full configuration, docker-compose, and gateway deployment.

---

## Option F — Build from Source

```bash
git clone https://github.com/970205011/lingshu
cd lingshu
cargo build --release       # ~30 s on modern hardware
./target/release/lingshu --version
```

For development (incremental, unoptimized):

```bash
cargo build
./target/debug/lingshu --version
```

---

## Running from the workspace root

`cargo run` now defaults to the main CLI target from the workspace root:

```bash
cargo run -- --version
cargo run -- "summarise this repository"
```

Use the explicit full-workspace commands when you want to build or test everything:

```bash
cargo build --workspace
cargo test --workspace
```

---

## Option G — Homebrew (macOS)

```bash
brew tap raphaelmansuy/tap
brew install lingshu
which lingshu
lingshu --version
```

Homebrew support exists, but the tap can lag the other release channels.
If `lingshu --version` shows an older release after `brew upgrade`, compare it with `brew info raphaelmansuy/tap/lingshu` and use npm, pip, cargo, Docker, or the native GitHub Release binaries until the tap sync finishes.

---

## Installation Methods Summary

| Method | Command | Requires | Speed |
|--------|---------|----------|-------|
| **npm** | `npm install -g lingshu-cli` | Node.js 18+ | ~1-2s startup |
| **pip** | `pip install lingshu-cli` | Python 3.10+ | ~1-2s startup |
| **cargo** | `cargo install lingshu-cli` | Rust 1.86+ | ~5-10m build |
| **Docker** | `docker pull ghcr.io/raphaelmansuy/lingshu:latest` | Docker | ~100ms in container |
| **Pre-built binary** | Download from GitHub Releases | Nothing | fast |
| **Homebrew** (macOS) | `brew install raphaelmansuy/tap/lingshu` | Homebrew | currently tap-lagged |

---

## After Installation

### 1. Run the Setup Wizard

```bash
lingshu setup
```

The wizard:
- Scans your environment for API keys
- Prompts you to choose an LLM provider
- Writes `~/.lingshu/config.yaml`
- Creates the memories and skills directories

```
Lingshu Setup Wizard
────────────────────────────────────────────────────────────────
✓ Detected GitHub Copilot (GITHUB_TOKEN)
✓ Detected OpenAI     (OPENAI_API_KEY)

Choose LLM provider:
  [1] copilot     (GitHub Copilot — gpt-4.1-mini)  ← auto-detected
  [2] openai      (OpenAI — gpt-4o)
  [3] anthropic   (Anthropic — claude-opus-4-5)
  [4] ollama      (local Ollama — llama3.3)
  ...
Provider [1]: 1

✓ Config written to /Users/you/.lingshu/config.yaml
✓ Created /Users/you/.lingshu/memories/
✓ Created /Users/you/.lingshu/skills/

Run `lingshu` to start chatting!
```

### 2. Verify Your Installation

```bash
lingshu doctor
```

```
Lingshu Doctor
────────────────────────────────────────────────────────────────
✓  Config file          /Users/you/.lingshu/config.yaml
✓  State directory      /Users/you/.lingshu/
✓  Memories directory   /Users/you/.lingshu/memories/
✓  Skills directory     /Users/you/.lingshu/skills/
✓  GitHub Copilot       GITHUB_TOKEN set
✓  OpenAI               OPENAI_API_KEY set
✓  Provider ping        copilot/gpt-4.1-mini → OK (312 ms)
────────────────────────────────────────────────────────────────
All checks passed.
```

If any check fails, see the [Configuration guide](/user-guide/configuration/) for troubleshooting.

---

## Shell Completion (optional)

Lingshu can generate tab-completion scripts for bash, zsh, fish, and PowerShell:

```bash
# zsh
lingshu completion zsh >> ~/.zshrc
# source ~/.zshrc

# bash
lingshu completion bash >> ~/.bashrc
# source ~/.bashrc

# fish
lingshu completion fish > ~/.config/fish/completions/lingshu.fish
```

---

## What's Next?

- **[Quick Start](/getting-started/quick-start/)** — Your first conversation in 90 seconds
- **[Configuration](/user-guide/configuration/)** — Customize models, tools, memory
- **[CLI Reference](/reference/cli-commands/)** — Every flag and subcommand explained

---

## Troubleshooting

### `lingshu: command not found` after `cargo install`

`~/.cargo/bin` is not in your PATH. Fix it:
```bash
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.zshrc   # zsh
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc  # bash
source ~/.zshrc   # reload immediately
```
Or run `source $HOME/.cargo/env` which Rustup creates.

### Cargo build fails with `error[E0554]: #![feature]` or edition error

You need Rust ≥ 1.86. Upgrade:
```bash
rustup update stable
rustup default stable
rustc --version   # confirm 1.86+
```

### `lingshu doctor` shows provider ping failure

This usually means the API key is set in a different shell than the one running `lingshu`. Persistent fix: add the key to `~/.lingshu/.env`:
```bash
echo 'OPENAI_API_KEY=sk-...' >> ~/.lingshu/.env
```
Lingshu reads this file automatically at every startup.

### Docker: permission denied on `~/.lingshu`

The container user (root by default) and your host user have different UIDs. Fix with explicit UID mapping:
```bash
docker run --rm -it \
  -u "$(id -u):$(id -g)" \
  -e OPENAI_API_KEY="$OPENAI_API_KEY" \
  -v ~/.lingshu:/root/.lingshu \
  ghcr.io/raphaelmansuy/lingshu:latest
```

### Build from source is slow

Use `cargo build --release` only for production. For development, `cargo build` (debug) is 5-10× faster. The first build downloads and compiles all deps (~30 s on fast hardware). Subsequent builds are incremental (seconds).

### Pre-built binary: `Illegal instruction` on macOS Intel

You downloaded the Apple Silicon binary by mistake. Use `lingshu-x86_64-apple-darwin.tar.gz` for Intel Macs. Verify your arch: `uname -m` (returns `x86_64` for Intel, `arm64` for Apple Silicon).

---

## Frequently Asked Questions

**Q: Do I need to keep Rust installed after `cargo install`?**

No. The binary is fully self-contained. The Rust toolchain is only needed to compile. After `cargo install lingshu-cli`, you can remove Rust if you want (though you'll need it for updates via `cargo`).

**Q: How do I install a specific version?**

```bash
cargo install lingshu-cli --version <version>
```
Or download a tagged release from GitHub Releases.

**Q: Can I install Lingshu system-wide (for all users)?**

Yes. Build from source and copy the binary to `/usr/local/bin`:
```bash
cargo build --release
sudo cp target/release/lingshu /usr/local/bin/
```

**Q: How much disk space does Lingshu use?**

- Binary: ~49 MB for current stripped macOS arm64 release builds; other targets vary
- State database: grows with session history, typically < 100 MB per year of heavy use
- Skills directory: ~1 KB per skill (just Markdown files)
- Total: `~/.lingshu/` is typically < 50 MB
