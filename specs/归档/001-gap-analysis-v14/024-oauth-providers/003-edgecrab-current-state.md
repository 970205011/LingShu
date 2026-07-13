# 024 — Lingshu Current State

| Area | Status | Location |
|------|--------|----------|
| Nous Portal device OAuth | **Done** | `lingshu-proxy/backend/nous/device_flow.rs` |
| **xAI Grok PKCE OAuth** | **Done** | `lingshu-proxy/oauth/` + `backend/xai/oauth_login.rs` |
| xAI refresh + forwarder | **Done** | `backend/xai/refresh.rs`, `adapter.rs` |
| Auth store (`providers.*`) | **Done** | `backend/auth_file.rs` — Hermes-compatible `auth.json` |
| CLI `lingshu auth add grok` | **Done** | `lingshu-cli/src/auth_cmd.rs` |
| **Claude Pro OAuth** | **Done** | `lingshu-core/src/oauth/anthropic.rs` → `.anthropic_oauth.json` |
| **ChatGPT Pro / Codex OAuth** | **Done** | `lingshu-core/src/oauth/codex.rs` → `auth.json` |
| OAuth env injection for `anthropic/…` | **Done** | `lingshu-core/src/oauth/runtime.rs` + `create_provider_async` |
| Copilot device login | **Done** (separate path) | `edgequake_llm` GitHub device flow via `auth_cmd` |
| Proxy recipes | **Done** | `guide.rs` — Nous + Grok |

## Grok / xAI login (Hermes parity)

1. OIDC discovery `https://auth.x.ai/.well-known/openid-configuration`
2. PKCE loopback on `http://127.0.0.1:56121/callback` (port fallback)
3. Token exchange echoes `code_challenge` + `code_verifier` (xAI requirement)
4. Persist `providers.xai-oauth` with `tokens`, `discovery`, `auth_mode: oauth_pkce`

```bash
lingshu auth add grok          # primary alias (SuperGrok / X Premium+)
lingshu auth add xai-oauth     # canonical provider id
lingshu auth status grok
lingshu auth remove grok
lingshu proxy enable grok && lingshu proxy start --provider xai
```

Remote / SSH:

```bash
LINGSHU_AUTH_NO_BROWSER=1 lingshu auth add grok
LINGSHU_AUTH_MANUAL_PASTE=1 lingshu auth add grok
```

## Still missing (full 024 scope)

1. Dedicated `OAuthProvider` trait module per 004 plan (today: focused modules in `lingshu-core/src/oauth/`).
2. HTTP mock round-trip e2e for Claude/Codex token exchange (unit tests for auth store + PKCE only).
3. Native 401 refresh-and-retry inside edgequake-llm providers (Lingshu adds a CLI provider wrapper for OAuth retries).
4. edgequake-llm first-class `openai-codex` variant (Lingshu uses `openai-compatible` + env bridge).

## Tests

| Test | Crate |
|------|-------|
| `device_flow_round_trip_mock_portal` | `lingshu-proxy` (Nous) |
| `token_exchange_round_trip_mock_auth`, `full_login_with_simulated_callback` | `lingshu-proxy` (xAI PKCE) |
| `resolves_grok_auth_target` | `lingshu-cli` |
| Grok/xAI forwarder e2e | `lingshu-proxy/tests/e2e_*` |

## Cross-References

- [001-overview.md](001-overview.md) · [005-acceptance-criteria.md](005-acceptance-criteria.md)
- Proxy: [../008-openai-compat-proxy/](../008-openai-compat-proxy/)
