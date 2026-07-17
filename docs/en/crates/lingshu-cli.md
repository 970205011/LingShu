# lingshu-cli

## Overview

`lingshu-cli` is the **CLI interface module**, the binary entry point for Lingshu, providing an interactive TUI and command-line interface.

## Run Modes

### Interactive TUI (Default)

- **ratatui Interface** — Terminal user interface based on ratatui
- **Real-Time Activity** — Displays thinking, tool invocation, delegation phases
- **Model Hot Swap** — Switch models via `/model` command
- **Skill Browser** — Browse available skills via `/skills`
- **Plugin Browser** — Browse available plugins via `/plugins`

### Quiet Mode

- **Command-Line Mode** — Send prompt, print response, exit
- **Script-Friendly** — Suitable for use in scripts
- **Non-Interactive** — No TUI interface

### Subcommand Mode

- **setup** — Initialize configuration
- **doctor** — Check system environment
- **gateway** — Start messaging gateway
- **cron** — Manage scheduled tasks
- **db** — Database management

## TUI Features

### Chat Interface

- **Message Display** — Shows conversation history
- **Streaming Response** — Real-time LLM response display
- **Tool Invocation Display** — Shows tool calls and results

### Sidebar

- **Session List** — Shows all sessions
- **Model Selection** — Select current model
- **Configuration Panel** — Modify configuration

### Command System

- `/model` — Switch model
- `/skills` — Skill management
- `/plugins` — Plugin management
- `/db` — Database commands
- `/help` — Help information

## Usage Scenarios

- Daily Use — Interact with Agent through terminal
- Development Debugging — Debug Agent during development
- Automation Scripts — Call Agent through scripts