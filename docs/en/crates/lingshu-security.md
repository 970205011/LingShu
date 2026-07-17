# lingshu-security

## Overview

`lingshu-security` is the project's **security protection module**, providing multiple security check mechanisms to ensure the Agent does not cause security risks during operation.

## Core Features

### Path Traversal Protection

- **path_jail** — Restricts file operations within specified directories, preventing path traversal attacks

### URL Safety Check

- **SSRF Protection** — Prevents server-side request forgery
- **Allow List** — Only allows access to whitelisted domains

### Command Injection Scanning

- **30+ Dangerous Pattern Detection** — Detects common command injection patterns
- **Shell Escape Detection** — Detects escape characters like `;`, `&&`, `||`, `$(...)`

### Prompt Injection Detection

- **Prompt Injection Protection** — Detects and blocks attempts to bypass system prompts

### Sensitive Information Redaction

- **API Key Redaction** — Automatically hides API keys in logs
- **Token Redaction** — Hides sensitive authentication tokens

## Usage Scenarios

All file operations, terminal commands, and network requests pass through this module's security checks to ensure safe and compliant operations.