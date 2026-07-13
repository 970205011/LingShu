# Binary CLI Improvement Test Plan

Status: accepted

## Objectives

- prove every documented top-level binary command has a live help path
- prove binary command dispatch remains wired after the runtime-home fix
- prove custom `--config` paths rebase the effective runtime home
- prove `config edit` accepts editor commands with arguments
- prove `version` output stays aligned with the model catalog

## Automated Verification

1. `cargo fmt --all --check`
2. `cargo clippy -p lingshu-cli -- -D warnings`
3. `cargo test -p lingshu-cli`
4. `cargo test --workspace`
5. `cargo test --workspace -- --include-ignored`

Note: real-browser launch tests remain opt-in even under `--include-ignored`.
Set `LINGSHU_RUN_BROWSER_LAUNCH_TESTS=1` only in a deliberate headless environment.

## Key Regression Tests

- `main::tests::runtime_home_for_config_override_uses_parent_directory`
- `main::tests::activate_runtime_home_from_config_sets_lingshu_home`
- `main::tests::editor_command_from_env_supports_editor_arguments`
- `main::tests::version_report_covers_catalog_providers`
- existing clap parser coverage in [`crates/lingshu-cli/src/cli_args.rs`](/Users/raphaelmansuy/Github/03-working/lingshu/crates/lingshu-cli/src/cli_args.rs)

## Built-Binary Smoke Sweep

- `target/debug/lingshu --help`
- `target/debug/lingshu --version`
- `target/debug/lingshu version`
- `target/debug/lingshu status`
- `target/debug/lingshu profile --help`
- `target/debug/lingshu completion --help`
- `target/debug/lingshu setup --help`
- `target/debug/lingshu doctor --help`
- `target/debug/lingshu migrate --help`
- `target/debug/lingshu acp --help`
- `target/debug/lingshu whatsapp --help`
- `target/debug/lingshu sessions --help`
- `target/debug/lingshu config --help`
- `target/debug/lingshu tools --help`
- `target/debug/lingshu mcp --help`
- `target/debug/lingshu plugins --help`
- `target/debug/lingshu cron --help`
- `target/debug/lingshu gateway --help`
- `target/debug/lingshu skills --help`
