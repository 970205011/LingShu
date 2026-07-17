# Lingshu Project Overview

## 1. Introduction

Lingshu (灵枢) is a **Rust-native AI Agent**: a single static binary that runs a ReAct tool loop, talks to all major LLM providers, and serves three frontends (terminal TUI, gateway, editor ACP) from a shared runtime.

**Key Features:**

- **Single Binary**: All functionality compiled into one static executable, no dependencies required
- **Multi-Frontend Support**: Terminal TUI, messaging gateway (Feishu/DingTalk/WeCom), IDE ACP protocol
- **Security First**: Built-in path isolation, command scanning, injection detection
- **Extensible**: MCP tool servers, plugin system, skill library support

---

## 2. Architecture Overview

### 2.1 Layered Architecture

```
┌─────────────────────────────────────────────────────────────────────────┐
│                      Level 5: Entry Layer                               │
│              ┌─────────────┐         ┌─────────────┐                    │
│              │ lingshu-cli │         │ lingshu-sdk │                    │
│              │   (TUI/CLI) │         │   (API Facade)│                  │
│              └──────┬──────┘         └──────┬──────┘                    │
└─────────────────────┼───────────────────────┼───────────────────────────┘
                      │                       │
┌─────────────────────────────────────────────────────────────────────────┐
│                      Level 4: Gateway Layer                            │
│              ┌─────────────┐         ┌─────────────┐                    │
│              │lingshu-     │         │lingshu-     │                    │
│              │  gateway    │         │   acp       │                    │
│              │ (Messaging) │         │ (IDE Comm)  │                    │
│              └──────┬──────┘         └──────┬──────┘                    │
│              ┌──────┴──────────────────────┴──────┐                     │
│              │            lingshu-sdk-core         │                     │
│              │         (semver-stable API)         │                     │
│              └─────────────────────────────────────┘                     │
└─────────────────────────────────────────────────────────────────────────┘
                      │                       │
┌─────────────────────────────────────────────────────────────────────────┐
│                      Level 3: Core Layer                               │
│              ┌─────────────┐         ┌─────────────┐                    │
│              │lingshu-     │         │lingshu-     │                    │
│              │   core      │         │   plugins   │                    │
│              │ (Agent Orch)│         │  (Plugins)  │                    │
│              └──────┬──────┘         └──────┬──────┘                    │
└─────────────────────┼───────────────────────┼───────────────────────────┘
                      │                       │
┌─────────────────────────────────────────────────────────────────────────┐
│                      Level 2: Tools Layer                              │
│              ┌─────────────┐         ┌─────────────┐                    │
│              │lingshu-     │         │lingshu-     │                    │
│              │   tools     │         │    lsp      │                    │
│              │ (50+ Tools) │         │  (Code Int) │                    │
│              └──────┬──────┘         └──────┬──────┘                    │
└─────────────────────┼───────────────────────┼───────────────────────────┘
                      │                       │
┌─────────────────────────────────────────────────────────────────────────┐
│                      Level 1: Foundation Layer                         │
│    ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────────┐ │
│    │security  │ │   llm    │ │embedding │ │  state   │ │   command-   │ │
│    │ (Safety) │ │ (LLM Abs)│ │ (Embedd) │ │(Storage) │ │ catalog      │ │
│    └────┬─────┘ └────┬─────┘ └────┬─────┘ └────┬─────┘ └──────┬───────┘ │
│         │            │            │            │               │        │
│    ┌────┴─────┐ ┌────┴─────┐                                         │
│    │   cron   │ │   mcp    │                                         │
│    │ (Scheduling)│ (Tool Serv)│                                       │
│    └──────────┘ └──────────┘                                         │
└─────────┼────────────┼────────────┼────────────┼───────────────┼────────┘
          │            │            │            │               │
┌─────────────────────────────────────────────────────────────────────────┐
│                      Level 0: Types Layer                              │
│                     ┌───────────────────┐                               │
│                     │   lingshu-types   │                               │
│                     │  (Shared Types)   │                               │
│                     └───────────────────┘                               │
└─────────────────────────────────────────────────────────────────────────┘
```

### 2.2 Core Design Principles

- **Strict Layering**: DAG (Directed Acyclic Graph) principle, no circular dependencies
- **IDS Facade Pattern**: Internal modules private (`pub(crate)`), public interfaces exported via IDS layer
- **Single Source of Truth**: Configuration, model catalog, etc. managed centrally
- **Async First**: All public async traits have `#[async_trait]` and `Send + Sync`

---

## 3. Core Module Description

### 3.1 Types Layer

#### lingshu-types
**Purpose**: Shared type definitions, the foundation of the project

**Core Types**:
- `Message`, `Role`, `Content` — Message models
- `ToolCall`, `ToolSchema` — Tool invocation models
- `AgentError`, `ToolError` — Error types
- `Usage`, `Cost` — Billing standardization
- `Embedding` — Vectorization types

### 3.2 Foundation Layer

#### lingshu-security
**Purpose**: Security protection module

**Core Features**:
- Path traversal protection (path_jail)
- URL safety (SSRF protection)
- Command injection scanning (30+ dangerous patterns)
- Prompt injection detection
- Sensitive information redaction (API keys, tokens)

#### lingshu-llm
**Purpose**: LLM abstraction layer, unified API

**Core Features**:
- `LLMProvider` trait definition
- OpenAI-compatible API client
- Model catalog management (YAML-driven)
- Model discovery (dynamic probing)
- Failover mechanism

#### lingshu-embedding
**Purpose**: Vectorization service

**Core Features**:
- `EmbeddingService` main service
- HTTP client (OpenAI-compatible)
- Embedding model management
- Primary/backup switching

#### lingshu-state
**Purpose**: Storage layer (SurrealDB)

**Core Features**:
- `SessionStore` trait — Session persistence (CRUD, search, compression)
- `KanbanStore` trait — Multi-agent task board
- SurrealDB auto-installation and startup

#### lingshu-cron
**Purpose**: Scheduled task scheduling

**Core Features**:
- Cron expression parsing
- Task storage (atomic write + file lock)
- Prompt safety scanning

#### lingshu-mcp
**Purpose**: MCP tool server integration

**Core Features**:
- MCP tool server discovery and loading
- MCP tool call proxy
- OAuth authentication support

### 3.3 Tools Layer

#### lingshu-tools
**Purpose**: Tool implementation layer (50+ tools)

**Tool Categories**:
| Category | Example Tools |
|----------|---------------|
| File Operations | `file_read`, `file_write`, `file_patch`, `file_search` |
| Terminal | `terminal`, `process` |
| Web | `web_search`, `browser` |
| Code | `execute_code`, `lsp_*`, `computer_use` |
| AI | `delegate_task`, `mixture_of_agents`, `vision`, `tts` |
| Management | `memory`, `skills`, `todo`, `kanban`, `checkpoint` |

#### lingshu-lsp
**Purpose**: Language Server Protocol integration

**Core Features**:
- LSP runtime management
- Code intelligence tools (definition jump, reference find, diagnostics)
- Document sync and incremental updates

### 3.4 Core Layer

#### lingshu-core
**Purpose**: Core orchestration layer, Agent main loop

**Core Modules**:
- `Agent` + `AgentBuilder` — Agent construction
- `conversation` — ReAct loop (core tool invocation loop)
- `prompt_builder` — Prompt construction
- `model_router` — Model routing
- `compression` — Context compression
- `goals/` — Persistent goals (Ralph Loop)

#### lingshu-plugins
**Purpose**: Plugin system

**Core Features**:
- Plugin discovery and loading
- Security scanning (static analysis)
- Host API (platform info/memory/session/log/delegation)
- Plugin hub (search/install)

### 3.5 Gateway Layer

#### lingshu-gateway
**Purpose**: Messaging gateway (multi-platform)

**Supported Platforms**:
| Platform | Transport |
|----------|-----------|
| Feishu | REST |
| DingTalk | Stream SDK |
| WeCom | WebSocket + REST |
| WeChat | iLink Bot API |
| Email | SMTP + inbound webhook |
| Home Assistant | WebSocket + REST |
| Webhook | axum HTTP POST |
| API Server | axum OpenAI-compatible HTTP |

#### lingshu-acp
**Purpose**: ACP (Agent Communication Protocol) integration

**Core Features**:
- JSON-RPC 2.0 stdio server
- ACP protocol type definitions
- Session management and permission bridging

#### lingshu-sdk-core
**Purpose**: SDK core (semver-stable API facade)

**Core Modules**:
- `SdkAgent`, `SdkAgentBuilder` — SDK Agent construction
- `SdkConfig` — SDK configuration
- `SdkSession` — Session management

### 3.6 Entry Layer

#### lingshu-cli
**Purpose**: CLI interface, binary entry point

**Run Modes**:
1. **Interactive TUI**: Default mode, starts ratatui interface
2. **Quiet mode** (`--quiet`): Send prompt, print response, exit
3. **Subcommand mode**: `setup`, `doctor`, `gateway`, `cron`, etc.

**TUI Features**:
- Real-time activity bar (thinking/tool/delegation phases)
- Model hot swap (`/model`)
- Skill browser (`/skills`)
- Plugin browser (`/plugins`)
- Database commands (`/db`)

#### lingshu-sdk
**Purpose**: Unified SDK entry point

**Functionality**: Exports `lingshu-sdk-core` + `lingshu-sdk-macros`, provides `prelude`

---

## 4. Call Flow

### 4.1 CLI Startup Flow

```
User executes lingshu command
       │
       ▼
main.rs (entry)
       │
       ├── Parse CLI arguments
       ├── Load config (lingshu-core::AppConfig)
       ├── Create LLM Provider (lingshu-llm)
       ├── Open state database (lingshu-state::SessionDb)
       ├── Build tool registry (lingshu-tools::ToolRegistry)
       ├── Build Agent (lingshu-core::AgentBuilder)
       └── Start TUI
               │
               └── User input → Agent.chat() → Streaming response
```

### 4.2 ReAct Loop Flow

```
User input message
       │
       ▼
conversation.rs::run_turn()
       │
       ├── Build system prompt
       │       ├── SOUL.md + AGENTS.md
       │       ├── MEMORY.md + User info
       │       ├── Preloaded skills
       │       └── Tool list
       │
       ├── Call LLM (lingshu-llm)
       │       └── Streaming response + tool call parsing
       │
       ├── Tool call processing
       │       ├── Security check (lingshu-security)
       │       ├── Tool lookup (ToolRegistry)
       │       └── Tool execution (ToolHandler)
       │
       ├── Inject result into context
       ├── Check iteration budget
       ├── Context compression check
       └── Check completion condition
               │
               └── Send final response
```

---

## 5. Security & Quality

### 5.1 Security Checks

- **Zero Warnings**: `cargo clippy --workspace -- -D warnings`
- **Unused Dependencies**: `cargo udeps`
- **Path Isolation**: All file operations pass `path_jail` check
- **Command Scanning**: All terminal commands pass `CommandScanner`

### 5.2 Test Status

**Passed Unit Tests**:
- lingshu-types: 66 tests passed
- lingshu-llm: 46 tests passed
- lingshu-embedding: 9 tests passed
- lingshu-security: 152 tests passed
- lingshu-cron: 53 tests passed
- lingshu-state: 23 tests passed
- lingshu-cli: 723 tests passed

---

This project is derived from [EdgeCrab](https://github.com/raphaelmansuy/edgecrab). The original project code is licensed under Apache-2.0; modifications and new code in this project are released under the GNU Affero General Public License v3.0 (AGPLv3) or later.