# lingshu-plugins

## Overview

`lingshu-plugins` is the **plugin system module**, supporting dynamic loading and execution of third-party plugins to extend the Agent's functionality.

**Difference from Tools**:
- **Plugins** are **third-party extensions**, dynamically loaded, providing optional functionality (e.g., industry-specific capabilities)
- **Tools** are **built-in tools**, compiled into the binary, providing basic capabilities (e.g., file read/write, command execution)
- Plugins are **module-level extensions** with complete lifecycle management, Tools are **function-level operations**

## Core Features

### Plugin Discovery

- **Auto-Discovery** — Scans plugin directories, automatically discovers available plugins
- **Plugin Index** — Maintains plugin index and metadata
- **Version Management** — Supports plugin version control

### Security Scanning

- **Static Analysis** — Performs security scanning on plugin code
- **Permission Check** — Checks required permissions for plugins
- **Sandbox Isolation** — Restricts plugin operation scope

### Host API

- **Platform Information** — Provides system information
- **Memory Management** — Provides memory read/write interface
- **Session Management** — Provides session operation interface
- **Logging** — Provides logging interface
- **Task Delegation** — Provides task delegation interface

### Plugin Hub

- **Search** — Search available plugins
- **Installation Management** — Install and uninstall plugins
- **Update Check** — Check for plugin updates

## Usage Scenarios

- Extend Functionality — Add custom functionality through plugins
- Ecosystem Integration — Access community-developed plugins
- Customization — Load specific plugins based on requirements