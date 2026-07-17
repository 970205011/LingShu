# lingshu-tools

## Overview

`lingshu-tools` is the **tool implementation layer**, containing 50+ built-in tools covering file operations, terminal, web, code, AI, and other domains.

**Difference from Plugins**:
- **Tools** are **built-in tools**, compiled into the binary, providing basic capabilities (e.g., file read/write, command execution)
- **Plugins** are **third-party extensions**, dynamically loaded, providing optional functionality (e.g., industry-specific capabilities)
- Tools are **function-level operations**, Plugins are **module-level extensions**

## Tool Categories

### File Operations

- `file_read` — Read file content
- `file_write` — Write to file
- `file_patch` — Patch modify file
- `file_search` — Search file content
- `file_delete` — Delete file
- `directory_list` — List directory contents

### Terminal

- `terminal` — Execute terminal commands
- `process` — Manage processes

### Web

- `web_search` — Web search
- `browser` — Browser operations
- `http_request` — HTTP requests

### Code

- `execute_code` — Execute code
- `lsp_definition` — Jump to definition
- `lsp_references` — Find references
- `lsp_diagnostics` — Get diagnostics
- `computer_use` — Computer use

### AI

- `delegate_task` — Delegate task to other Agent
- `mixture_of_agents` — Multi-Agent collaboration
- `vision` — Vision understanding
- `tts` — Text-to-speech

### Management

- `memory` — Memory management
- `skills` — Skill management
- `todo` — Todo management
- `kanban` — Kanban management
- `checkpoint` — Checkpoint

## Tool Registration

All tools are registered through `ToolRegistry`, supporting dynamic loading and unloading. Tool definitions include name, description, parameter schema, and other information.