# lingshu-sdk-core

## Overview

`lingshu-sdk-core` is the **SDK core module**, providing a semver-stable API facade for third-party application integration.

## Core Modules

### SDK Agent

- `SdkAgent` — SDK Agent main struct
- `SdkAgentBuilder` — SDK Agent builder
- **Configuration** — Model, tools, security policies, etc.

### SDK Configuration

- `SdkConfig` — SDK configuration
- **Model Configuration** — Configure LLM provider and model
- **Tool Configuration** — Configure available tools
- **Security Configuration** — Configure security policies

### SDK Session

- `SdkSession` — Session management
- **Session Creation** — Create new session
- **Session Recovery** — Restore historical session
- **Session Persistence** — Persist session data

### API Stability

- **semver Compatible** — Follows semantic versioning
- **Backward Compatible** — Maintains backward compatibility in new versions
- **Deprecation Policy** — Clear API deprecation policy

## Usage Scenarios

- Third-Party Integration — Other applications integrate Lingshu Agent
- Embedded Agent — Embed Agent capabilities in applications
- Custom Client — Build custom Agent clients