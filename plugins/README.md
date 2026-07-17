# Example Hermes Plugins

This repository ships small Hermes-style plugin examples under `plugins/`.

- `plugins/productivity/calculator`
  - Safe arithmetic, unit conversion, bundled `SKILL.md`, and a `post_tool_call` hook.
- `plugins/developer/json-toolbox`
  - JSON validation, JSON Pointer lookup, bundled `SKILL.md`, and a top-level plugin CLI command.

These examples are intentionally dependency-free and are indexed by the curated
`lingshu-official` plugin search source.

Try them locally:

```bash
lingshu plugins install ./plugins/productivity/calculator
lingshu plugins install ./plugins/developer/json-toolbox

lingshu plugins search --source lingshu calculator
lingshu plugins search --source lingshu json
```
