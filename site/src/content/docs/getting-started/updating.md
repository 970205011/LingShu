---
title: Updating & Uninstalling
description: Keep Lingshu up to date or cleanly remove it. Covers cargo install, binary, Docker, and migration of user data.
sidebar:
  order: 3
---

## Updating Lingshu

### Recommended

```bash
lingshu update
```

`lingshu update` is channel-aware. It detects whether the current install came
from npm, PyPI/pipx, cargo, Homebrew, source, or a manual binary install, then
either runs the right upgrade command or prints safe manual guidance.

### From crates.io

```bash
cargo install lingshu-cli --force
```

The `--force` flag reinstalls even if the same version is already present. After the build completes, your config, memories, and skills in `~/.lingshu/` are untouched.

### Pre-built Binary

Download the latest archive from [GitHub Releases](https://github.com/970205011/lingshu/releases) and replace the binary:

```bash
# macOS / Linux — replace in place
sudo cp lingshu /usr/local/bin/lingshu
lingshu --version
```

### Docker

```bash
docker pull ghcr.io/raphaelmansuy/lingshu:latest
```

docker-compose:

```bash
docker compose pull
docker compose up -d
```

### Source Build

```bash
cd lingshu
git pull origin main
cargo build --release
```

### Homebrew

```bash
brew update
brew upgrade lingshu
```

If `lingshu --version` still reports an older release after that, the tap itself is stale rather than your local machine.
Use npm, pip, cargo, Docker, or the GitHub Release binaries until the tap sync workflow updates `raphaelmansuy/homebrew-tap`.

---

## Check Your Current Version

```bash
which lingshu
lingshu --version
# lingshu <current-version>
```

---

## Uninstalling Lingshu

### 1. Remove the binary

```bash
# If installed via cargo
cargo uninstall lingshu-cli

# If installed as a pre-built binary
rm /usr/local/bin/lingshu
```

### 2. Remove configuration and state (optional)

:::caution
This deletes **all memories, skills, and session history**. Back up `~/.lingshu/` first if you want to preserve them.
:::

```bash
rm -rf ~/.lingshu
```

### 3. Remove shell completions (if installed)

```bash
rm ~/.zsh/completions/_lingshu         # zsh
rm ~/.local/share/bash-completion/completions/lingshu  # bash
rm ~/.config/fish/completions/lingshu.fish              # fish
```

---

## Backing Up Your Data

Before updating or uninstalling, back up your user data:

```bash
cp -r ~/.lingshu ~/.lingshu.bak
```

Your data includes:
- `~/.lingshu/config.yaml` — provider settings and preferences
- `~/.lingshu/memories/` — persistent agent memory files
- `~/.lingshu/skills/` — custom and learned skills
- `~/.lingshu/state.db` — full session history (SQLite)

---

## Migrating to a New Machine

1. Copy `~/.lingshu/` to the new machine
2. Install Lingshu (any method above)
3. Run `lingshu doctor` to verify API keys are set

If moving from Hermes Agent, use `lingshu migrate`. If moving from OpenClaw,
use `lingshu claw migrate` — see [Migration](/user-guide/migration/).

---

## Staying Up to Date

Lingshu follows [semantic versioning](https://semver.org/). Breaking changes are announced in the [Changelog](/changelog/).

**Subscribe to releases:** Watch the [GitHub repository](https://github.com/970205011/lingshu) → "Releases only" to be notified of new versions.

**Automated update check:** Lingshu can notify you on startup when a newer release exists. Disable with `display.check_for_updates: false`. Tune the refresh cadence with `display.update_check_interval_hours`.

---

## Frequently Asked Questions

**Q: Will updating overwrite my config, memories, or skills?**

Never. Updates only replace the binary — `~/.lingshu/` is never touched. Your full session history, memories, skills, and config survive all updates.

**Q: Do I need to re-run `lingshu setup` after updating?**

No, unless the update adds new required config fields (rare, always documented in the changelog). Run `lingshu doctor` to catch any new issues.

**Q: How do I update to a specific version, not the latest?**

`cargo install lingshu-cli --version <version> --force`

For pre-built binaries, download the specific tag from GitHub Releases.

**Q: What does `lingshu update` actually do?**

It depends on how you installed Lingshu:

- npm: runs `npm install -g lingshu-cli@<version>`
- pipx: runs `pipx upgrade lingshu-cli`
- pip: runs `python -m pip install --upgrade lingshu-cli==<version>`
- cargo: runs `cargo install lingshu-cli --locked --force --version <version>`
- brew: runs `brew update` then `brew upgrade lingshu`
- source or manual binary: prints safe manual steps instead of mutating the install blindly

**Q: I upgraded `lingshu-cli`, but `lingshu --version` still shows an old release. Why?**

Two common causes were fixed in this repository:

- npm used to keep an old downloaded native binary if the file already existed.
- PyPI used to prefer any native `lingshu` already on `PATH`, even if it was older than the package you had just installed.

If you still hit this locally, run:

```bash
which -a lingshu
lingshu --version
```

If the wrong binary is coming from Homebrew or an old cargo install, remove or upgrade that install.
For npm and PyPI wrapper installs, reinstalling now self-heals the cached native binary to the package version.

**Q: The new version has a new config option I want to use. How do I add it?**

```bash
lingshu config set memory.auto_flush true
```
Or open `~/.lingshu/config.yaml` in your editor. New options use defaults if not present — you only need to set them if you want non-default behavior.

**Q: Can I roll back to the previous version?**

Yes. Re-install any previous version from crates.io or download the binary from GitHub Releases. Your data is always compatible across patch versions and usually across minor versions (see changelog for exceptions).
