# 032 — Implementation Plan

## Strategy

Introduce a `SecretResolver` seam in `lingshu-security`, route all
provider-key reads through it, then add backends behind it. The first
backend is the OS keychain (zero external infra); a vault HTTP backend
follows the same trait. `.env` stays as the default fallback so nothing
breaks.

## Architecture

```
   provider construction (model_router.rs, gateway adapters)
            │  needs "ANTHROPIC_API_KEY"
            ▼
   ┌─────────────────────────────────────────────┐
   │ lingshu-security::secrets::SecretResolver    │
   │   fn resolve(name) -> Option<SecretString>    │
   │   (ordered chain, first hit wins)             │
   └─────────────────────────────────────────────┘
        │            │              │
        ▼            ▼              ▼
   ┌─────────┐  ┌──────────┐  ┌──────────────┐
   │ Vault    │  │ OS       │  │ Env / .env   │
   │ backend  │  │ keychain │  │ (dotenvy)    │
   │ (HTTP,   │  │ backend  │  │ DEFAULT      │
   │  bootstrap│  │          │  │ FALLBACK     │
   │  token)  │  │          │  │              │
   └─────────┘  └──────────┘  └──────────────┘
        │
        ▼
   SecretString  ─── never written to .env, zeroized on drop,
                     routed through redact.rs before any log/output
```

## File Map

| File | Change |
|------|--------|
| [crates/lingshu-security/src/secrets.rs](../../../crates/lingshu-security/src/) | **NEW** — `SecretResolver`, `SecretBackend` trait, `SecretString` (zeroizing) |
| [crates/lingshu-security/src/lib.rs](../../../crates/lingshu-security/src/lib.rs) | `pub mod secrets;` |
| [crates/lingshu-security/Cargo.toml](../../../crates/lingshu-security/Cargo.toml) | add `secrecy`/`zeroize`; optional `keyring` feature |
| [crates/lingshu-core/src/model_router.rs](../../../crates/lingshu-core/src/model_router.rs) | resolve provider keys via `SecretResolver`, not raw `std::env::var` |
| [crates/lingshu-cli/src/gateway_setup.rs](../../../crates/lingshu-cli/src/gateway_setup.rs#L1942) | `read_env_key` delegates to resolver |
| [crates/lingshu-core/src/config.rs](../../../crates/lingshu-core/src/config.rs) | `secrets.backend` (`env`\|`keychain`\|`vault`), `secrets.bootstrap_token_env`, `secrets.vault_url` |
| [crates/lingshu-cli/src/cli_args.rs](../../../crates/lingshu-cli/src/cli_args.rs) | `lingshu secret set/get/list` subcommands |

## DRY / SOLID Notes

- **DSP (Dependency Inversion):** call sites depend on the
  `SecretResolver` abstraction, not on `dotenvy` or any specific vault.
- **OCP:** new backend = new `impl SecretBackend`, no call-site edits.
- **Backwards-compatible:** unconfigured ⇒ resolver chain ends at the
  env backend ⇒ identical behaviour to today.
- **Reuse:** route every resolved secret through existing
  [redact.rs](../../../crates/lingshu-security/src/redact.rs); reuse the
  `mcp-tokens` `0o600` file pattern for any on-disk cache.

## Sequencing

1. `secrets.rs` with `SecretResolver` + env backend (pure refactor of
   existing `std::env::var` reads — behaviour unchanged, tests green).
2. OS keychain backend behind a cargo feature.
3. Vault HTTP backend + bootstrap token config.
4. `lingshu secret` CLI + migration helper from `.env`.

## Cross-References

- [003-lingshu-current-state.md](003-lingshu-current-state.md) · [005-acceptance-criteria.md](005-acceptance-criteria.md)
