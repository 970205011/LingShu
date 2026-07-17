# lingshu-mcp

## Overview

`lingshu-mcp` is the **MCP (Model Context Protocol) tool server integration module**, supporting communication with external MCP servers to extend the Agent's tool capabilities.

## Core Features

### MCP Service Discovery

- **Auto-Discovery** — Automatically discovers local and remote MCP servers
- **Service Registration** — Supports MCP server registration and deregistration
- **Health Check** — Periodically checks MCP server status

### Tool Invocation Proxy

- **Unified Invocation Interface** — Converts MCP tool calls to unified format
- **Parameter Conversion** — Automatically converts parameter formats
- **Result Processing** — Unified processing of tool return results

### OAuth Authentication

- **OAuth 2.0 Support** — Supports OAuth-authenticated MCP servers
- **Token Management** — Automatically manages authentication tokens
- **Refresh Mechanism** — Automatically refreshes expired tokens

## Usage Scenarios

- Extend Toolset — Add third-party tools through MCP servers
- Security Isolation — Deploy sensitive tools on independent MCP servers
- Ecosystem Integration — Access community-shared MCP tools