use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use anyhow::{Context, anyhow, bail};
use chrono::Utc;
use lingshu_core::AppConfig;
use lingshu_mcp::app::auth::{read_mcp_token_status, remove_mcp_token, write_mcp_token};
use serde::{Deserialize, Serialize};

use crate::cli_args::AuthCommand;
use crate::{gateway_setup, mcp_oauth, mcp_support};

#[derive(Debug, Clone, PartialEq, Eq)]
enum AuthTarget {
    Copilot,
    Mcp(String),
    NousPortal,
    OauthRemoved,
    Provider(&'static ProviderAuthSpec),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ProviderAuthSpec {
    canonical: &'static str,
    aliases: &'static [&'static str],
    env_vars: &'static [&'static str],
    description: &'static str,
    interactive_login: bool,
}

const PROVIDER_AUTH_SPECS: &[ProviderAuthSpec] = &[
    ProviderAuthSpec {
        canonical: "openai",
        aliases: &[],
        env_vars: &["OPENAI_API_KEY"],
        description: "OpenAI API key",
        interactive_login: false,
    },
    ProviderAuthSpec {
        canonical: "anthropic",
        aliases: &[],
        env_vars: &["ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN"],
        description: "Anthropic-compatible API key",
        interactive_login: false,
    },
    ProviderAuthSpec {
        canonical: "gemini",
        aliases: &["google"],
        env_vars: &["GEMINI_API_KEY", "GOOGLE_API_KEY"],
        description: "Google Gemini API key",
        interactive_login: false,
    },
    ProviderAuthSpec {
        canonical: "openrouter",
        aliases: &[],
        env_vars: &["OPENROUTER_API_KEY"],
        description: "OpenRouter API key",
        interactive_login: false,
    },
    ProviderAuthSpec {
        canonical: "nvidia",
        aliases: &["nim", "nvidia-nim"],
        env_vars: &["NVIDIA_API_KEY"],
        description: "NVIDIA NIM API key",
        interactive_login: false,
    },
    ProviderAuthSpec {
        canonical: "xai",
        aliases: &["grok"],
        env_vars: &["XAI_API_KEY"],
        description: "xAI API key",
        interactive_login: false,
    },
    ProviderAuthSpec {
        canonical: "mistral",
        aliases: &[],
        env_vars: &["MISTRAL_API_KEY"],
        description: "Mistral API key",
        interactive_login: false,
    },
    ProviderAuthSpec {
        canonical: "groq",
        aliases: &[],
        env_vars: &["GROQ_API_KEY"],
        description: "Groq API key",
        interactive_login: false,
    },
    ProviderAuthSpec {
        canonical: "cohere",
        aliases: &[],
        env_vars: &["COHERE_API_KEY"],
        description: "Cohere API key",
        interactive_login: false,
    },
    ProviderAuthSpec {
        canonical: "perplexity",
        aliases: &[],
        env_vars: &["PERPLEXITY_API_KEY"],
        description: "Perplexity API key",
        interactive_login: false,
    },
    ProviderAuthSpec {
        canonical: "deepseek",
        aliases: &[],
        env_vars: &["DEEPSEEK_API_KEY"],
        description: "DeepSeek API key",
        interactive_login: false,
    },
    ProviderAuthSpec {
        canonical: "huggingface",
        aliases: &["hf"],
        env_vars: &["HUGGING_FACE_HUB_TOKEN", "HUGGINGFACE_API_KEY"],
        description: "Hugging Face token",
        interactive_login: false,
    },
    ProviderAuthSpec {
        canonical: "zai",
        aliases: &[],
        env_vars: &["ZAI_API_KEY"],
        description: "Z.AI / GLM API key",
        interactive_login: false,
    },
];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct AuthStore {
    version: u32,
    active_provider: Option<String>,
    providers: BTreeMap<String, ProviderAuthState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ProviderAuthState {
    auth_type: String,
    env_vars: Vec<String>,
    api_key: Option<String>,
    source: String,
    updated_at: String,
}

pub async fn run(command: AuthCommand) -> anyhow::Result<()> {
    let result = run_capture(command).await?;
    if !result.trim().is_empty() {
        println!("{}", result);
    }
    Ok(())
}

pub async fn run_capture(command: AuthCommand) -> anyhow::Result<String> {
    match command {
        AuthCommand::List => list_targets(),
        AuthCommand::Status { target } => status_target(target.as_deref()).await,
        AuthCommand::Add { target, token, .. } => add_target(&target, token, false, false, false, None).await,
        AuthCommand::Login { target, .. } => {
            login_target_capture(target.as_deref().unwrap_or("copilot"), false, false, false, None).await
        },
        AuthCommand::Remove { target } => remove_target(&target).await,
        AuthCommand::Reset { target } => reset_target(target.as_deref()).await,
        AuthCommand::Grok { command: _ } => {
            Ok("OAuth-based authentication has been removed per ADR-003. Use environment variables for API keys instead.".to_string())
        }
    }
}

pub fn is_grok_auth_target(_raw_target: &str) -> bool {
    false
}

pub fn target_uses_interactive_oauth(raw_target: &str) -> bool {
    matches!(resolve_target(raw_target), Ok(AuthTarget::NousPortal))
}

pub async fn login_target(raw_target: &str) -> anyhow::Result<()> {
    let report = login_target_capture(raw_target, false, false, false, None).await?;
    if !report.trim().is_empty() {
        println!("{}", report);
    }
    Ok(())
}

pub async fn login_target_capture(
    raw_target: &str,
    _no_browser: bool,
    _manual_paste: bool,
    _loopback: bool,
    _oauth_code: Option<String>,
) -> anyhow::Result<String> {
    match resolve_target(raw_target)? {
        AuthTarget::Copilot => {
            bail!("GitHub Copilot authentication has been removed per ADR-003.")
        }
        AuthTarget::Mcp(name) => {
            let summary = mcp_oauth::login_mcp_server(&name, |_| {}).await?;
            Ok(summary)
        }
        AuthTarget::NousPortal => {
            bail!("OAuth-based authentication has been removed per ADR-003. Use environment variables for API keys instead.")
        }
        AuthTarget::OauthRemoved => {
            bail!("OAuth-based authentication has been removed per ADR-003. Use environment variables for API keys instead.")
        }
        AuthTarget::Provider(spec) => {
            bail!(
                "'{}' uses env-backed credentials. Use `lingshu auth add provider/{} --token <secret>`",
                spec.canonical,
                spec.canonical,
            )
        }
    }
}

async fn add_target(
    raw_target: &str,
    token: Option<String>,
    _no_browser: bool,
    _manual_paste: bool,
    _loopback: bool,
    _oauth_code: Option<String>,
) -> anyhow::Result<String> {
    match resolve_target(raw_target)? {
        AuthTarget::NousPortal => {
            bail!("OAuth-based authentication has been removed per ADR-003. Use environment variables for API keys instead.")
        }
        AuthTarget::OauthRemoved => {
            bail!("OAuth-based authentication has been removed per ADR-003. Use environment variables for API keys instead.")
        }
        AuthTarget::Copilot => {
            bail!("GitHub Copilot authentication has been removed per ADR-003.")
        }
        AuthTarget::Mcp(name) => {
            let token = token.as_deref().ok_or_else(|| {
                anyhow!("`lingshu auth add {raw_target}` requires `--token <bearer-token>`")
            })?;
            write_mcp_token(&name, token.trim())
                .with_context(|| format!("failed to write token for MCP server '{name}'"))?;
            Ok(format!("Stored bearer token for MCP server '{name}'."))
        }
        AuthTarget::Provider(spec) => {
            let token = token.as_deref().ok_or_else(|| {
                anyhow!(
                    "`lingshu auth add provider/{}` requires `--token <secret>`",
                    spec.canonical,
                )
            })?;
            for env_var in spec.env_vars {
                gateway_setup::save_env_key(env_var, token.trim()).with_context(|| {
                    format!(
                        "failed to write {env_var} to {}",
                        gateway_setup::env_file_path().display()
                    )
                })?;
            }
            write_provider_auth_state(
                spec.canonical,
                ProviderAuthState {
                    auth_type: "api_key".into(),
                    env_vars: spec
                        .env_vars
                        .iter()
                        .map(|value| (*value).to_string())
                        .collect(),
                    api_key: Some(token.trim().to_string()),
                    source: "lingshu-auth".into(),
                    updated_at: Utc::now().to_rfc3339(),
                },
            )?;
            Ok(format!(
                "Saved {} to {} and {}.",
                spec.description,
                spec.env_vars.join(", "),
                auth_store_path().display(),
            ))
        }
    }
}

async fn remove_target(raw_target: &str) -> anyhow::Result<String> {
    match resolve_target(raw_target)? {
        AuthTarget::Copilot => {
            Ok("GitHub Copilot authentication has been removed per ADR-003.".to_string())
        }
        AuthTarget::Mcp(name) => {
            remove_mcp_token(&name);
            Ok(format!("Removed bearer token for MCP server '{name}'."))
        }
        AuthTarget::NousPortal => {
            Ok("OAuth-based authentication has been removed per ADR-003.".to_string())
        }
        AuthTarget::OauthRemoved => {
            Ok("OAuth-based authentication has been removed per ADR-003. No credentials to remove.".to_string())
        }
        AuthTarget::Provider(spec) => {
            for env_var in spec.env_vars {
                gateway_setup::remove_env_key(env_var).with_context(|| {
                    format!(
                        "failed to remove {env_var} from {}",
                        gateway_setup::env_file_path().display()
                    )
                })?;
            }
            remove_provider_auth_state(spec.canonical)?;
            Ok(format!(
                "Removed {} from {} and {}.",
                spec.description,
                spec.env_vars.join(", "),
                auth_store_path().display(),
            ))
        }
    }
}

async fn reset_target(raw_target: Option<&str>) -> anyhow::Result<String> {
    if let Some(target) = raw_target {
        remove_target(target).await
    } else {
        let _ = reset_all_oauth();
        Ok("Reset all auth targets.".to_string())
    }
}

fn reset_all_oauth() -> anyhow::Result<()> {
    Ok(())
}

async fn status_target(raw_target: Option<&str>) -> anyhow::Result<String> {
    if let Some(target) = raw_target {
        match resolve_target(target)? {
            AuthTarget::Copilot => Ok("GitHub Copilot authentication has been removed per ADR-003.".to_string()),
            AuthTarget::Mcp(name) => mcp_support::render_mcp_auth_guide(&name),
            AuthTarget::NousPortal => Ok("OAuth-based authentication has been removed per ADR-003.".to_string()),
            AuthTarget::OauthRemoved => Ok("OAuth-based authentication has been removed per ADR-003.".to_string()),
            AuthTarget::Provider(spec) => show_provider_status(spec),
        }
    } else {
        list_targets()
    }
}

fn list_targets() -> anyhow::Result<String> {
    let mut out = String::new();
    writeln!(out, "Auth targets (use `lingshu auth add <target> --token <secret>`)")?;
    writeln!(out, "=============================================================")?;
    writeln!(out)?;

    writeln!(out, "Provider auth targets:")?;
    for spec in PROVIDER_AUTH_SPECS {
        let env_set = spec.env_vars.iter().any(|v| env_var_is_set(v));
        let aliases = if spec.aliases.is_empty() {
            String::new()
        } else {
            format!(" (aliases: {})", spec.aliases.join(", "))
        };
        writeln!(
            out,
            "  {}{} ({}) [{}]",
            spec.canonical,
            aliases,
            spec.description,
            yes_no(env_set)
        )?;
    }

    writeln!(out)?;
    writeln!(out, "MCP servers (use `lingshu auth add mcp/<name> --token <secret>`)")?;
    let config = AppConfig::load()?;
    for name in config.mcp_servers.keys() {
        let has_token = read_mcp_token_status(name).is_some();
        writeln!(out, "  mcp/{} [{}]", name, yes_no(has_token))?;
    }

    writeln!(out)?;
    writeln!(out, "Note: OAuth-based authentication (claude-pro, chatgpt-pro, nous) has been removed per ADR-003.")?;
    writeln!(out, "      Use environment variables for API keys instead (e.g., OPENAI_API_KEY, ANTHROPIC_API_KEY).")?;

    Ok(out.trim_end().to_string())
}

fn show_provider_status(spec: &ProviderAuthSpec) -> anyhow::Result<String> {
    let mut out = String::new();
    let aliases = if spec.aliases.is_empty() {
        String::new()
    } else {
        format!(" (aliases: {})", spec.aliases.join(", "))
    };
    writeln!(out, "{}{} ({})", spec.canonical, aliases, spec.description)?;
    writeln!(out)?;
    writeln!(out, "env-vars:   {}", spec.env_vars.join(", "))?;
    writeln!(out, "configured: {}", yes_no(spec.env_vars.iter().any(|v| env_var_is_set(v))))?;
    writeln!(out)?;
    writeln!(out, "add: lingshu auth add {} --token <secret>", spec.canonical)?;
    if !spec.aliases.is_empty() {
        for alias in spec.aliases {
            writeln!(out, "     lingshu auth add {} --token <secret>", alias)?;
        }
    }
    Ok(out.trim_end().to_string())
}

pub async fn logout_target(raw_target: Option<&str>) -> anyhow::Result<()> {
    let report = logout_target_capture(raw_target).await?;
    if !report.trim().is_empty() {
        println!("{}", report);
    }
    Ok(())
}

pub async fn logout_target_capture(raw_target: Option<&str>) -> anyhow::Result<String> {
    if let Some(target) = raw_target {
        remove_target(target).await
    } else {
        reset_all_oauth()?;
        Ok("Logged out from all auth targets.".to_string())
    }
}

pub fn command_from_slash_args(args: &str) -> Result<AuthCommand, String> {
    let parts = crate::mcp_support::parse_inline_command_tokens(args.trim())?;
    if parts.is_empty() {
        return Ok(AuthCommand::List);
    }

    let first = parts[0].as_str();
    match first {
        "list" => Ok(AuthCommand::List),
        "status" => {
            let target = parts.get(1).cloned();
            Ok(AuthCommand::Status { target })
        }
        "add" => {
            let target = parts.get(1).ok_or_else(|| "missing target for auth add".to_string())?;
            let token = parse_named_token_arg(&parts[2..], "token")?;
            Ok(AuthCommand::Add {
                target: target.clone(),
                token,
                no_browser: false,
                manual_paste: false,
                loopback: false,
                oauth_code: None,
            })
        }
        "remove" => {
            let target = parts.get(1).ok_or_else(|| "missing target for auth remove".to_string())?;
            Ok(AuthCommand::Remove {
                target: target.clone(),
            })
        }
        "login" => {
            let target = parts.get(1).ok_or_else(|| "missing target for auth login".to_string())?;
            Ok(AuthCommand::Login {
                target: Some(target.clone()),
                no_browser: false,
                manual_paste: false,
                loopback: false,
                oauth_code: None,
            })
        }
        "reset" => {
            let target = parts.get(1).cloned();
            Ok(AuthCommand::Reset { target })
        }
        other => Err(format!("Unknown auth subcommand `{other}`. Try: list, status, add, remove, login, reset")),
    }
}

pub fn login_target_from_slash_args(args: &str) -> Result<String, String> {
    let parts = crate::mcp_support::parse_inline_command_tokens(args.trim())?;
    parts.first().cloned().ok_or_else(|| "missing target for /login".to_string())
}

pub fn logout_target_from_slash_args(args: &str) -> Result<Option<String>, String> {
    let parts = crate::mcp_support::parse_inline_command_tokens(args.trim())?;
    Ok(parts.first().cloned())
}

fn resolve_target(raw_target: &str) -> anyhow::Result<AuthTarget> {
    let target = raw_target.trim();
    if target.is_empty() {
        bail!("auth target cannot be empty");
    }
    if target.eq_ignore_ascii_case("copilot") {
        return Ok(AuthTarget::Copilot);
    }
    if matches!(target, "nous" | "nous-portal" | "nous_portal") {
        return Ok(AuthTarget::NousPortal);
    }
    if matches!(target, "xai-oauth" | "super-grok" | "super_grok") {
        return Ok(AuthTarget::OauthRemoved);
    }
    if matches!(target, "claude-pro" | "anthropic" | "claude" | "copilot-plus") {
        return Ok(AuthTarget::OauthRemoved);
    }
    if matches!(target, "openai-codex" | "chatgpt-pro" | "chatgpt") {
        return Ok(AuthTarget::OauthRemoved);
    }

    let config = AppConfig::load()?;
    if let Some(name) = target.strip_prefix("mcp/") {
        if config.mcp_servers.contains_key(name) {
            return Ok(AuthTarget::Mcp(name.to_string()));
        }
        bail!("unknown MCP server '{name}'");
    }

    if let Some(spec) = resolve_provider(target) {
        return Ok(AuthTarget::Provider(spec));
    }

    bail!(
        "unknown auth target '{target}' (expected `provider/<name>` or `mcp/<server>`)"
    )
}

fn resolve_provider(name: &str) -> Option<&'static ProviderAuthSpec> {
    PROVIDER_AUTH_SPECS.iter().find(|spec| {
        spec.canonical.eq_ignore_ascii_case(name)
            || spec
                .aliases
                .iter()
                .any(|alias| alias.eq_ignore_ascii_case(name))
    })
}

fn parse_named_token_arg(parts: &[String], key: &str) -> Result<Option<String>, String> {
    let mut idx = 0usize;
    let mut token = None;
    while idx < parts.len() {
        let current = &parts[idx];
        if current == &format!("--{key}") {
            let Some(value) = parts.get(idx + 1) else {
                return Err(format!("Missing value for --{key}"));
            };
            if token.replace(value.clone()).is_some() {
                return Err(format!("Duplicate --{key} option"));
            }
            idx += 2;
            continue;
        }
        if let Some(value) = current.strip_prefix(&format!("--{key}=")) {
            if token.replace(value.to_string()).is_some() {
                return Err(format!("Duplicate --{key} option"));
            }
            idx += 1;
            continue;
        }
        return Err(format!("Unexpected argument: {current}"));
    }
    Ok(token)
}

fn env_var_is_set(env_var: &str) -> bool {
    std::env::var(env_var)
        .ok()
        .is_some_and(|value| !value.trim().is_empty())
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

fn auth_store_path() -> PathBuf {
    lingshu_core::lingshu_home().join("auth.json")
}

fn write_provider_auth_state(canonical: &str, state: ProviderAuthState) -> anyhow::Result<()> {
    let path = auth_store_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut store: AuthStore = if path.exists() {
        serde_json::from_str(&std::fs::read_to_string(&path)?)?
    } else {
        AuthStore::default()
    };
    store.providers.insert(canonical.to_string(), state);
    std::fs::write(&path, serde_json::to_string(&store)?)?;
    Ok(())
}

fn remove_provider_auth_state(canonical: &str) -> anyhow::Result<()> {
    let path = auth_store_path();
    if !path.exists() {
        return Ok(());
    }
    let mut store: AuthStore = serde_json::from_str(&std::fs::read_to_string(&path)?)?;
    store.providers.remove(canonical);
    std::fs::write(&path, serde_json::to_string(&store)?)?;
    Ok(())
}

pub fn provider_disconnect_supported(_catalog_provider: &str) -> bool {
    false
}

pub fn disconnect_catalog_provider(_catalog_provider: &str) -> Result<String, String> {
    Err("OAuth-based authentication has been removed per ADR-003.".to_string())
}
