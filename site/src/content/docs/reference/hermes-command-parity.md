---
title: Hermes Command Parity
description: Exact command-surface parity audit between Hermes Agent and Lingshu, using Hermes source as the contract.
sidebar:
  order: 2
---

Source of truth for this audit: `hermes_cli/commands.py` from the Hermes repo.

Parity is evaluated on two axes:

- **TUI slash parity**: the Hermes slash command exists in Lingshu's `CommandRegistry`
- **CLI argv parity**: the command is reachable from the shell either as a dedicated subcommand or via `lingshu slash <command...>`

## Parity matrix

| Hermes command | Lingshu TUI slash | Lingshu CLI argv | Notes |
|---|---|---|---|
| `new`, `reset` | yes | `lingshu slash new` | same live-session reset path |
| `clear` | yes | `lingshu slash clear` | fresh-session clear |
| `history` | yes | `lingshu slash history` | live history view |
| `save` | yes | `lingshu slash save` | slash save/export path |
| `retry` | yes | `lingshu slash retry` | retry last user turn |
| `undo` | yes | `lingshu slash undo` | remove last exchange |
| `title` | yes | `lingshu slash title <name>` | set persisted title |
| `branch`, `fork` | yes | `lingshu slash branch [name]` | alias preserved |
| `compress` | yes | `lingshu slash compress` | manual context compression |
| `rollback` | yes | `lingshu slash rollback [name]` | checkpoint restore/list |
| `stop` | yes | `lingshu slash stop` | interrupt current run |
| `approve` | yes | `lingshu slash approve [session\|always]` | approval resolution |
| `deny` | yes | `lingshu slash deny` | approval deny |
| `background`, `bg` | yes | `lingshu slash background <prompt>` | background session |
| `btw` | yes | `lingshu slash btw <question>` | ephemeral side-question |
| `queue`, `q` | yes | `lingshu slash queue <prompt>` | next-turn queue |
| `status` | yes | `lingshu status` or `lingshu slash status` | dedicated plus slash |
| `profile` | yes | `lingshu profile ...` or `lingshu slash profile` | dedicated plus slash |
| `sethome`, `set-home` | yes | `lingshu slash sethome [channel]` | gateway home-channel |
| `resume` | yes | `lingshu --resume <id>` or `lingshu slash resume [id]` | runtime and slash |
| `config` | yes | `lingshu config ...` or `lingshu slash config` | dedicated tree plus TUI center |
| `model` | yes | `lingshu model` or `lingshu slash model [name]` | dedicated opener plus slash |
| `provider` | yes | `lingshu slash provider` | provider info |
| `prompt` | yes | `lingshu slash prompt [text]` | persisted prompt override |
| `personality` | yes | `lingshu slash personality [name]` | session persona |
| `statusbar`, `sb` | yes | `lingshu slash statusbar [mode]` | persisted status bar toggle |
| `verbose` | yes | `lingshu slash verbose [mode]` | tool-progress policy |
| `yolo` | yes | `lingshu --yolo` or `lingshu slash yolo [mode]` | startup flag plus toggle |
| `reasoning` | yes | `lingshu slash reasoning [mode]` | reasoning control |
| `skin` | yes | `lingshu slash skin [name]` | `/theme` alias preserved |
| `voice` | yes | `lingshu slash voice [mode]` | voice/TTS controls |
| `tools` | yes | `lingshu tools ...` or `lingshu slash tools` | dedicated plus overlay |
| `toolsets` | yes | `lingshu tools list` or `lingshu slash toolsets` | dedicated and slash |
| `skills` | yes | `lingshu skills ...` or `lingshu slash skills` | dedicated plus overlay |
| `cron` | yes | `lingshu cron ...` or `lingshu slash cron` | dedicated plus slash |
| `reload-mcp`, `reload_mcp` | yes | `lingshu slash reload-mcp` | live reconnect |
| `browser` | yes | `lingshu slash browser [sub]` | CDP control |
| `plugins` | yes | `lingshu plugins ...` or `lingshu slash plugins` | dedicated plus overlay |
| `commands` | yes | `lingshu slash commands [page]` | gateway catalog |
| `help` | yes | `lingshu slash help` | registry help |
| `usage` | yes | `lingshu slash usage` | live usage |
| `insights` | yes | `lingshu insights [--days N]` or `lingshu slash insights [days]` | optional day window matches Hermes |
| `platforms`, `gateway` | yes | `lingshu gateway ...` or `lingshu slash platforms` | dedicated gateway plus slash |
| `paste` | yes | `lingshu slash paste` | clipboard input |
| `update` | yes | `lingshu update` or `lingshu slash update` | updater plus slash |
| `quit`, `exit`, `q` | yes | `lingshu slash quit` | interactive-only by design |

## What this means

- The Hermes slash vocabulary is now present in Lingshu.
- Lingshu does **not** try to clone Hermes' exact top-level CLI layout for
  every slash command. Instead, it uses one generic bridge: `lingshu slash`.
- That is a deliberate DRY/SOLID choice. One command grammar and one handler
  graph are easier to keep correct than dozens of duplicate wrappers.

## Related docs

- [CLI Commands](/reference/cli-commands/)
- [Slash Commands](/reference/slash-commands/)
