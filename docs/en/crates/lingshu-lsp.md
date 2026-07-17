# lingshu-lsp

## Overview

`lingshu-lsp` is the **Language Server Protocol integration module**, providing code intelligence functionality supporting multiple programming languages.

## Core Features

### LSP Runtime Management

- **LSP Server Startup** — Automatically starts and manages LSP servers
- **Connection Management** — Manages LSP connections and communication
- **Lifecycle Management** — Automatically restarts crashed LSP servers

### Code Intelligence Tools

- **Definition Jump** — Jump to symbol definition location
- **Reference Find** — Find all references to a symbol
- **Diagnostics** — Get code errors and warnings
- **Code Completion** — Provide code completion suggestions
- **Formatting** — Format code

### Document Sync

- **Incremental Updates** — Supports incremental document sync
- **Version Management** — Manages document versions
- **Cache Optimization** — Caches analysis results for improved response speed

## Usage Scenarios

- Code Navigation — Quickly jump to definitions in editor
- Code Analysis — Real-time code diagnostics
- Code Generation — Generate code based on LSP context