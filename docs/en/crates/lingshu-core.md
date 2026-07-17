# lingshu-core

## Overview

`lingshu-core` is the **core orchestration layer**, containing the Agent's main loop, prompt construction, model routing, and other core logic. It is the brain of the entire Agent.

## Core Modules

### Agent Construction

- `Agent` — Agent main struct
- `AgentBuilder` — Agent builder supporting chained configuration
- **Configuration** — Model, tools, security policies, context, etc.

### ReAct Loop

- `conversation` — Core conversation loop
- **Thinking Phase** — LLM generates thoughts and tool calls
- **Tool Phase** — Executes tool calls
- **Summary Phase** — Summarizes conversation results

### Prompt Construction

- `prompt_builder` — Prompt builder
- **System Prompts** — SOUL.md, AGENTS.md, MEMORY.md
- **Dynamic Prompts** — Generates prompts based on context
- **Tool Descriptions** — Automatically generates tool list

### Model Routing

- `model_router` — Model router
- **Multi-Model Support** — Selects different models based on task type
- **Cost Optimization** — Automatically selects the most cost-effective model

### Context Compression

- `compression` — Context compression strategy
- **Semantic Compression** — Context summarization based on vectorization
- **Truncation Strategy** — Intelligently truncates historical messages

### Persistent Goals

- `goals/` — Ralph Loop persistent goals
- **Long-Term Goals** — Supports cross-session long-term goals
- **Goal Tracking** — Tracks goal completion progress

## Usage Scenarios

Upper-layer applications (CLI, Gateway, ACP) create and run Agents through this module to handle user conversations.