# lingshu-llm

## Overview

`lingshu-llm` is the **LLM abstraction layer**, providing a unified LLM invocation interface for upper layers, masking API differences between different providers.

## Core Features

### Unified Interface

- `LLMProvider` — LLM provider trait, defining unified invocation interface
- `ChatMessage` — Unified chat message format
- `ToolCallResponse` — Unified tool invocation response format

### Multi-Provider Support

Supports all major LLM providers:
- OpenAI / Azure OpenAI
- Anthropic Claude
- Google Gemini
- Groq
- Doubao, Zhipu, Alibaba Tongyi, and other providers

### Model Catalog

- **YAML-Driven** — Manages all available models through configuration files
- **Model Discovery** — Dynamically probes available models
- **Version Management** — Supports model version switching

### Failover

- **Automatic Degradation** — Automatically switches to backup model when primary fails
- **Retry Mechanism** — Automatically retries on network errors

## Usage Scenarios

Upper-layer applications (`lingshu-core`, `lingshu-cli`) call LLMs through this module without worrying about the underlying specific provider.