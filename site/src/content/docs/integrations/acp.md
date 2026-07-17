---
title: ACP / VS Code Copilot
description: Use Lingshu as a VS Code GitHub Copilot agent via the Agent Communication Protocol (ACP). JSON-RPC 2.0 stdio adapter setup, manifest configuration, and testing.
sidebar:
  order: 1
---

Lingshu implements the [Agent Communication Protocol](https://github.com/i-am-bee/acp) (ACP) — a JSON-RPC 2.0 stdio interface that lets it register as a VS Code GitHub Copilot agent, or integrate with any ACP-compatible agent runner.

---

## How ACP Works

ACP is a simple protocol: the host (VS Code Copilot) launches Lingshu as a subprocess and communicates via JSON-RPC 2.0 messages over stdin/stdout:

```
VS Code Copilot
      │   (launches subprocess)
      ▼
  lingshu acp
      │
      ▼  JSON-RPC 2.0 over stdin/stdout
      │
  lingshu-acp crate
      │
      ▼
  lingshu-core (ReAct loop)
```

---

## Setting Up in VS Code

### Prerequisites

- VS Code with GitHub Copilot extension installed
- Lingshu installed and configured (`lingshu doctor` should pass)

### 1. Generate Workspace-Local ACP Files

Run this from the workspace you want VS Code to use:

```bash
lingshu acp init
```

This creates:

- `.lingshu/acp_registry/agent.json`
- `.vscode/settings.json`

The generated settings point VS Code at a workspace-local ACP registry, so you
do not need to hard-code the path to your Lingshu checkout.

### 2. Inspect the Generated Manifest

The generated agent manifest looks like this:

```json
{
  "name": "lingshu",
  "description": "Lingshu — an ACP-compatible agent with file, terminal, and skill tools. Launched as a child process and communicates via JSON-RPC 2.0 over stdio.",
  "version": "<current-version>",
  "launch": {
    "type": "command",
    "command": "lingshu acp"
  },
  "protocol": {
    "transport": "stdio",
    "format": "jsonrpc2"
  },
  "capabilities": {
    "session": {
      "fork": true,
      "list": true
    },
    "approval": true,
    "streaming": true
  }
}
```

### 3. Configure VS Code

`lingshu acp init` writes the VS Code entry automatically. The generated
settings look like this:

```json
{
  "acpClient.agents": [
    {
      "name": "lingshu",
      "registryDir": "/absolute/path/to/workspace/.lingshu/acp_registry"
    }
  ]
}
```

If your workspace already has `.vscode/settings.json`, Lingshu preserves the
other settings and only upserts the `lingshu` ACP entry.

### 4. Use in Copilot Chat

In the Copilot Chat panel, type `@lingshu` to route your request to Lingshu:

```
@lingshu fix all failing tests in src/
@lingshu refactor the authentication module to use JWT
@lingshu write a benchmark for the parser
```

---

## Starting the ACP Server Manually

For testing or integration with other ACP hosts:

```bash
lingshu acp
# Listening on stdin/stdout for ACP messages...
```

Lingshu reads JSON-RPC 2.0 requests from stdin and writes responses to stdout. Stderr is used for logging.

### Testing with a Raw Message

```bash
echo '{"jsonrpc":"2.0","id":1,"method":"agent/chat","params":{"messages":[{"role":"user","content":"hello"}]}}' | lingshu acp
```

---

## ACP Capabilities

Lingshu's ACP adapter exposes all core capabilities:

| Capability | Supported |
|------------|-----------|
| Single-turn chat | ✓ |
| Multi-turn conversation | ✓ |
| Streaming tokens | ✓ |
| Tool calls (file, terminal, web, etc.) | ✓ |
| Session persistence | ✓ |
| Memory injection | ✓ |
| Skill loading | ✓ |

---

## Security in ACP Mode

When running in ACP mode, Lingshu applies all the same security controls as in
interactive mode. The editor workspace becomes the session root, file tools can
only read and write inside the workspace plus configured `tools.file.allowed_roots`,
and deny-list restrictions still win over both. The ACP host does not bypass any
security layer.

Tool calls are logged to stderr (for debugging), not to the ACP response stream.

---

## Troubleshooting

### `lingshu acp` exits immediately

Check that `lingshu doctor` passes and your API keys are set. The ACP server requires a working LLM provider.

### VS Code doesn't show Lingshu as an agent

Run `lingshu acp init` from the workspace again, then verify that `lingshu`
is in `$PATH` (`which lingshu`). Restart or reload VS Code after updating
settings.

### Tool calls fail with permission errors

Run `lingshu doctor` to check allowed roots and tool configuration. The VS Code workspace directory is always allowed automatically; `tools.file.allowed_roots` only adds extra locations outside that workspace.

---

## Pro Tips

- **Use `@lingshu` without a profile** first — the default `helpful` personality works well for most VS Code tasks.
- **Prefix with the directory**: `@lingshu Fix all failing tests in src/auth/` is faster than `@lingshu fix tests` because the agent can skip the discovery phase.
- **Combine with skills**: Drop a `skills/` directory into your workspace root. Lingshu picks it up automatically in ACP mode, giving the agent custom workflows tuned to your project.
- **Send SIGINT (Ctrl-C in terminal)** to cancel an in-flight ACP request without restarting VS Code.
- **Test the raw protocol** with the `echo | lingshu acp` pattern before debugging VS Code config issues — it confirms the binary itself is working.

---

## FAQ

**Does ACP mode save conversation history?**
Yes. Each VS Code workspace gets its own session in `~/.lingshu/state.db`. Conversation history persists across VS Code restarts.

**Can I use a custom model in ACP mode?**
Set `LINGSHU_MODEL=openai/gpt-4o` or configure `model` in `~/.lingshu/config.yaml`. ACP mode inherits all config settings.

**Does the agent have access to the file system in ACP mode?**
Yes — the same security policy applies. The workspace root is always allowed, and `tools.file.allowed_roots` can extend access to extra locations. Files outside that effective policy are blocked.

**Is ACP mode compatible with remote development (SSH, Dev Containers)?**
Yes, as long as `lingshu` is installed on the remote host and is in `$PATH` as seen by VS Code.

---

## See Also

- [Security Model](/user-guide/security/) — same rules apply in ACP mode
- [Skills System](/features/skills/) — project-specific skill files loaded automatically
- [Configuration Reference](/reference/configuration/) — tune model, iterations, and toolsets
