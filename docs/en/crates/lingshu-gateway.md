# lingshu-gateway

## Overview

`lingshu-gateway` is the **messaging gateway module**, supporting integration with multiple messaging platforms, allowing the Agent to run on different platforms.

## Supported Platforms

### Enterprise Collaboration
- **Feishu** — REST API integration
- **DingTalk** — Stream SDK integration
- **WeCom** — WebSocket + REST integration

### Social Platforms
- **WeChat** — iLink Bot API

### Email
- **Email** — SMTP + inbound webhook

### Smart Home
- **Home Assistant** — WebSocket + REST integration

### General Interface
- **Webhook** — axum HTTP POST
- **API Server** — axum OpenAI-compatible HTTP interface

## Core Features

### Message Adaptation

- **Message Format Conversion** — Converts messages from different platforms to unified format
- **Event Handling** — Handles messages, events, callbacks, etc.
- **State Sync** — Syncs Agent state to platforms

### Gateway Hooks

- **Pre-Hook** — Hooks before message processing
- **Post-Hook** — Hooks after message processing
- **Error Hook** — Error handling hooks

### Platform Pairing

- **Auto-Pairing** — Automatically discovers and pairs platforms
- **Configuration Management** — Manages platform configurations
- **Connection Management** — Manages platform connections

## Usage Scenarios

- Multi-Platform Deployment — Run the same Agent on multiple messaging platforms
- Message Aggregation — Unify processing of messages from multiple platforms
- Automated Workflows — Trigger automated tasks through messages