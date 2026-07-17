# lingshu-state

## Overview

`lingshu-state` is the **storage layer module**, implementing session persistence and data management based on SurrealDB.

## Core Features

### Session Storage

- `SessionStore` — Session storage trait
- **CRUD Operations** — Session creation, reading, updating, and deletion
- **Full-Text Search** — FTS (Full-Text Search) support
- **Context Compression** — Automatically compresses historical messages

### Task Kanban

- `KanbanStore` — Multi-agent task board
- **Task Status Management** — Create, assign, and complete tasks
- **Task Dependencies** — Supports dependencies between tasks

### SurrealDB Integration

- **Auto-Installation** — Automatically downloads and installs SurrealDB
- **Auto-Start** — Automatically starts database service on startup
- **Connection Management** — Automatically manages database connection pool

## Usage Scenarios

- Session Persistence — Save chat history, support cross-session memory
- Task Management — Task tracking during multi-agent collaboration
- Data Query — Retrieve historical conversations and operation records