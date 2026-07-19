//! # gateway_setup — Interactive gateway configuration wizard
//!
//! Exceeds hermes-agent's gateway setup with:
//! - Per-platform guided configuration across all shipped channel adapters
//! - Secure .env file storage for secrets
//! - Shared completeness checks between setup and status
//! - Easy reconfiguration of individual platforms
//!
//! ```text
//! lingshu gateway configure              ← full interactive wizard
//! lingshu gateway configure feishu       ← configure Feishu only
//! lingshu gateway configure wecom        ← configure WeCom only
//! ```

use std::io::{self, IsTerminal, Read, Write};
use std::path::PathBuf;

use crossterm::{
    cursor,
    event::{
        self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode, KeyEventKind,
        KeyModifiers,
    },
    execute,
    terminal::{self, ClearType},
};
use dialoguer::{Confirm, Input, Password, Select, theme::ColorfulTheme};
use lingshu_core::ensure_lingshu_home;


use crate::cli_args::CliArgs;
use crate::gateway_catalog::{
    FieldKind, GatewayPlatformDef, PlatformState, SetupKind, all_platforms,
    collect_platform_diagnostics, find_platform,
};
use lingshu_i18n::I18n;
use lingshu_platform_registry::build_registry;

// ─── Public entry points ──────────────────────────────────────────────

/// Configure gateway platforms given an explicit config path.
///
/// Called from the setup wizard (setup.rs) so it can delegate to the full
/// gateway wizard without duplicating any logic (DRY). Saves the config
/// and prints a brief summary; skips the gateway-specific "next steps" so
/// the setup wizard can display its own completion screen.
pub async fn configure_for_path(
    config_path: &std::path::Path,
    platform: Option<&str>,
) -> anyhow::Result<()> {
    let mut config = if config_path.exists() {
        lingshu_core::AppConfig::load_from(config_path)?
    } else {
        lingshu_core::AppConfig::default()
    };

    let i18n = I18n::from_env();

    if let Some(p) = platform {
        let p_lower = p.to_ascii_lowercase();
        if find_platform(&p_lower).is_none() {
            let available: Vec<&str> = all_platforms().iter().map(|d| d.id).collect();
            anyhow::bail!("Unknown platform: {p}\nAvailable: {}", available.join(", "));
        }
        configure_single_platform(&p_lower, &mut config, &i18n).await?;
    } else {
        run_full_wizard(&mut config).await?;
    }

    config
        .save_to(config_path)
        .map_err(|e| anyhow::anyhow!("failed to save config: {e}"))?;

    println!();
    println!(
        "  {}",
        i18n.get("gateway.config_saved").replace("{path}", &config_path.display().to_string())
    );
    println!();
    println!("  {}", i18n.get("gateway.platform_status"));
    print_platform_status(&config, &i18n);

    Ok(())
}

pub async fn run(args: &CliArgs, platform: Option<&str>) -> anyhow::Result<()> {
    let config_path = resolve_config_path(args)?;
    let mut config = if config_path.exists() {
        lingshu_core::AppConfig::load_from(&config_path)?
    } else {
        lingshu_core::AppConfig::default()
    };

    let i18n = I18n::from_env();

    if let Some(p) = platform {
        let p_lower = p.to_ascii_lowercase();
        if find_platform(&p_lower).is_none() {
            let available: Vec<&str> = all_platforms().iter().map(|d| d.id).collect();
            anyhow::bail!("Unknown platform: {p}\nAvailable: {}", available.join(", "));
        }
        println!();
        println!("╔══════════════════════════════════════════════════════╗");
        println!(
            "║     {} — {}          ║",
            i18n.get("gateway.banner_title"),
            p_lower.to_ascii_uppercase()
        );
        println!("╚══════════════════════════════════════════════════════╝");
        println!();
        configure_single_platform(&p_lower, &mut config, &i18n).await?;
    } else {
        run_full_wizard(&mut config).await?;
    }

    config
        .save_to(&config_path)
        .map_err(|e| anyhow::anyhow!("failed to save config: {e}"))?;

    println!();
    println!(
        "{}",
        i18n.get("gateway.config_saved").replace("{path}", &config_path.display().to_string())
    );
    println!();
    println!("  {}", i18n.get("gateway.config_summary"));
    print_platform_status(&config, &i18n);
    println!();
    println!("  {}", i18n.get("gateway.next_steps"));
    if crate::gateway_cmd::snapshot()
        .map(|s| s.running)
        .unwrap_or(false)
    {
        println!("    {}", i18n.get("gateway.restart_gateway"));
    } else {
        println!("    {}", i18n.get("gateway.start_gateway"));
    }
    println!("    {}", i18n.get("gateway.status_gateway"));
    println!("    {}", i18n.get("gateway.configure_platform"));
    println!("    {}", i18n.get("gateway.doctor"));

    Ok(())
}

// ─── Full wizard ──────────────────────────────────────────────────────

async fn run_full_wizard(config: &mut lingshu_core::AppConfig) -> anyhow::Result<()> {
    let i18n = I18n::from_env();
    print_banner(i18n.get("gateway.banner_title"), i18n.get("gateway.banner_subtitle"));
    println!("{}", i18n.get("gateway.intro"));
    println!("{}", i18n.get("gateway.menu_tips"));
    println!();
    print_platform_status(config, &i18n);
    println!();

    let mode = prompt_select(
        i18n.get("gateway.configure_choice"),
        &[
            i18n.get("gateway.recommended_setup"),
            i18n.get("gateway.platforms_only"),
            i18n.get("gateway.bind_only"),
            i18n.get("gateway.review_only"),
        ],
        0,
    )?;

    match mode {
        0 => {
            configure_gateway_bind(config, &i18n)?;
            configure_platforms_menu(config, &i18n).await?;
        }
        1 => configure_platforms_menu(config, &i18n).await?,
        2 => configure_gateway_bind(config, &i18n)?,
        _ => {
            println!("  {}", i18n.get("gateway.no_changes"));
        }
    }

    Ok(())
}

fn configure_gateway_bind(config: &mut lingshu_core::AppConfig, i18n: &I18n) -> anyhow::Result<()> {
    println!();
    println!("  {}", i18n.get("gateway.network"));
    println!("  ───────");
    println!(
        "  {}",
        i18n.get("gateway.current_bind")
            .replace("{host}", &config.gateway.host)
            .replace("{port}", &config.gateway.port.to_string())
    );

    if !prompt_yes_no(i18n.get("gateway.update_bind"), false)? {
        println!("  {}", i18n.get("gateway.keeping_bind"));
        return Ok(());
    }

    let host = prompt_nonempty_with_default(i18n.get("gateway.host_prompt"), &config.gateway.host)?;
    let port = prompt_port_with_default(i18n.get("gateway.port_prompt"), config.gateway.port)?;
    config.gateway.host = host;
    config.gateway.port = port;

    println!(
        "  {}",
        i18n.get("gateway.bind_to")
            .replace("{host}", &config.gateway.host)
            .replace("{port}", &config.gateway.port.to_string())
    );
    Ok(())
}

async fn configure_platforms_menu(config: &mut lingshu_core::AppConfig, i18n: &I18n) -> anyhow::Result<()> {
    println!();
    println!("  {}", i18n.get("gateway.platforms_title"));
    println!("  ─────────");
    println!("  {}", i18n.get("gateway.platforms_hint"));

    loop {
        let diagnostics = collect_platform_diagnostics(config);
        let mut items: Vec<String> = diagnostics
            .iter()
            .map(|diagnostic| {
                let platform_key = format!("platforms.{}", diagnostic.id);
                let platform_name = if i18n.get(&platform_key) != platform_key.as_str() {
                    i18n.get(&platform_key).to_string()
                } else {
                    diagnostic.name.to_string()
                };
                let state_key = diagnostic.state.i18n_key();
                let state_label = if i18n.get(state_key) != state_key {
                    i18n.get(state_key).to_string()
                } else {
                    diagnostic.state.label().to_string()
                };
                format!(
                    "{:<10} {:<18} {}",
                    platform_name,
                    state_label,
                    diagnostic.description
                )
            })
            .collect();
        items.push(i18n.get("common.finish").to_string());

        let default_index = diagnostics
            .iter()
            .position(|diagnostic| diagnostic.state.include_by_default())
            .unwrap_or(0);

        let choice = prompt_select_strings(i18n.get("gateway.platform_list"), &items, default_index)?;
        if choice == diagnostics.len() {
            println!("  {}", i18n.get("gateway.finished_review"));
            return Ok(());
        }

        let diagnostic = &diagnostics[choice];
        let platform_key = format!("platforms.{}", diagnostic.id);
        let platform_name = if i18n.get(&platform_key) != platform_key.as_str() {
            i18n.get(&platform_key).to_string()
        } else {
            diagnostic.name.to_string()
        };
        println!();
        println!("  {}", platform_name);
        println!("  {}", "─".repeat(platform_name.len()));
        let state_key = diagnostic.state.i18n_key();
        let state_label = if i18n.get(state_key) != state_key {
            i18n.get(state_key).to_string()
        } else {
            diagnostic.state.label().to_string()
        };
        let detail = localize_platform_detail(&diagnostic.detail, i18n);
        println!(
            "  {}: {} ({})",
            i18n.get("gateway.platform_status"),
            state_label,
            detail
        );
        configure_single_platform(diagnostic.id, config, i18n).await?;

        if !prompt_yes_no(i18n.get("gateway.review_another"), true)? {
            println!("  {}", i18n.get("gateway.finished_review"));
            return Ok(());
        }
    }
}

// ─── Per-platform configuration ───────────────────────────────────────

async fn configure_single_platform(
    platform_id: &str,
    config: &mut lingshu_core::AppConfig,
    i18n: &I18n,
) -> anyhow::Result<()> {
    let def = find_platform(platform_id)
        .ok_or_else(|| anyhow::anyhow!("Unknown platform: {platform_id}"))?;

    match def.setup_kind {
        SetupKind::GenericEnv => configure_generic_env_platform(def, config, i18n).await,
        SetupKind::Webhook => configure_webhook(config, i18n),
    }
}

async fn configure_generic_env_platform(
    def: &GatewayPlatformDef,
    config: &mut lingshu_core::AppConfig,
    i18n: &I18n,
) -> anyhow::Result<()> {
    println!();
    let platform_name = i18n.get_platform(def.id);
    println!("  ◆ {} {}", platform_name, i18n.get("gateway.webhook_setup"));
    println!("  {}", "─".repeat(platform_name.len() + 7));
    for (index, _) in def.instructions.iter().enumerate() {
        let instruction_key = format!("platform_instructions.{}.{}", def.id, index);
        let step = i18n.get(&instruction_key);
        if step != instruction_key {
            println!("  {}. {}", index + 1, step);
        }
    }
    if !def.instructions.is_empty() {
        println!();
    }

    if config.gateway.platform_enabled(def.id)
        && prompt_yes_no(
            &i18n.get("gateway.disable_platform").replace("{platform}", &platform_name),
            false,
        )?
    {
        config.gateway.disable_platform(def.id);
        println!("  {}", i18n.get("gateway.platform_disabled").replace("{platform}", &platform_name));
        return Ok(());
    }

    if def.id == "feishu" {
        configure_feishu_with_mode(def, i18n).await?;
    } else {
        for field in def.env_fields.iter().filter(|field| field.required) {
            prompt_and_store_env_field(field, i18n)?;
        }
    }

    let optional_fields: Vec<_> = def
        .env_fields
        .iter()
        .filter(|field| !field.required)
        .collect();
    if !optional_fields.is_empty() && prompt_yes_no(i18n.get("gateway.review_optional"), false)? {
        for field in optional_fields {
            prompt_and_store_env_field(field, i18n)?;
        }
    }

    if prompt_yes_no(
        &i18n.get("gateway.enable_platform_now").replace("{platform}", def.name),
        !config.gateway.platform_disabled(def.id),
    )? {
        config.gateway.enable_platform(def.id);
    } else {
        config.gateway.disable_platform(def.id);
    }
    let diagnostic = crate::gateway_catalog::diagnose_platform(def, config);
    println!("  {}", i18n.get("gateway.platform_status_result").replace("{platform}", def.name).replace("{status}", &diagnostic.detail));

    if def.id == "feishu" {
        let webhook_port = std::env::var("FEISHU_WEBHOOK_PORT").ok().unwrap_or_else(|| "8765".to_string());
        println!();
        println!("  {}", i18n.get("feishu.callback_url_hint"));
        println!("{}", i18n.get("feishu.callback_url_format").replace("{port}", &webhook_port));
        println!("{}", i18n.get("feishu.enable_events_hint"));
    }

    Ok(())
}

fn configure_webhook(config: &mut lingshu_core::AppConfig, i18n: &I18n) -> anyhow::Result<()> {
    println!();
    println!("  ◆ {}", i18n.get("gateway.webhook_setup"));
    println!("  ───────────────");
    println!("  {}", i18n.get("gateway.webhook_hint"));
    println!(
        "  {}",
        i18n.get("gateway.webhook_endpoint")
            .replace("{host}", &config.gateway.host)
            .replace("{port}", &config.gateway.port.to_string())
    );

    let enable = prompt_yes_no(i18n.get("gateway.enable_webhook"), config.gateway.webhook_enabled)?;
    config.gateway.webhook_enabled = enable;
    if enable {
        println!("  {}", i18n.get("gateway.webhook_enabled"));
    } else {
        println!("  {}", i18n.get("gateway.webhook_disabled"));
    }
    Ok(())
}

async fn configure_feishu_with_mode(def: &GatewayPlatformDef, i18n: &I18n) -> anyhow::Result<()> {
    println!();
    println!("  {}", i18n.get("feishu.auto_registration"));
    println!("  {}", i18n.get("feishu.scan_qr_hint"));
    println!();

    let registry = build_registry();
    let registrar = registry.get("feishu");

    if let Some(registrar) = registrar {
        let result = registrar.register().await;

        match result {
            Ok(r) => {
                save_env_key("FEISHU_APP_ID", &r.app_id)?;
                save_env_key("FEISHU_APP_SECRET", &r.app_secret)?;
                println!();
                println!("  {}", i18n.get("feishu.registration_success"));
                println!("  {}", i18n.get("feishu.app_id_saved").replace("{id}", &r.app_id));
                
                if let Some(user) = r.user_info {
                    println!("  {}", i18n.get("feishu.user_info").replace("{open_id}", &user.open_id).replace("{brand}", &user.tenant_brand));
                }
            }
            Err(e) => {
                println!();
                println!("  {}", i18n.get("feishu.registration_failed").replace("{error}", &e.to_string()));
                println!("  {}", i18n.get("feishu.fallback_manual"));
                for field in def.env_fields.iter().filter(|field| field.required) {
                    prompt_and_store_env_field(field, i18n)?;
                }
            }
        }
    } else {
        for field in def.env_fields.iter().filter(|field| field.required) {
            prompt_and_store_env_field(field, i18n)?;
        }
    }

    Ok(())
}

fn prompt_and_store_env_field(field: &crate::gateway_catalog::EnvField, i18n: &I18n) -> anyhow::Result<()> {
    println!();
    println!("  {}", env_field_help(field, i18n));

    let current = std::env::var(field.key).ok();
    let prompt_label = env_field_prompt(field, i18n);
    let input = match field.kind {
        FieldKind::Secret => {
            let prompt_key = if current.is_some() {
                "env_field.prompt_with_current"
            } else {
                "env_field.prompt_without_current"
            };
            let prompt = format!("  {}", i18n.get(prompt_key).replace("{}", prompt_label));
            prompt_secret(&prompt, i18n)?
        }
        FieldKind::Port => {
            let prompt = format!("  {}", i18n.get("env_field.prompt_without_current").replace("{}", prompt_label));
            prompt_optional_port(&prompt, current.as_deref().or(field.default_value))?
        }
        FieldKind::Text => {
            let prompt = format!("  {}", i18n.get("env_field.prompt_without_current").replace("{}", prompt_label));
            prompt_optional_text(&prompt, current.as_deref().or(field.default_value))?
        }
    };
    let trimmed = input.trim();

    if trimmed == "-" {
        remove_env_key(field.key)?;
        println!("  {}", i18n.get("env_field.cleared").replace("{}", field.key));
        return Ok(());
    }
    if trimmed.is_empty() {
        return Ok(());
    }

    save_env_key(field.key, trimmed)?;
    println!("  {}", i18n.get("env_field.saved").replace("{}", field.key));
    Ok(())
}

/// 获取 EnvField 的 help 文本，优先从 i18n 查找，找不到则回退到字段默认值。
/// i18n key 格式：`env_field.<field.key.to_lowercase()>.help`
fn env_field_help<'a>(field: &'a crate::gateway_catalog::EnvField, i18n: &'a I18n) -> &'a str {
    let key = format!("env_field.{}.help", field.key.to_ascii_lowercase());
    i18n.get_or(&key, field.help)
}

/// 获取 EnvField 的 prompt 文本，优先从 i18n 查找，找不到则回退到字段默认值。
/// i18n key 格式：`env_field.<field.key.to_lowercase()>.prompt`
fn env_field_prompt<'a>(field: &'a crate::gateway_catalog::EnvField, i18n: &'a I18n) -> &'a str {
    let key = format!("env_field.{}.prompt", field.key.to_ascii_lowercase());
    i18n.get_or(&key, field.prompt)
}

fn prompt_optional_text(prompt: &str, default: Option<&str>) -> io::Result<String> {
    let theme = wizard_theme();
    let input = Input::<String>::with_theme(&theme).with_prompt(prompt);
    let input = if let Some(default) = default {
        input.default(default.to_string())
    } else {
        input
    };
    input
        .allow_empty(true)
        .interact_text()
        .map_err(dialoguer_to_io)
        .map(sanitize_terminal_input)
}

fn prompt_optional_port(prompt: &str, default: Option<&str>) -> io::Result<String> {
    let theme = wizard_theme();
    let input = Input::<String>::with_theme(&theme).with_prompt(prompt);
    let input = if let Some(default) = default {
        input.default(default.to_string())
    } else {
        input
    };
    input
        .allow_empty(true)
        .validate_with(|value: &String| -> Result<(), &str> {
            let normalized = sanitize_terminal_input(value.clone());
            let trimmed = normalized.trim();
            if trimmed.is_empty() || trimmed == "-" {
                return Ok(());
            }
            match trimmed.parse::<u16>() {
                Ok(0) => Err("Port must be between 1 and 65535"),
                Ok(_) => Ok(()),
                Err(_) => Err("Enter a valid TCP port"),
            }
        })
        .interact_text()
        .map_err(dialoguer_to_io)
        .map(sanitize_terminal_input)
}
// ─── Status display ───────────────────────────────────────────────────

fn print_platform_status(config: &lingshu_core::AppConfig, i18n: &I18n) {
    let diagnostics = collect_platform_diagnostics(config);
    let ready = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.state == PlatformState::Ready)
        .count();
    let available = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.state == PlatformState::Available)
        .count();
    let attention = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.state == PlatformState::Incomplete)
        .count();

    println!("  {}", i18n.get("gateway.platform_status"));
    println!("  ────────────────");

    for diagnostic in &diagnostics {
        let platform_key = format!("platforms.{}", diagnostic.id);
        let platform_name = if i18n.get(&platform_key) != platform_key.as_str() {
            i18n.get(&platform_key).to_string()
        } else {
            diagnostic.name.to_string()
        };
        let state_key = diagnostic.state.i18n_key();
        let state_label = if i18n.get(state_key) != state_key {
            i18n.get(state_key).to_string()
        } else {
            diagnostic.state.label().to_string()
        };
        let detail = localize_platform_detail(&diagnostic.detail, i18n);
        
        println!(
            "    {:<10} {:<18} {}",
            platform_name,
            state_label,
            detail
        );
    }

    println!();
    println!(
        "  {}",
        i18n.get("gateway.gateway_bind")
            .replace("{host}", &config.gateway.host)
            .replace("{port}", &config.gateway.port.to_string())
    );
    println!("  {}", i18n.get("gateway.summary")
        .replace("{ready}", &ready.to_string())
        .replace("{available}", &available.to_string())
        .replace("{attention}", &attention.to_string()));
}

fn localize_platform_detail(detail: &str, i18n: &I18n) -> String {
    if detail == "not configured yet" {
        return i18n.get("platform_detail.not_configured").to_string();
    }
    if detail == "disabled in config" {
        return i18n.get("platform_detail.disabled_in_config").to_string();
    }
    if let Some((_host_port, _)) = detail.split_once("listening on ") {
        let parts: Vec<&str> = detail.split_whitespace().collect();
        if parts.len() >= 4 {
            let host = parts[2];
            let port = parts[3];
            return i18n.get("platform_detail.listening_on")
                .replace("{host}", host)
                .replace("{port}", port);
        }
    }
    detail.to_string()
}

// ─── .env file management ─────────────────────────────────────────────

pub(crate) fn env_file_path() -> PathBuf {
    lingshu_core::lingshu_home().join(".env")
}

/// Save a key to ~/.lingshu/.env, creating or updating as needed.
pub(crate) fn save_env_key(env_var: &str, value: &str) -> anyhow::Result<()> {
    let env_path = env_file_path();
    let home = lingshu_core::lingshu_home();
    std::fs::create_dir_all(&home)?;

    let entry = format!("{env_var}={value}\n");

    if env_path.exists() {
        let mut existing = String::new();
        std::fs::File::open(&env_path)?.read_to_string(&mut existing)?;

        if existing.lines().any(|line| {
            line.strip_prefix(env_var)
                .is_some_and(|rest| rest.starts_with('='))
        }) {
            // Replace existing key
            let updated: String = existing
                .lines()
                .map(|line| {
                    if line
                        .strip_prefix(env_var)
                        .is_some_and(|rest| rest.starts_with('='))
                    {
                        format!("{env_var}={value}")
                    } else {
                        line.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            std::fs::write(&env_path, format!("{updated}\n"))?;
        } else {
            let mut f = std::fs::OpenOptions::new().append(true).open(&env_path)?;
            f.write_all(entry.as_bytes())?;
        }
    } else {
        std::fs::write(&env_path, entry)?;
    }

    // Also set in current process environment so subsequent checks work.
    // SAFETY: Lingshu CLI is single-threaded at setup time; no other
    // threads are reading the environment concurrently.
    unsafe { std::env::set_var(env_var, value) };

    Ok(())
}

pub(crate) fn remove_env_key(env_var: &str) -> anyhow::Result<()> {
    let env_path = env_file_path();
    if !env_path.exists() {
        unsafe { std::env::remove_var(env_var) };
        return Ok(());
    }

    let mut existing = String::new();
    std::fs::File::open(&env_path)?.read_to_string(&mut existing)?;
    let filtered = existing
        .lines()
        .filter(|line| {
            !line
                .strip_prefix(env_var)
                .is_some_and(|rest| rest.starts_with('='))
        })
        .collect::<Vec<_>>()
        .join("\n");
    if filtered.is_empty() {
        std::fs::remove_file(&env_path)?;
    } else {
        std::fs::write(&env_path, format!("{filtered}\n"))?;
    }

    unsafe { std::env::remove_var(env_var) };
    Ok(())
}

pub(crate) fn read_env_key(env_var: &str) -> Option<String> {
    if let Ok(value) = std::env::var(env_var) {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }

    let env_path = env_file_path();
    let content = std::fs::read_to_string(env_path).ok()?;
    content.lines().find_map(|line| {
        line.strip_prefix(env_var)
            .filter(|rest| rest.starts_with('='))
            .map(|rest| rest[1..].trim().to_string())
            .filter(|value| !value.is_empty())
    })
}

// ─── Interactive helpers ──────────────────────────────────────────────

fn resolve_config_path(args: &CliArgs) -> anyhow::Result<PathBuf> {
    match &args.config {
        Some(path) => Ok(PathBuf::from(path)),
        None => Ok(ensure_lingshu_home()?.join("config.yaml")),
    }
}

fn prompt_yes_no(question: &str, default: bool) -> io::Result<bool> {
    let theme = wizard_theme();
    Confirm::with_theme(&theme)
        .with_prompt(question)
        .default(default)
        .wait_for_newline(true)
        .interact()
        .map_err(dialoguer_to_io)
}

fn prompt_secret(prompt_str: &str, i18n: &I18n) -> io::Result<String> {
    println!("  {}", i18n.get("secret.hidden_input_hint"));

    loop {
        let secret = read_secret_once(prompt_str)?;
        let normalized = sanitize_terminal_input(secret);
        let trimmed = normalized.trim();

        if trimmed.is_empty() {
            println!("  {}", i18n.get("secret.no_new_secret"));
            return Ok(String::new());
        }
        if trimmed == "-" {
            println!("  {}", i18n.get("secret.marked_for_clearing"));
            return Ok(normalized);
        }

        let confirm_prompt = format!("  {}", i18n.get("secret.confirm_prompt"));
        let confirmation = read_secret_once(&confirm_prompt)?;
        let confirmation = sanitize_terminal_input(confirmation);
        if confirmation != normalized {
            println!("  {}", i18n.get("secret.confirmation_mismatch"));
            continue;
        }

        println!("  {}", i18n.get("secret.captured").replace("{}", &normalized.chars().count().to_string()));
        return Ok(normalized);
    }
}

fn prompt_select(prompt: &str, items: &[&str], default: usize) -> io::Result<usize> {
    let theme = wizard_theme();
    Select::with_theme(&theme)
        .with_prompt(prompt)
        .default(default)
        .items(items)
        .interact()
        .map_err(dialoguer_to_io)
}

fn prompt_select_strings(prompt: &str, items: &[String], default: usize) -> io::Result<usize> {
    let theme = wizard_theme();
    Select::with_theme(&theme)
        .with_prompt(prompt)
        .default(default)
        .items(items)
        .interact()
        .map_err(dialoguer_to_io)
}

fn prompt_nonempty_with_default(prompt: &str, default: &str) -> io::Result<String> {
    let theme = wizard_theme();
    Input::<String>::with_theme(&theme)
        .with_prompt(prompt)
        .default(default.to_string())
        .validate_with(|value: &String| -> Result<(), &str> {
            if sanitize_terminal_input(value.clone()).is_empty() {
                Err("Value cannot be empty")
            } else {
                Ok(())
            }
        })
        .interact_text()
        .map_err(dialoguer_to_io)
        .map(sanitize_terminal_input)
}

fn prompt_port_with_default(prompt: &str, default: u16) -> io::Result<u16> {
    let theme = wizard_theme();
    Input::<String>::with_theme(&theme)
        .with_prompt(prompt)
        .default(default.to_string())
        .validate_with(|value: &String| -> Result<(), &str> {
            match sanitize_terminal_input(value.clone()).parse::<u16>() {
                Ok(0) => Err("Port must be between 1 and 65535"),
                Ok(_) => Ok(()),
                Err(_) => Err("Enter a valid TCP port"),
            }
        })
        .interact_text()
        .map_err(dialoguer_to_io)
        .and_then(|value| {
            sanitize_terminal_input(value)
                .parse::<u16>()
                .map_err(|err| io::Error::new(io::ErrorKind::InvalidInput, err.to_string()))
        })
}

fn wizard_theme() -> ColorfulTheme {
    ColorfulTheme::default()
}

fn dialoguer_to_io(err: dialoguer::Error) -> io::Error {
    io::Error::other(err.to_string())
}

fn read_secret_once(prompt_str: &str) -> io::Result<String> {
    if !io::stderr().is_terminal() {
        let theme = wizard_theme();
        return Password::with_theme(&theme)
            .with_prompt(normalize_prompt(prompt_str))
            .allow_empty_password(true)
            .report(false)
            .interact()
            .map_err(dialoguer_to_io);
    }

    let prompt = normalize_prompt(prompt_str);
    let mut stderr = io::stderr();
    let _session = SecretInputSession::start(&mut stderr)?;
    let mut secret = String::new();
    render_secret_line(&mut stderr, &prompt, &secret)?;

    loop {
        match event::read().map_err(io::Error::other)? {
            Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                KeyCode::Enter => {
                    writeln!(stderr)?;
                    stderr.flush()?;
                    return Ok(secret);
                }
                KeyCode::Backspace => {
                    secret.pop();
                    render_secret_line(&mut stderr, &prompt, &secret)?;
                }
                KeyCode::Esc => {
                    writeln!(stderr)?;
                    stderr.flush()?;
                    return Ok(String::new());
                }
                KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    secret.clear();
                    render_secret_line(&mut stderr, &prompt, &secret)?;
                }
                KeyCode::Char('w') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    trim_last_secret_word(&mut secret);
                    render_secret_line(&mut stderr, &prompt, &secret)?;
                }
                KeyCode::Char(c)
                    if !key
                        .modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                {
                    secret.push(c);
                    render_secret_line(&mut stderr, &prompt, &secret)?;
                }
                _ => {}
            },
            Event::Paste(text) => {
                secret.push_str(&sanitize_pasted_secret_chunk(&text));
                render_secret_line(&mut stderr, &prompt, &secret)?;
            }
            _ => {}
        }
    }
}

fn render_secret_line(stderr: &mut io::Stderr, prompt: &str, secret: &str) -> io::Result<()> {
    execute!(
        stderr,
        cursor::MoveToColumn(0),
        terminal::Clear(ClearType::CurrentLine)
    )?;

    let preview = secret_preview(secret);
    if preview.is_empty() {
        write!(stderr, "? {prompt} › ")?;
    } else {
        write!(stderr, "? {prompt} › {preview}")?;
    }
    stderr.flush()
}

fn secret_preview(secret: &str) -> String {
    let count = secret.chars().count();
    if count == 0 {
        return String::new();
    }

    let shown = count.min(12);
    let mut mask = "•".repeat(shown);
    if count > shown {
        mask.push('…');
    }
    format!("{mask}  ({count} chars)")
}

fn sanitize_pasted_secret_chunk(text: &str) -> String {
    text.chars()
        .filter(|ch| *ch != '\r' && *ch != '\n')
        .collect()
}

fn trim_last_secret_word(secret: &mut String) {
    while secret.ends_with(' ') {
        secret.pop();
    }
    while secret.chars().last().is_some_and(|ch| !ch.is_whitespace()) {
        secret.pop();
    }
}

struct SecretInputSession;

impl SecretInputSession {
    fn start(stderr: &mut io::Stderr) -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        if let Err(error) = execute!(stderr, EnableBracketedPaste) {
            let _ = terminal::disable_raw_mode();
            return Err(error);
        }
        Ok(Self)
    }
}

impl Drop for SecretInputSession {
    fn drop(&mut self) {
        let mut stderr = io::stderr();
        let _ = execute!(stderr, DisableBracketedPaste);
        let _ = terminal::disable_raw_mode();
    }
}

fn normalize_prompt(prompt: &str) -> String {
    prompt.trim().trim_end_matches(':').trim().to_string()
}

fn sanitize_terminal_input(value: String) -> String {
    let collapsed = value.replace('\r', "");
    let trimmed = collapsed.trim();
    let unquoted = strip_wrapping_quotes(trimmed);
    unquoted.trim().to_string()
}

fn strip_wrapping_quotes(value: &str) -> &str {
    if value.len() >= 2 {
        let bytes = value.as_bytes();
        let first = bytes[0];
        let last = bytes[value.len() - 1];
        if first == last && matches!(first, b'"' | b'\'' | b'`') {
            return &value[1..value.len() - 1];
        }
    }
    value
}

/// Parse comma- or newline-separated user IDs, trimming whitespace and
/// stripping surrounding quotes. Deduplicates the result.
#[allow(dead_code)]
fn parse_csv_values(input: &str) -> Vec<String> {
    let mut values = Vec::new();
    for raw in input.split(',') {
        let candidate = sanitize_terminal_input(raw.to_string());
        if !candidate.is_empty() && !values.contains(&candidate) {
            values.push(candidate);
        }
    }
    values
}

fn print_banner(title: &str, subtitle: &str) {
    let content = format!("{title} — {subtitle}");
    let inner_width = content.len() + 2;
    let top = "═".repeat(inner_width);
    let padded = format!(" {content} ");
    println!();
    println!("╔{top}╗");
    println!("║{padded}║");
    println!("╚{top}╝");
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    #[serial_test::serial(lingshu_home_env)]
    fn save_env_key_updates_exact_match_only() {
        let _guard = crate::gateway_catalog::lock_test_env();
        let home = tempdir().expect("temp dir");
        unsafe {
            std::env::set_var("LINGSHU_HOME", home.path());
        }

        save_env_key("TEST_KEY_EXTRA", "keep").expect("save extra key");
        save_env_key("TEST_KEY", "first").expect("save key");
        save_env_key("TEST_KEY", "second").expect("update key");

        let content = std::fs::read_to_string(env_file_path()).expect("read env");
        assert!(content.contains("TEST_KEY=second"));
        assert!(content.contains("TEST_KEY_EXTRA=keep"));

        unsafe {
            std::env::remove_var("LINGSHU_HOME");
        }
    }

    #[test]
    #[serial_test::serial(lingshu_home_env)]
    fn remove_env_key_deletes_only_target_key() {
        let _guard = crate::gateway_catalog::lock_test_env();
        let home = tempdir().expect("temp dir");
        unsafe {
            std::env::set_var("LINGSHU_HOME", home.path());
        }

        save_env_key("REMOVE_ME", "gone").expect("save remove key");
        save_env_key("REMOVE_ME_TOO", "keep").expect("save keep key");
        remove_env_key("REMOVE_ME").expect("remove env key");

        let content = std::fs::read_to_string(env_file_path()).expect("read env");
        assert!(!content.contains("REMOVE_ME=gone"));
        assert!(content.contains("REMOVE_ME_TOO=keep"));

        unsafe {
            std::env::remove_var("LINGSHU_HOME");
        }
    }

    #[test]
    fn sanitize_terminal_input_trims_crlf_and_wrapping_quotes() {
        assert_eq!(
            sanitize_terminal_input(" \"token-value\"\r".to_string()),
            "token-value"
        );
        assert_eq!(sanitize_terminal_input("`abc123`".to_string()), "abc123");
        assert_eq!(
            sanitize_terminal_input("  keep-me  ".to_string()),
            "keep-me"
        );
    }

    #[test]
    fn parse_csv_values_deduplicates_and_normalizes_pasted_values() {
        assert_eq!(
            parse_csv_values("  \"alice\" , bob, alice,\r\n, 'carol' "),
            vec!["alice".to_string(), "bob".to_string(), "carol".to_string()]
        );
    }

    #[test]
    fn secret_preview_shows_mask_and_character_count() {
        assert_eq!(secret_preview(""), "");
        assert_eq!(secret_preview("abc"), "•••  (3 chars)");
        assert_eq!(
            secret_preview("123456789012345"),
            "••••••••••••…  (15 chars)"
        );
    }

    #[test]
    fn sanitize_pasted_secret_chunk_strips_newlines_only() {
        assert_eq!(
            sanitize_pasted_secret_chunk("line1\r\nline2\n"),
            "line1line2".to_string()
        );
    }

    #[test]
    fn trim_last_secret_word_removes_trailing_word_and_spaces() {
        let mut secret = "alpha beta".to_string();
        trim_last_secret_word(&mut secret);
        assert_eq!(secret, "alpha ");

        let mut single = "token".to_string();
        trim_last_secret_word(&mut single);
        assert_eq!(single, "");
    }
}
