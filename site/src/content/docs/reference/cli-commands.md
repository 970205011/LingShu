---
title: CLI Commands
description: Complete reference for all lingshu CLI subcommands and global flags. Install via npm, pip, or cargo. Grounded in crates/lingshu-cli/src/cli_args.rs.
sidebar:
  order: 1
---

All flags, subcommands, and arguments are sourced directly from
`crates/lingshu-cli/src/cli_args.rs`. Run `lingshu --help` or
`lingshu <subcommand> --help` for live output at any time.

Hermes-parity note: Lingshu now exposes Hermes-style entrypoints such as
`chat`, `model`, `auth`, `login`, `logout`, `webhook`, `insights`, `dump`,
`logs`, `pairing`, `memory`, `honcho`, `claw`, and `uninstall` directly on
the CLI, while still preserving Lingshu-native families like `plugins`,
`mcp`, and `profiles`. For slash-first flows, `lingshu slash <command...>`
is the generic DRY bridge into the same TUI command registry used by `/help`.

---

## Installing the CLI

Lingshu can be installed via **npm**, **pip (PyPI)**, or **cargo** — pick whatever fits your environment.
No Rust toolchain is needed for the npm or pip methods.

### npm

```bash
# Global install — adds `lingshu` to your PATH
npm install -g lingshu-cli

# Use without a global install
npx lingshu-cli setup
npx lingshu-cli "summarise the git log for today"
```

### pip / PyPI

```bash
pip install lingshu-cli

# Isolated install with pipx (recommended)
pipx install lingshu-cli
```

### cargo (compile from source)

```bash
cargo install lingshu-cli
```

### Verify Installation

```bash
lingshu version
# Lingshu v<current-version>
# Rust 1.86.0
#
# Supported providers (from model catalog):
#   anthropic      — Anthropic (ANTHROPIC_API_KEY)
#   bedrock        — AWS Bedrock (AWS_ACCESS_KEY_ID)
#   copilot        — GitHub Copilot (GITHUB_TOKEN)
#   deepseek       — DeepSeek (Provider configured via model catalog/runtime integration)
#   google         — Google (Provider configured via model catalog/runtime integration)
#   groq           — Groq (Provider configured via model catalog/runtime integration)
#   huggingface    — Hugging Face (HUGGINGFACE_API_KEY)
#   lmstudio       — LM Studio (local) (local, no key)
#   mistral        — Mistral AI (MISTRAL_API_KEY)
#   ollama         — Ollama (local) (local, no key)
#   openai         — OpenAI (OPENAI_API_KEY)
#   openrouter     — OpenRouter (OPENROUTER_API_KEY)
#   vertexai       — Vertex AI (GOOGLE_CLOUD_PROJECT + ADC)
#   xai            — xAI (XAI_API_KEY)
#   zai            — Z.AI Platform (Provider configured via model catalog/runtime integration)
```

---

## Command Map

```
lingshu [GLOBAL FLAGS] [PROMPT]   -- interactive TUI (default)
  |
  +-- chat [PROMPT...]             -- Hermes-compatible chat entrypoint
  +-- model                        -- open the interactive model picker
  +-- new                          -- interactive wrapper for /new
  +-- clear                        -- interactive wrapper for /clear
  +-- retry                        -- interactive wrapper for /retry
  +-- undo                         -- interactive wrapper for /undo
  +-- btw [QUESTION...]            -- interactive wrapper for /btw
  +-- provider                     -- interactive wrapper for /provider
  +-- prompt [ARGS...]             -- interactive wrapper for /prompt
  +-- personality [ARGS...]        -- interactive wrapper for /personality
  +-- reasoning [ARGS...]          -- interactive wrapper for /reasoning
  +-- yolo [ARGS...]               -- interactive wrapper for /yolo
  +-- verbose [ARGS...]            -- interactive wrapper for /verbose
  +-- statusbar [ARGS...]          -- interactive wrapper for /statusbar
  +-- voice [ARGS...]              -- interactive wrapper for /voice
  +-- browser [ARGS...]            -- interactive wrapper for /browser
  +-- reload-mcp                   -- interactive wrapper for /reload-mcp
  +-- slash <COMMAND...>           -- run any slash command through the TUI registry
  +-- insights [--days N]          -- historical usage analytics
  +-- setup [section] [--force]    -- first-run wizard
  +-- doctor                       -- environment diagnostics
  +-- migrate [--dry-run]          -- import from hermes-agent
  +-- claw migrate [FLAGS...]      -- import from OpenClaw
  +-- acp [init]                   -- ACP stdio server / VS Code onboarding
  +-- version                      -- build info + provider list
  +-- update [--check]             -- channel-aware update workflow
  +-- auth <sub>                   -- Copilot + MCP auth control plane
  +-- login <target>               -- interactive login/import shortcut
  +-- logout [target]              -- clear cached local auth state
  +-- status                       -- runtime status summary
  +-- dump [--all]                 -- shareable support snapshot
  +-- logs <sub>                   -- inspect log files
  +-- pairing <sub>                -- gateway pairing approvals
  +-- memory <sub>                 -- inspect MEMORY.md / USER.md
  +-- honcho <sub>                 -- Honcho-compatible user model
  +-- whatsapp                     -- pair WhatsApp bridge
  |
  +-- profile  <sub>               -- named profile management
  +-- sessions <sub>               -- session history
  +-- config   <sub>               -- config.yaml management
  +-- tools    <sub>               -- tool/toolset inspection
  +-- mcp      <sub>               -- MCP server management
  +-- plugins  <sub>               -- plugin management
  +-- skills   <sub>               -- skill management
  +-- cron     <sub>               -- scheduled prompts
  +-- gateway  <sub>               -- messaging gateway daemon
  +-- webhook  <sub>               -- dynamic webhook subscriptions
  +-- completion <shell>           -- shell tab-completion script
  +-- uninstall                    -- remove Lingshu-managed local artifacts
```

---

## Global Flags

These flags are accepted by `lingshu` and by most subcommands (`global = true`
in clap):

| Flag | Short | Description |
|------|-------|-------------|
| `--model <provider/model>` | `-m` | Override default model, e.g. `openai/gpt-4o` |
| `--toolset <list>` | | Comma-separated toolset names or aliases |
| `--profile <name>` | `-p` | Run under a named profile (does not change sticky default) |
| `--session <id>` | `-s` | Resume a specific session by ID |
| `--continue [title]` | `-C` | Resume the most-recent CLI session (optionally by title) |
| `--resume <id-or-title>` | `-r` | Resume a session by ID or title with fuzzy resolution |
| `--quiet` | `-q` | Suppress TUI; print only final response (pipe-friendly) |
| `--config <path>` | `-c` | Use alternate config file instead of `~/.lingshu/config.yaml` |
| `--debug` | | Enable debug logging (`RUST_LOG=debug`) |
| `--no-banner` | | Skip the startup ASCII art banner |
| `--yolo` | | Start the session with dangerous-command approvals bypassed |

**Agent-only flags** (only apply when running in interactive / one-shot mode):

| Flag | Short | Description |
|------|-------|-------------|
| `--worktree` | `-w` | Create an isolated git worktree for this session |
| `--skill <name>` | `-S` | Preload a skill (repeatable; comma-separated ok) |

---

## Running the Agent

```bash
lingshu                                    # Interactive TUI
lingshu chat                               # Same runtime, Hermes-style entrypoint
lingshu "summarise the git log"            # One-shot with initial message
lingshu -q "explain this codebase"         # Quiet/pipe mode
lingshu -C                                 # Continue the last session
lingshu -C "my project"                    # Continue session by title
lingshu -r abc123 "add more tests"         # Resume session abc123
lingshu -w "refactor auth module"          # New isolated worktree
lingshu -S security-audit "audit payment"  # Preload a skill
lingshu --model openai/gpt-5               # Override model
lingshu --toolset coding "write tests"     # Use 'coding' toolset only
lingshu --yolo "fix the build fast"        # Disable dangerous-command approval prompts
```

`lingshu model` launches the normal TUI and opens the `/model` selector immediately.
It is intentionally not a separate model-management codepath.

`lingshu slash ...` uses the same command parsing and handlers as the in-session
slash surface. Examples:

```bash
lingshu slash insights 7
lingshu slash btw "summarize this branch before I merge it"
lingshu slash profile
```

High-frequency Hermes flows also have thin top-level wrappers that forward into
the same slash handlers:

```bash
lingshu new
lingshu btw "quick side question"
lingshu prompt clear
lingshu reasoning high
lingshu reload-mcp
```

---

## `lingshu setup`

Interactive first-run wizard. Re-run to reconfigure.

```bash
lingshu setup                  # Full interactive wizard
lingshu setup model            # Model and provider section only
lingshu setup tools            # Toolsets configuration only
lingshu setup gateway          # Messaging platforms only
lingshu setup agent            # Agent personality and memory only
lingshu setup --force          # Overwrite existing config from scratch
```

The wizard detects API keys from the environment, lets you choose a
provider, and writes `~/.lingshu/config.yaml`. On a fresh install it also
detects OpenClaw homes and offers to import them before proceeding.

---

## `lingshu doctor`

Full diagnostic health check — no flags required.

---

## `lingshu update`

Check the latest release and apply the update through the install channel that
owns the current Lingshu binary.

```bash
lingshu update          # check and apply when supported
lingshu update --check  # report only
```

Channel behavior:

- npm: `npm install -g lingshu-cli@<latest>`
- pipx: `pipx upgrade lingshu-cli`
- pip: `python -m pip install --upgrade lingshu-cli==<latest>`
- cargo: `cargo install lingshu-cli --locked --force --version <latest>`
- brew: `brew update && brew upgrade lingshu`
- source/manual binary: print safe manual guidance

```bash
lingshu doctor
```

Checks:
- Config file existence and validity
- `LINGSHU_HOME` directories (memories, skills, state db)
- Provider API key presence for each configured provider
- Live provider ping (latency test)
- MCP server reachability
- Chrome/Chromium binary for browser tools
- Gateway platform token presence
- SQLite database integrity (WAL checkpoint)
- Available disk space

---

## `lingshu migrate`

One-way import from `~/.hermes/` (hermes-agent) into `~/.lingshu/`.

```bash
lingshu migrate            # Live migration
lingshu migrate --dry-run  # Preview without writing any files
lingshu migrate --source /path/to/.hermes
```

What is imported:

```
Source (~/.hermes/)          Destination (~/.lingshu/)
------------------------------------------------------------
config.yaml             -->  config.yaml
memories/               -->  memories/
skills/                 -->  skills/
.env                    -->  .env
```

Safe to re-run — existing files are skipped or merged, never
silently overwritten.

---

## `lingshu version`

Print build info and supported providers.

```bash
lingshu version
# Lingshu v<current-version>
# Rust 1.86.0
# ...providers listed as above...

lingshu --version
# lingshu <current-version>
```

---

## `lingshu status`

High-level runtime status: active profile, model, gateway, and session
count.

```bash
lingshu status
```

---

## `lingshu dump`

Print a support-friendly runtime snapshot: version, active profile, key paths,
provider model, gateway state, and optional local inventory counts.

```bash
lingshu dump
lingshu dump --all
```

---

## `lingshu logs`

Inspect log files under `~/.lingshu/logs/`.

Inside the TUI, `/log` opens a split-pane browser for the same directory. It live-follows by default, `F` toggles follow mode, `Enter` opens the selected file in the inspector, and `1-5` persist the default log level.

```bash
lingshu logs list
lingshu logs path
lingshu logs path gateway
lingshu logs show gateway --lines 200
lingshu logs tail gateway
```

---

## `lingshu pairing`

Manage gateway pairing approvals and the approved-user list.

```bash
lingshu pairing list
lingshu pairing list --pending
lingshu pairing approve <platform> <code>
lingshu pairing revoke <platform> <user-id>
lingshu pairing clear-pending --platform telegram
```

---

## `lingshu memory`

Inspect or edit persistent memory files stored under `~/.lingshu/memories/`.

```bash
lingshu memory show
lingshu memory show user
lingshu memory edit memory
lingshu memory path
```

---

## `lingshu honcho`

Hermes-compatible Honcho control plane for Lingshu's local user-model store.
Lingshu keeps the local JSON store as the source of truth and can optionally
enable cloud-sync style behavior through config.

```bash
lingshu honcho status
lingshu honcho setup
lingshu honcho setup --cloud-sync
lingshu honcho mode
lingshu honcho mode local
lingshu honcho tokens --context 12 --write-frequency 4
lingshu honcho list
lingshu honcho search rust
lingshu honcho add preference "prefers terse code review findings"
lingshu honcho remove <id-prefix>
lingshu honcho identity ./SOUL.md
lingshu honcho path
```

---

## `lingshu claw`

Hermes-compatible OpenClaw migration entrypoint. This imports the Lingshu-native
subset of an OpenClaw home directory and archives the unsupported remainder for
manual review under `~/.lingshu/migration/openclaw/`.

```bash
lingshu claw migrate
lingshu claw migrate --dry-run
lingshu claw migrate --preset user-data
lingshu claw migrate --migrate-secrets
lingshu claw migrate --overwrite
lingshu claw migrate --source /path/to/.openclaw
lingshu claw migrate --workspace-target /absolute/workspace
lingshu claw migrate --skill-conflict rename
```

Key flags:

| Flag | Description |
|------|-------------|
| `--source <path>` | Override the detected OpenClaw directory (`~/.openclaw`, `~/.clawdbot`, `~/.moldbot`) |
| `--dry-run` | Preview only |
| `--preset {user-data,full}` | `user-data` excludes secrets; `full` includes allowlisted secrets |
| `--overwrite` | Replace conflicting target files instead of skipping |
| `--migrate-secrets` | Import allowlisted secrets even when not using `--preset full` |
| `--workspace-target <abs-path>` | Copy OpenClaw `AGENTS.md` into a workspace |
| `--skill-conflict {skip,overwrite,rename}` | Control how skill name conflicts are handled |

Imported directly:

- `SOUL.md`
- `MEMORY.md` / `USER.md`
- workspace and shared skills into `~/.lingshu/skills/openclaw-imports/`
- `command_allowlist.json`
- messaging `.env` keys such as Telegram / Discord / Slack / Signal allowlists
- allowlisted provider secrets
- `model.default`, `tts.*`, `mcp_servers`, `terminal.timeout`, `timezone`, `reasoning_effort`

Archived for manual review:

- gateway/session/browser/approval/skills-registry/ui/logging config that does not map 1:1 to Lingshu
- supplemental workspace docs such as `IDENTITY.md`, `TOOLS.md`, `HEARTBEAT.md`, `BOOTSTRAP.md`

---

## `lingshu insights`

Read historical analytics from the session database.

```bash
lingshu insights
lingshu insights --days 7
```

## `lingshu whatsapp`

Pair and configure the WhatsApp bridge interactively.

```bash
lingshu whatsapp
```

---

## `lingshu acp`

Run the ACP stdio server for editor integration, or generate workspace-local
VS Code onboarding files.

```bash
lingshu acp
lingshu acp init
lingshu acp init --workspace /path/to/repo
lingshu acp init --force
```

`lingshu acp init` creates `.lingshu/acp_registry/agent.json` and
`.vscode/settings.json` in the target workspace. This removes the manual
`registryDir` setup that Hermes still requires.

---

## `lingshu completion`

Generate shell tab-completion scripts. Output the script and source it
in your shell's init file.

```bash
lingshu completion bash >> ~/.bashrc
lingshu completion zsh  >> ~/.zshrc
```

---

## `lingshu profile`

Manage named profiles. Each profile gets its own isolated home
directory under `~/.lingshu/profiles/<name>/` with its own config,
SOUL, memory, skills, plugins, hooks, MCP tokens, and SQLite session
store. Lingshu seeds bundled starter profiles (`work`, `research`,
`homelab`) automatically on normal startup and profile commands.

```bash
lingshu profile list                              # List all profiles
lingshu profile create <name>                     # Create a new profile
lingshu profile create <name> --clone             # Clone current profile (config, .env, SOUL.md)
lingshu profile create <name> --clone-all         # Clone everything including memories/sessions
lingshu profile create <name> --clone-from other  # Clone from a specific profile
lingshu profile use <name>                        # Switch sticky default profile
lingshu profile show [name]                       # Show a named profile, or print the active profile + home if omitted
lingshu profile alias <name>                      # Generate a shell wrapper alias
lingshu profile alias <name> --name myalias       # Alias with a custom name
lingshu profile alias <name> --remove             # Remove the shell alias
lingshu profile rename <old> <new>                # Rename a profile
lingshu profile export <name>                     # Export profile as tar.gz archive
lingshu profile export <name> -o ./backup.tar.gz  # Export to a specific path
lingshu profile import ./backup.tar.gz            # Import a profile archive
lingshu profile delete <name>                     # Delete a profile (requires confirm or -y)
```

Running `lingshu -p <name> "prompt"` overrides the sticky profile
for a single invocation without changing the default.

---

## `lingshu sessions`

Manage conversation history stored in the SQLite state database.

```bash
lingshu sessions list                            # List recent sessions (newest first)
lingshu sessions browse                          # Browse sessions interactively
lingshu sessions browse --query <term>           # Full-text search via FTS5
lingshu sessions delete <id>                     # Delete a session
lingshu sessions rename <id> <new-title>         # Rename a session
lingshu sessions export <id> [--format jsonl]    # Export: markdown (default) or jsonl
lingshu sessions prune --older-than 30           # Delete sessions older than N days
lingshu sessions stats                           # Show session statistics (counts, DB size)
```

---

## `lingshu config`

Inspect and modify `~/.lingshu/config.yaml` without opening a text
editor.

```bash
lingshu config show                         # Print active config as YAML
lingshu config edit                         # Open in $EDITOR
lingshu config set <key> <value>            # Set a config key (dotted path)
lingshu config path                         # Print path to config.yaml
lingshu config env-path                     # Print path to .env
```

Key path examples: `model.default_model`, `tools.enabled_toolsets`,
`memory.auto_flush`, `display.show_cost`.

---

## `lingshu tools`

Inspect registered tools and toolset composition. Useful for debugging
toolset configuration.

```bash
lingshu tools list                          # List all registered tools and toolsets
lingshu tools enable <toolset>              # Enable a toolset in config.yaml
lingshu tools disable <toolset>             # Disable a toolset in config.yaml
```

---

## `lingshu mcp`

Manage external MCP (Model Context Protocol) servers. Includes a curated preset catalogue for one-command server setup.

```bash
lingshu mcp list                         # List configured MCP servers
lingshu mcp search                       # Browse the curated MCP preset catalogue
lingshu mcp search github                # Search presets matching "github"
lingshu mcp view <preset>                # Show details for a curated preset
lingshu mcp install <preset>             # Install a preset into config.yaml
lingshu mcp install filesystem --path /tmp  # Install with path override
lingshu mcp test                         # Probe all configured servers (connectivity + tool count)
lingshu mcp test <name>                  # Probe a specific server
lingshu mcp doctor                       # Static checks + live probe for all configured servers
lingshu mcp doctor <name>                # Diagnose one configured server
lingshu mcp add <name> <cmd> [args...]   # Add a custom MCP server by command
lingshu mcp remove <name>                # Remove a configured MCP server
```

HTTP MCP servers can authenticate with bearer tokens from:

- `bearer_token` in `config.yaml`
- `/mcp-token set <server> <token>`
- env-expanded config values such as `bearer_token: "${MY_API_TOKEN}"`

---

## `lingshu auth`

Manage the authentication state Lingshu actually owns today:

- GitHub Copilot token import and local cache
- env-backed provider API keys stored in `~/.lingshu/.env`
- structured provider state stored in `~/.lingshu/auth.json`
- MCP bearer-token and OAuth token cache state

This is not Hermes' general multi-provider credential-pool subsystem. Lingshu
does not yet ship pooled provider rotation, per-provider cooldown reset, or
provider-wide OAuth/API-key inventory management.

```bash
lingshu auth list                            # List Copilot, provider, and MCP auth targets
lingshu auth status                          # Same as list, concise overview
lingshu auth status copilot                 # Detailed Copilot cache state
lingshu auth status provider/openai         # Show provider token state in ~/.lingshu/.env and ~/.lingshu/auth.json
lingshu auth status mcp/github              # Detailed MCP auth path for one server
lingshu auth add copilot --token <gh-token> # Save a GitHub token for Copilot
lingshu auth add provider/openai --token <tok> # Save one provider token to ~/.lingshu/.env and record provider metadata in ~/.lingshu/auth.json
lingshu auth add mcp/github --token <tok>   # Save a bearer token for one MCP server
lingshu auth login copilot                  # Import VS Code Copilot token and warm cache
lingshu auth login mcp/github               # Run interactive OAuth login for one MCP server
lingshu auth remove provider/openai         # Remove one provider token from ~/.lingshu/.env and clear its auth.json entry
lingshu auth remove copilot                 # Clear Lingshu's local Copilot token cache
lingshu auth remove mcp/github              # Remove one cached MCP token
lingshu auth reset                          # Clear all Lingshu-managed local auth caches
```

Target syntax:

- `copilot`
- `provider/<name>` for env-backed providers such as `openai`, `anthropic`, `gemini`, `openrouter`, `xai`, `deepseek`, `mistral`, `groq`, `cohere`, `perplexity`, `huggingface`, and `zai`
- `mcp/<server>`
- `<server>` for a configured MCP server name

---

## `lingshu login` and `lingshu logout`

Hermes-style shortcuts over `lingshu auth`.

```bash
lingshu login copilot        # Equivalent to: lingshu auth login copilot
lingshu login provider/openai  # Provider targets are env-backed and instruct you to use auth add
lingshu login mcp/github     # Equivalent to: lingshu auth login mcp/github
lingshu logout               # Clear all local Copilot + provider + MCP auth caches
lingshu logout copilot       # Clear only Copilot cache
lingshu logout provider/openai # Clear one provider token from ~/.lingshu/.env and its auth.json entry
lingshu logout mcp/github    # Clear one cached MCP token
```

---

## `lingshu webhook`

Manage dynamic gateway webhook subscriptions stored in
`~/.lingshu/webhook_subscriptions.json`.

```bash
lingshu webhook list
lingshu webhook subscribe github --events push,pull_request --prompt "Summarise the repo event"
lingshu webhook subscribe github --skill code-review --deliver github_comment --deliver-extra repo=org/repo --deliver-extra pr_number=42
lingshu webhook subscribe alerts --deliver telegram --deliver-extra chat_id=12345 --deliver-extra thread_id=17
lingshu webhook subscribe github --secret _INSECURE_NO_AUTH --rate-limit 60 --max-body-bytes 2097152
lingshu webhook remove github
lingshu webhook test github
lingshu webhook path
```

Behavior:

- The gateway exposes `POST /webhooks/<name>` for saved subscriptions.
- Requests are authenticated with `X-Hub-Signature-256: sha256=...`, a raw 64-char hex HMAC, or `X-Webhook-Secret`.
- `--secret _INSECURE_NO_AUTH` disables secret checking for a route. This is compatibility-focused and should only be used on trusted internal networks.
- Event filters use `X-Event-Type`, `X-GitHub-Event`, or `payload.event_type`.
- Duplicate deliveries are rejected when a stable delivery ID is present.
- Per-route rate limits and maximum body sizes are enforced at ingress.
- Prompt templates support dot-path placeholders and `{__raw__}` for the full JSON payload.
- `--skill` preloads named skills into the webhook session before the turn runs.
- `--deliver` supports Hermes-style final-response routing such as `log`, `origin`, `telegram`, `discord`, `slack`, `signal`, and `github_comment`.
- `--deliver-extra key=value` is template-rendered against the JSON payload before delivery, so values like `repo={repository.full_name}` and `pr_number={pull_request.number}` work the same way Hermes operators expect.
- Matching requests are converted into agent messages and queued into the running gateway, with delivery metadata attached for the final response path.

---

## `lingshu plugins`

Manage installed plugins.

```bash
lingshu plugins list              # List discovered plugins
lingshu plugins info <name>       # Show one plugin in detail
lingshu plugins status            # Show plugin runtime state
lingshu plugins install <source>  # Install from GitHub, hub:, https://zip, or a local directory
lingshu plugins enable <name>     # Enable without reinstalling
lingshu plugins disable <name>    # Disable without uninstalling
lingshu plugins toggle [<name>]   # Flip enabled/disabled state or print TUI guidance
lingshu plugins audit --lines 20  # Show recent install/remove audit entries
lingshu plugins search <query>    # Search remote plugin registries
lingshu plugins search --source hermes <query> # Search Hermes-oriented registries only
lingshu plugins browse            # List plugin search sources and examples
lingshu plugins refresh           # Clear cached plugin hub indices
lingshu plugins update [name]     # Update one plugin or all git-backed plugins
lingshu plugins remove <name>     # Remove an installed plugin
```

Supported kinds:

- `skill` plugins inject `SKILL.md` into the system prompt
- `tool-server` plugins expose subprocess tools over JSON-RPC
- `script` plugins expose Rhai-powered local tools

---

## `lingshu skills`

Manage agent skills stored in `~/.lingshu/skills/`.

```bash
lingshu skills list                              # List all installed skills
lingshu skills view <name>                       # Print a skill's SKILL.md
lingshu skills search <query>                    # Search local + remote skill sources
lingshu skills install <path>                    # Install from a local path
lingshu skills install lingshu:<category/path>  # Install from a curated remote source
lingshu skills install owner/repo/path           # Install from GitHub
lingshu skills update [name]                     # Refresh one or all remote-installed skills
lingshu skills install official/<cat>/<skill>    # Install from the official catalogue
lingshu skills remove <name>                     # Remove an installed skill
```

---

## `lingshu cron`

Manage scheduled prompts.

```bash
lingshu cron list                              # List scheduled jobs
lingshu cron status                            # Show scheduler status
lingshu cron create "0 9 * * *" "daily brief" # Create a cron job (cron expr + prompt)
lingshu cron create --name daily "0 9 * * *" "brief" --skill reporter
lingshu cron edit <id> --schedule "0 8 * * *" # Edit a scheduled job
lingshu cron run <id>                          # Run a job immediately
lingshu cron pause <id>                        # Pause a job
lingshu cron resume <id>                       # Resume a paused job
lingshu cron remove <id>                       # Delete a scheduled job
lingshu cron tick                              # Fire all due jobs once and exit
```

---

## `lingshu gateway`

Manage the messaging gateway daemon that connects Lingshu to external
messaging platforms.

```bash
lingshu gateway start                       # Start gateway daemon (background)
lingshu gateway start --foreground          # Start gateway in foreground (logs to stdout)
lingshu gateway stop                        # Stop gateway daemon
lingshu gateway restart                     # Stop then start
lingshu gateway status                      # Show daemon + per-platform status
lingshu gateway configure                   # Interactive platform setup wizard
lingshu gateway configure telegram          # Configure a specific platform
```

Platforms are enabled and configured via environment variables or `config.yaml` gateway section —
not via `gateway start` flags. See [User Guide → Messaging](/user-guide/messaging/) for per-platform
setup.

---

## `lingshu uninstall`

Remove Lingshu-managed local artifacts safely.

```bash
lingshu uninstall --dry-run
lingshu uninstall --purge-data --yes
lingshu uninstall --purge-data --purge-auth-cache --remove-binary --yes
```

Safe defaults:

- stops the local background gateway if it is running
- removes profile wrapper scripts created in `~/.local/bin/`
- only removes `~/.lingshu/` when `--purge-data` is passed
- only removes the local Copilot cache when `--purge-auth-cache` is passed
- only removes the current `lingshu` binary when `--remove-binary` is passed

Unlike Hermes, Lingshu does not blindly delete a source checkout or guess at
shell `PATH` edits during uninstall.

---

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Success |
| `1` | General error (configuration, provider error) |
| `2` | Usage error (bad arguments) |
| `130` | Interrupted by Ctrl-C |

---

## Pro Tips

- **`lingshu -q "prompt" | your-tool`**: The `--quiet` flag suppresses the TUI and prints only the final response. Combine with pipes for scripting and CI.
- **`lingshu --debug 2>&1 | grep lingshu_core`**: Filter debug logs to the agent loop only, cutting out the noise from other crates.
- **`lingshu sessions browse --query "my query"`**: FTS5 full-text search across all conversation history — faster than scrolling session lists.
- **`lingshu config set key value`** avoids opening the YAML editor for single-value changes.
- **`lingshu completion zsh >> ~/.zshrc`** adds tab-completion for all subcommands and flags.
- **Worktrees for risky refactors**: `lingshu -w "refactor auth module"` creates a repo-local `.worktrees/...` checkout so changes don't land on the current branch until you're ready. Set `worktree: true` or `LINGSHU_WORKTREE=1` to make that the default for future launches.

---

## FAQ

**What's the difference between `--quiet` and piping the output?**
`--quiet` disables the TUI entirely and streams the final text response to stdout. Without it, the TUI overrides terminal control and can't be piped reliably.

**Can I resume a specific session from the command line?**
Yes: `lingshu --session <id>` opens a specific session. Use `lingshu sessions list` to find session IDs, or `lingshu --continue` to resume the most recent.

**How do I run the agent in a cron job?**
Use `--quiet` mode so there's no TUI, and redirect stderr to a log file:
```bash
lingshu -q "summarise new emails and append to daily-report.md" >> /var/log/lingshu-cron.log 2>&1
```

**Does `lingshu doctor` fix problems it finds?**
No — it diagnoses and reports. To fix, follow the suggested remediation steps it prints.

**What does `--no-banner` do?**
Suppresses the ASCII art banner on startup. Useful in narrow terminals or environments where the banner garbles output.

---

## See Also

- [Slash Commands](/reference/slash-commands/) — TUI commands (different from CLI subcommands)
- [Configuration Reference](/reference/configuration/) — `config.yaml` and `lingshu config set`
- [Environment Variables](/reference/environment-variables/) — env vars that modify CLI behaviour
