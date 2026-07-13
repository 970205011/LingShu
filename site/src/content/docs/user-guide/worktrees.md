---
title: Git Worktrees
description: Run multiple Lingshu agents in parallel on the same repository using isolated git worktrees. Grounded in crates/lingshu-cli/src/cli_args.rs.
sidebar:
  order: 7
---

Git worktrees let you run multiple Lingshu sessions in parallel on the same repository without agents interfering with each other. Each session gets its own branch and working directory.

---

## When to Use Worktrees

Use worktrees when you want to:

- Run two agents simultaneously on the same repo
- Try an approach in isolation before deciding to keep it
- Work on a feature while an agent handles an unrelated bug fix
- Evaluate different prompting strategies in parallel

---

## Enabling Worktrees

### Per-invocation

```bash
lingshu -w "refactor the authentication module"
lingshu --worktree "add rate limiting to the API"
```

Each `-w` invocation creates a new branch and worktree under `.worktrees/` in your current git repository.

### Always-on

```yaml
# ~/.lingshu/config.yaml
worktree: true
```

You can also set `LINGSHU_WORKTREE=1` or use `/worktree on` inside the TUI to persist the same default for future launches.

### One-shot (quiet mode)

```bash
lingshu -w -q "write tests for the parser module" | tee output.txt
```

---

## How It Works

When you run `lingshu -w`:

1. Lingshu creates a new branch: `lingshu/lingshu-<short-id>`
2. Creates a worktree at `.worktrees/lingshu-<short-id>/`
3. Starts the agent session from that worktree directory
4. **On exit:** If the worktree has no unpushed commits, it is removed automatically. If it contains branch-local commits that have not been pushed, Lingshu preserves it for manual recovery.

```
my-project/
├── src/              # main branch
├── .worktrees/
│   ├── lingshu-a1b2c3d4/   # agent session 1
│   └── lingshu-e5f6a7b8/   # agent session 2
```

---

## Parallel Workflow Example

```bash
# Terminal 1 — refactor auth
lingshu -w "refactor authentication to use JWT with refresh tokens"

# Terminal 2 — add tests
lingshu -w "write comprehensive unit tests for the user module"

# Terminal 3 — fix a bug
lingshu -w "fix the race condition in the session manager"
```

All three agents work in isolation. When done, review each branch, cherry-pick what you want, and clean up:

```bash
git branch -a                  # list all lingshu branches
git diff main lingshu/...     # review changes
git merge lingshu/...         # merge good work
git branch -D lingshu/...     # clean up
```

---

## Including Gitignored Files

By default, worktrees don't inherit gitignored files (`.env`, `node_modules/`, `.venv/`, etc.). Create a `.worktreeinclude` file in your repo root to copy specified patterns into each worktree:

```
# .worktreeinclude
.env
.venv/
node_modules/
.cargo/
```

Files matching these patterns are materialized into new worktrees before the agent starts.
Files are handled conservatively:

- Regular files are copied
- Directories are symlinked on Unix when safe, otherwise copied
- Path traversal and symlink escapes outside the repo are rejected

---

## Worktrees in Config (Global Toggle)

Worktree mode is now first-class configuration:

```yaml
# ~/.lingshu/config.yaml
worktree: true
```

The TUI exposes the same state through `/worktree`:

```text
/worktree            show current checkout + saved default
/worktree on         enable isolated worktrees for future launches
/worktree off        disable the saved default
/worktree toggle     flip the saved default
```

Important: the toggle affects future launches only. It does not move the live TUI session into a newly created worktree.

---

## Cleaning Up

Stale worktrees that weren't cleaned automatically (e.g. the agent crashed):

```bash
# List all worktrees
git worktree list

# Remove a stale worktree
git worktree remove .worktrees/lingshu-a1b2c3d4
git branch -D lingshu/lingshu-a1b2c3d4
```

Or prune all worktrees whose directories no longer exist:

```bash
git worktree prune
```

---

## Pro Tips

**Use worktrees for every risky task.** If that is your normal operating mode, set `worktree: true` once and use `/worktree off` when you intentionally want the primary checkout.

**Review the branch diff before merging.** The agent may have made changes you want to cherry-pick rather than merge wholesale:
```bash
git diff main lingshu/lingshu-a1b2c3d4 -- src/auth.rs
git show lingshu/lingshu-a1b2c3d4:src/auth.rs
```

**Name sessions when using worktrees.** `lingshu -w --session auth-refactor` still helps correlate transcripts and saved sessions, even though the git branch name itself remains an auto-generated disposable `lingshu/lingshu-<short-id>`.

---

## Frequently Asked Questions

**Q: Do worktrees work in repos with submodules?**

Submodules are not automatically initialized in new worktrees. Run `git submodule update --init` in the worktree directory after Lingshu creates it.

**Q: The agent created changes in the worktree but I want them in main. How do I merge?**

```bash
git merge lingshu/lingshu-a1b2c3d4        # merge all changes
git cherry-pick <sha>                        # take specific commits
git diff main lingshu/... | git apply       # apply as uncommitted changes
```

**Q: I ran `lingshu -w` but my `.env` file isn't in the worktree. How do I fix this?**

Add `.env` to `.worktreeinclude` in your repo root:
```
# .worktreeinclude
.env
.venv/
node_modules/
```
Lingshu copies regular files into new worktrees so secrets are available. Safe directory includes may be symlinked on Unix to avoid expensive duplication.

**Q: Can I run multiple agents in parallel worktrees at the same time?**

Yes — that's one of the main use cases. Run three terminals:
```bash
lingshu -w "explore approach A"
lingshu -w "explore approach B"
lingshu -w "explore approach C"
```
Each gets its own branch and worktree directory. They don't interfere.

**Q: A worktree directory still exists but `git worktree list` doesn't show it.**

Run `git worktree prune` to clean up stale references. Then manually `rm -rf .worktrees/<stale-dir>`.

---

## See Also

- [Quick Start](/getting-started/quick-start/) — `-w` flag in the getting started context
- [Sessions](/user-guide/sessions/) — Session management across worktree sessions
- [CLI Commands](/reference/cli-commands/) — `--worktree` flag details
