# lingshu-acp

## Overview

`lingshu-acp` is the **ACP (Agent Communication Protocol) integration module**, providing Agent communication capabilities for IDEs (such as VS Code, Zed).

## Core Features

### JSON-RPC 2.0 Server

- **stdio Server** — Communicates with IDE through standard input/output
- **Protocol Implementation** — Complete JSON-RPC 2.0 protocol implementation
- **Concurrent Processing** — Supports concurrent request processing

### ACP Protocol

- **Type Definitions** — ACP protocol data type definitions
- **Message Format** — Defines message format between Agent and IDE
- **Session Management** — Manages IDE sessions

### Permission Bridging

- **Permission Management** — Bridges IDE permissions and Agent permissions
- **Security Isolation** — Restricts Agent operation scope in IDE
- **Context Passing** — Passes IDE context to Agent

## Usage Scenarios

- IDE Integration — Run Agent in VS Code, Zed, and other editors
- Code Assistance — Provide intelligent assistance based on code context
- Development Workflow — Integrate into development workflow