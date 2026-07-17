pub use crate::hermes::{
    HermesCliCommand, HermesEntrypointPlugin, HermesPluginManifest, discover_entrypoint_plugins,
    extract_pre_llm_context, invoke_cli_command as invoke_hermes_cli_command,
    invoke_hook as invoke_hermes_hook, looks_like_hermes_plugin, parse_hermes_manifest,
    supports_hook as hermes_supports_hook, synthesize_entrypoint_manifest,
    synthesize_manifest as synthesize_hermes_manifest,
};