---
title: Backup & Import
description: Export and import Lingshu configuration, sessions, memories, and skills. Grounded in crates/lingshu-cli/src/backup.rs.
sidebar:
  order: 13
---

Lingshu provides backup and import functionality for migrating between machines, creating snapshots, or disaster recovery.

---

## Backup

Export your Lingshu state to a compressed archive:

```bash
lingshu backup
# Creates ~/.lingshu/backups/lingshu-backup-YYYY-MM-DD.tar.gz
```

### What's Included

| Asset | Path | Backup |
|-------|------|--------|
| Configuration | `~/.lingshu/config.yaml` | ✅ |
| Environment | `~/.lingshu/.env` | ✅ |
| Memories | `~/.lingshu/memories/` | ✅ |
| Skills | `~/.lingshu/skills/` | ✅ |
| Sessions DB | `~/.lingshu/sessions.db` | ✅ |
| Skins | `~/.lingshu/skins/` | ✅ |
| MCP tokens | `~/.lingshu/mcp-tokens/` | ✅ |

---

## Import

Restore from a backup archive:

```bash
lingshu import path/to/lingshu-backup.tar.gz
```

The import extracts files into `~/.lingshu/`, preserving the directory structure. Existing files are overwritten.

---

## Migration from Hermes Agent

If migrating from [hermes-agent](https://github.com/970205011/lingshu/hermes-agent):

```bash
lingshu migrate --dry-run    # preview what will be imported
lingshu migrate              # live migration
```

| Asset | Source | Destination |
|-------|--------|-------------|
| Config | `~/.hermes/config.yaml` | `~/.lingshu/config.yaml` |
| Memories | `~/.hermes/memories/` | `~/.lingshu/memories/` |
| Skills | `~/.hermes/skills/` | `~/.lingshu/skills/` |
| Env vars | `~/.hermes/.env` | `~/.lingshu/.env` |

---

## Debug Dump

For diagnostics, use `/dump` or `/debug` in the TUI to inspect current session state, loaded tools, and configuration.
