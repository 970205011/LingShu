---
title: Migrating from Hermes Agent And OpenClaw
description: Import Hermes Agent state directly, or import the Lingshu-native subset of an OpenClaw home and archive the unsupported remainder for manual review.
sidebar:
  order: 6
---

If you're moving from [Hermes Agent](https://github.com/NousResearch/hermes-agent), Lingshu imports the directly compatible state in one step. If you're moving from OpenClaw, Lingshu imports the native subset and archives the rest under `~/.lingshu/migration/openclaw/` instead of guessing.

---

## Hermes Import

| Asset | Source | Destination |
|-------|--------|-------------|
| Configuration | `~/.hermes/config.yaml` | `~/.lingshu/config.yaml` |
| Memories | `~/.hermes/memories/` | `~/.lingshu/memories/` |
| Skills | `~/.hermes/skills/` | `~/.lingshu/skills/` |
| Environment file | `~/.hermes/.env` | `~/.lingshu/.env` |

Hermes session history in `state.db` is imported when the source DB exists and the target session IDs do not already exist.

---

## Hermes Dry Run

Always run the dry-run first to see exactly what will happen:

```bash
lingshu migrate --dry-run
lingshu migrate --source /path/to/.hermes
```

```
Lingshu Migration (dry-run) — no files will be written
────────────────────────────────────────────────────────────────
Source: ~/.hermes/

  Config:   ~/.hermes/config.yaml  →  ~/.lingshu/config.yaml
            (provider: openai, model: gpt-4o)
  Memories: 7 files                →  ~/.lingshu/memories/
  Skills:   12 files               →  ~/.lingshu/skills/
  Env:      ~/.hermes/.env         →  ~/.lingshu/.env
              (4 keys detected, will be merged)

No conflicts detected.

Run `lingshu migrate` (without --dry-run) to execute.
────────────────────────────────────────────────────────────────
```

---

## Hermes Execute

```bash
lingshu migrate
```

```
Lingshu Migration
────────────────────────────────────────────────────────────────
✓  Config written         ~/.lingshu/config.yaml
✓  Memories copied        7/7 files
✓  Skills copied          12/12 files
✓  Env merged             ~/.lingshu/.env
────────────────────────────────────────────────────────────────
Migration complete. Run `lingshu doctor` to verify.
```

---

## OpenClaw Import

OpenClaw uses a different data model. Lingshu therefore splits the import into:

- direct import for the parts that map cleanly into Lingshu
- archival for the parts that do not

Run it with:

```bash
lingshu claw migrate --dry-run
lingshu claw migrate
lingshu claw migrate --preset user-data
lingshu claw migrate --preset full
lingshu claw migrate --migrate-secrets
lingshu claw migrate --workspace-target /absolute/workspace
lingshu claw migrate --skill-conflict rename
```

OpenClaw items imported directly:

| Asset | Source | Destination |
|-------|--------|-------------|
| Persona | `workspace/SOUL.md` | `~/.lingshu/SOUL.md` |
| Memory | `workspace/MEMORY.md`, `workspace/USER.md`, `workspace/memory/*.md` | `~/.lingshu/memories/` |
| Skills | `workspace/skills/`, shared skill directories | `~/.lingshu/skills/openclaw-imports/` |
| Command allowlist | `exec-approvals.json` | `~/.lingshu/command_allowlist.json` |
| Messaging/env | OpenClaw config and credentials files | `~/.lingshu/.env` |
| Selected config | model, tts, MCP servers, terminal timeout, timezone, reasoning effort | `~/.lingshu/config.yaml` |

OpenClaw items archived instead of force-mapped:

- gateway/session/browser/approval/skills-registry/ui/logging config
- supplemental workspace docs such as `IDENTITY.md`, `TOOLS.md`, `HEARTBEAT.md`, `BOOTSTRAP.md`

Archive output lands under `~/.lingshu/migration/openclaw/<timestamp>/`.

## Verify

```bash
lingshu doctor
```

If everything is configured correctly, all checks should pass.

---

## Handling Conflicts

If `~/.lingshu/` already exists (e.g., you ran `lingshu setup` first), the migration will skip files that already exist:

```
  Skills:   12 files               →  ~/.lingshu/skills/
              ⚠ 3 files already exist — skipping (use --overwrite to replace)
```

Hermes import is intentionally conservative. It does not overwrite existing
Lingshu files. If you want a clean re-import, move or remove the specific
target files first, then rerun:

```bash
mv ~/.lingshu/config.yaml ~/.lingshu/config.yaml.backup
lingshu migrate
```

For OpenClaw conflicts, use:

```bash
lingshu claw migrate --overwrite
lingshu claw migrate --skill-conflict rename
```

Or inspect the dry-run manually:

```bash
lingshu migrate --dry-run > /tmp/migration-plan.txt
lingshu claw migrate --dry-run > /tmp/openclaw-plan.txt
# Review and selectively copy files
```

---

## Configuration Mapping

Lingshu uses the same provider names as Hermes. Your existing `config.yaml` provider settings will work directly. A few key differences:

| Hermes config key | Lingshu config key |
|-------------------|---------------------|
| `llm.provider` | `provider` |
| `llm.model` | `model` |
| `tools.allowed_paths` | `tools.file.allowed_roots` |
| `memory.path` | `memory.dir` |
| `skills.path` | `skills.dir` |

---

## Skills Compatibility

Lingshu skills use the same Markdown format as Hermes Agent skills. All skills migrated from Hermes will work as-is.

The only difference: Lingshu's skills system adds a `capabilities` frontmatter field for faster lookup. Lingshu will automatically upgrade skills to the new format the first time they are used.

---

## Keeping Both Agents

You can run Hermes Agent and Lingshu side-by-side without conflict — they use different state directories (`~/.hermes` vs `~/.lingshu`). If you update memories in one, run the migration again to sync to the other.

---

## Reverting

If you want to undo the migration, simply delete `~/.lingshu/` (back it up first):

```bash
cp -r ~/.lingshu ~/.lingshu.pre-migration
rm -rf ~/.lingshu
```

Your Hermes Agent installation is never modified by `lingshu migrate`.

---

## Pro Tips

**Always run `--dry-run` first.** It shows exactly what will be copied and flags any conflicts without making changes. Review it before committing.

**Migrate incrementally.** If you make improvements to your Hermes memories or skills after migration, re-run `lingshu migrate` — it skips files that already exist (unless you use `--overwrite`).

**After migration, use Lingshu for a week before removing Hermes.** This ensures you're comfortable before losing the fallback. Both can coexist indefinitely.

---

## Frequently Asked Questions

**Q: Why does OpenClaw migration archive some files instead of importing them?**

Because Lingshu does not share OpenClaw's config model. Archiving is safer than pretending a field maps cleanly when it does not.

**Q: Some of my Hermes config keys aren't recognized. What do I do?**

Lingshu has a superset of Hermes config but some keys changed names (see the mapping table above). Run `lingshu doctor` after migration — it highlights unrecognized config keys. Then update them using `lingshu config set <new-key> <value>`.

**Q: I use Hermes profiles. Are those migrated?**

Profiles from `~/.hermes/profiles/` are migrated to `~/.lingshu/profiles/`. Each profile's config, memories, and skills are migrated independently.

**Q: Will `lingshu migrate` break my Hermes installation?**

Never. `lingshu migrate` is read-only on the Hermes side — it only reads from `~/.hermes/` and writes to `~/.lingshu/`. Your Hermes setup is completely untouched.

**Q: I want to keep Hermes as a fallback. Is that safe?**

Yes. Both agents coexist. Just be aware that changes to `~/.lingshu/memories/` are not automatically synced back to `~/.hermes/memories/`. Run `lingshu migrate --overwrite` periodically to freshen your Lingshu data from Hermes, or manage them independently.

---

## See Also

- [Installation](/getting-started/installation/) — Install Lingshu first
- [Quick Start](/getting-started/quick-start/) — Get running after migration
- [Configuration](/user-guide/configuration/) — Review migrated config
- [CLI Commands](/reference/cli-commands/) — `lingshu migrate` flags
