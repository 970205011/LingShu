# lingshu-types

## Overview

`lingshu-types` is the **foundation types layer** of the entire project, defining all shared data structures. All other crates depend on this crate to ensure type consistency.

## Core Types

### Message Related

- `Message` — Message structure containing role, content, tool calls, etc.
- `Role` — Message role (system, user, assistant, tool)
- `Content` — Message content, supporting text, images, tool calls

### Tool Related

- `ToolCall` — Tool invocation structure
- `ToolSchema` — Tool definition schema
- `ToolHandler` — Tool handling trait

### Error Related

- `AgentError` — Agent error type
- `ToolError` — Tool execution error type
- `LLMError` — LLM invocation error type

### Billing Related

- `Usage` — API usage statistics
- `Cost` — Cost calculation
- `PriceModel` — Price model

### Vectorization

- `Embedding` — Vector representation
- `EmbeddingDimension` — Vector dimension

## Design Principles

- **Minimal Dependencies**: Only depends on a few basic crates (serde, uuid, chrono, etc.)
- **Serializable**: All types support JSON serialization
- **Cross-Crate Sharing**: Avoids duplicate definitions, ensures type consistency