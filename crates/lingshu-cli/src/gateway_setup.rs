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
use lingshu_core::config::ensure_lingshu_home;
use lingshu_gateway::auth::validate_user_id_format;

use crate::cli_args::CliArgs;
use crate::gateway_catalog::{
    FieldKind, GatewayPlatformDef, PlatformState, SetupKind, all_platforms,
    collect_platform_diagnostics, find_platform,
};

// ─── Public entry points ──────────────────────────────────────────────

/// Configure gateway platforms given an explicit config path.
///
/// Called from the setup wizard (setup.rs) so it can delegate to the full
/// gateway wizard without duplicating any logic (DRY). Saves the config
/// and prints a brief summary; skips the gateway-specific "next steps" so
/// the setup wizard can display its own completion screen.
pub fn configure_for_path(
    config_path: &std::path::Path,
    platform: Option<&str>,
) -> anyhow::Result<()> {
    let mut config = if config_path.exists() {
        lingshu_core::AppConfig::load_from(config_path)?
    } else {
        lingshu_core::AppConfig::default()
    };

    if let Some(p) = platform {
        let p_lower = p.to_ascii_lowercase();
        if find_platform(&p_lower).is_none() {
            let available: Vec<&str> = all_platforms().iter().map(|d| d.id).collect();
            anyhow::bail!("Unknown platform: {p}\nAvailable: {}", available.join(", "));
        }
        configure_single_platform(&p_lower, &mut config)?;
    } else {
        run_full_wizard(&mut config)?;
    }

    config
        .save_to(config_path)
        .map_err(|e| anyhow::anyhow!("failed to save config: {e}"))?;

    println!();
    println!(
        "  Gateway configuration saved to: {}",
        config_path.display()
    );
    println!();
    println!("  Platform status:");
    print_platform_status(&config);

    Ok(())
}

pub fn run(args: &CliArgs, platform: Option<&str>) -> anyhow::Result<()> {
    let config_path = resolve_config_path(args)?;
    let mut config = if config_path.exists() {
        lingshu_core::AppConfig::load_from(&config_path)?
    } else {
        lingshu_core::AppConfig::default()
    };

    if let Some(p) = platform {
        let p_lower = p.to_ascii_lowercase();
        if find_platform(&p_lower).is_none() {
            let available: Vec<&str> = all_platforms().iter().map(|d| d.id).collect();
            anyhow::bail!("Unknown platform: {p}\nAvailable: {}", available.join(", "));
        }
        println!();
        println!("╔══════════════════════════════════════════════════════╗");
        println!(
            "║     Lingshu Gateway — {} Configuration          ║",
            p_lower.to_ascii_uppercase()
        );
        println!("╚══════════════════════════════════════════════════════╝");
        println!();
        configure_single_platform(&p_lower, &mut config)?;
    } else {
        run_full_wizard(&mut config)?;
    }

    config
        .save_to(&config_path)
        .map_err(|e| anyhow::anyhow!("failed to save config: {e}"))?;

    println!();
    println!(
        "✅ Gateway configuration saved to: {}",
        config_path.display()
    );
    println!();
    println!("  Configuration summary:");
    print_platform_status(&config);
    println!();
    println!("  Next steps:");
    if crate::gateway_cmd::snapshot()
        .map(|s| s.running)
        .unwrap_or(false)
    {
        println!("    lingshu gateway restart         ← apply updates immediately");
    } else {
        println!("    lingshu gateway start           ← start the gateway");
    }
    println!("    lingshu gateway status           ← check gateway status");
    println!("    lingshu gateway configure <plat> ← reconfigure a platform");
    println!("    lingshu doctor                   ← verify configuration");

    Ok(())
}

// ─── Full wizard ──────────────────────────────────────────────────────

fn run_full_wizard(config: &mut lingshu_core::AppConfig) -> anyhow::Result<()> {
    print_banner("Lingshu Gateway", "Guided Configuration");
    println!(
        "Connect Lingshu to messaging platforms so you can chat with your AI agent from anywhere."
    );
    println!(
        "Use arrows to move, Enter to confirm, and Esc to cancel a menu. Pasted values are normalized automatically."
    );
    println!();
    print_platform_status(config);
    println!();

    let mode = prompt_select(
        "What do you want to configure?",
        &[
            "Recommended setup  — review bind address and select platforms",
            "Platforms only     — choose which platforms to review now",
            "Gateway bind only  — update host and port",
            "Review only        — keep current settings and exit",
        ],
        0,
    )?;

    match mode {
        0 => {
            configure_gateway_bind(config)?;
            configure_platforms_menu(config)?;
        }
        1 => configure_platforms_menu(config)?,
        2 => configure_gateway_bind(config)?,
        _ => {
            println!("  No changes requested. Current settings were left as-is.");
        }
    }

    Ok(())
}

fn configure_gateway_bind(config: &mut lingshu_core::AppConfig) -> anyhow::Result<()> {
    println!();
    println!("  Network");
    println!("  ───────");
    println!(
        "  Current bind: {}:{}",
        config.gateway.host, config.gateway.port
    );

    if !prompt_yes_no("Update the gateway host and port?", false)? {
        println!("  ✓ Keeping existing bind address");
        return Ok(());
    }

    let host = prompt_nonempty_with_default("Gateway host", &config.gateway.host)?;
    let port = prompt_port_with_default("Gateway port", config.gateway.port)?;
    config.gateway.host = host;
    config.gateway.port = port;

    println!(
        "  ✓ Gateway will bind to {}:{}",
        config.gateway.host, config.gateway.port
    );
    Ok(())
}

fn configure_platforms_menu(config: &mut lingshu_core::AppConfig) -> anyhow::Result<()> {
    println!();
    println!("  Platforms");
    println!("  ─────────");
    println!("  Press Enter to open the highlighted platform.");
    println!("  Choose Done when you are finished reviewing platforms.");

    loop {
        let diagnostics = collect_platform_diagnostics(config);
        let mut items: Vec<String> = diagnostics
            .iter()
            .map(|diagnostic| {
                format!(
                    "{:<10} {:<18} {}",
                    diagnostic.name,
                    diagnostic.state.label(),
                    diagnostic.description
                )
            })
            .collect();
        items.push("Done".to_string());

        let default_index = diagnostics
            .iter()
            .position(|diagnostic| diagnostic.state.include_by_default())
            .unwrap_or(0);
        let choice = prompt_select_strings("Platform to configure", &items, default_index)?;
        if choice == diagnostics.len() {
            println!("  Finished reviewing platforms.");
            return Ok(());
        }

        let diagnostic = &diagnostics[choice];
        println!();
        println!("  {}", diagnostic.name);
        println!("  {}", "─".repeat(diagnostic.name.len()));
        println!(
            "  Status: {} ({})",
            diagnostic.state.label(),
            diagnostic.detail
        );
        configure_single_platform(diagnostic.id, config)?;

        if !prompt_yes_no("  Review another platform?", true)? {
            println!("  Finished reviewing platforms.");
            return Ok(());
        }
    }
}

// ─── Per-platform configuration ───────────────────────────────────────

fn configure_single_platform(
    platform_id: &str,
    config: &mut lingshu_core::AppConfig,
) -> anyhow::Result<()> {
    let def = find_platform(platform_id)
        .ok_or_else(|| anyhow::anyhow!("Unknown platform: {platform_id}"))?;

    match def.setup_kind {
        SetupKind::GenericEnv => configure_generic_env_platform(def, config),
        SetupKind::Webhook => configure_webhook(config),
        _ => Ok(()),
    }
}

fn configure_generic_env_platform(
    def: &GatewayPlatformDef,
    config: &mut lingshu_core::AppConfig,
) -> anyhow::Result<()> {
    println!();
    println!("  ◆ {} Setup", def.name);
    println!("  {}", "─".repeat(def.name.len() + 7));
    for (index, step) in def.instructions.iter().enumerate() {
        println!("  {}. {}", index + 1, step);
    }
    if !def.instructions.is_empty() {
        println!();
    }

    if config.gateway.platform_enabled(def.id)
        && prompt_yes_no(
            &format!("  Disable {} and keep stored credentials?", def.name),
            false,
        )?
    {
        config.gateway.disable_platform(def.id);
        println!("  ✓ {} disabled", def.name);
        return Ok(());
    }

    for field in def.env_fields.iter().filter(|field| field.required) {
        prompt_and_store_env_field(field)?;
    }

    let optional_fields: Vec<_> = def
        .env_fields
        .iter()
        .filter(|field| !field.required)
        .collect();
    if !optional_fields.is_empty() && prompt_yes_no("  Review optional settings now?", false)? {
        for field in optional_fields {
            prompt_and_store_env_field(field)?;
        }
    }

    if prompt_yes_no(
        &format!("  Enable {} now?", def.name),
        !config.gateway.platform_disabled(def.id),
    )? {
        config.gateway.enable_platform(def.id);
    } else {
        config.gateway.disable_platform(def.id);
    }
    let diagnostic = crate::gateway_catalog::diagnose_platform(def, config);
    println!("  ✓ {} status: {}", def.name, diagnostic.detail);
    Ok(())
}

fn configure_webhook(config: &mut lingshu_core::AppConfig) -> anyhow::Result<()> {
    println!();
    println!("  ◆ Webhook Setup");
    println!("  ───────────────");
    println!("  Webhook traffic uses the main gateway bind address.");
    println!(
        "  Current endpoint base: http://{}:{}",
        config.gateway.host, config.gateway.port
    );

    let enable = prompt_yes_no("  Enable webhook adapter?", config.gateway.webhook_enabled)?;
    config.gateway.webhook_enabled = enable;
    if enable {
        println!("  ✓ Webhook enabled");
    } else {
        println!("  ✓ Webhook disabled");
    }
    Ok(())
}

fn prompt_and_store_env_field(field: &crate::gateway_catalog::EnvField) -> anyhow::Result<()> {
    println!();
    println!("  {}", field.help);

    let current = std::env::var(field.key).ok();
    let input = match field.kind {
        FieldKind::Secret => {
            let prompt = if current.is_some() {
                format!(
                    "  {} [configured] (enter keeps current, '-' clears)",
                    field.prompt
                )
            } else {
                format!("  {} (enter keeps current, '-' clears)", field.prompt)
            };
            prompt_secret(&prompt)?
        }
        FieldKind::Port => {
            let prompt = format!("  {} (enter keeps current, '-' clears)", field.prompt);
            prompt_optional_port(&prompt, current.as_deref().or(field.default_value))?
        }
        FieldKind::Text => {
            let prompt = format!("  {} (enter keeps current, '-' clears)", field.prompt);
            prompt_optional_text(&prompt, current.as_deref().or(field.default_value))?
        }
    };
    let trimmed = input.trim();

    if trimmed == "-" {
        remove_env_key(field.key)?;
        println!("  ✓ {} cleared", field.key);
        return Ok(());
    }
    if trimmed.is_empty() {
        return Ok(());
    }

    save_env_key(field.key, trimmed)?;
    println!("  ✓ {} saved", field.key);
    Ok(())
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

fn print_platform_status(config: &lingshu_core::AppConfig) {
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

    println!("  Platform Status:");
    println!("  ────────────────");

    for diagnostic in &diagnostics {
        println!(
            "    {:<10} {:<18} {}",
            diagnostic.name,
            diagnostic.state.label(),
            diagnostic.detail
        );
    }

    println!();
    println!(
        "  Gateway bind: {}:{}",
        config.gateway.host, config.gateway.port
    );
    println!("  Summary: {ready} enabled, {available} ready to enable, {attention} need attention");
}

// ─── .env file management ─────────────────────────────────────────────

pub(crate) fn env_file_path() -> PathBuf {
    lingshu_core::config::lingshu_home().join(".env")
}

/// Save a key to ~/.lingshu/.env, creating or updating as needed.
pub(crate) fn save_env_key(env_var: &str, value: &str) -> anyhow::Result<()> {
    let env_path = env_file_path();
    let home = lingshu_core::config::lingshu_home();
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

fn prompt_line(prompt_str: &str) -> io::Result<String> {
    let theme = wizard_theme();
    Input::<String>::with_theme(&theme)
        .with_prompt(normalize_prompt(prompt_str))
        .allow_empty(true)
        .interact_text()
        .map_err(dialoguer_to_io)
        .map(sanitize_terminal_input)
}

/// Interactive allowlist editor: display current entries numbered, then offer
/// Add / Remove-by-number / Clear-all / Done actions in a loop.
///
/// Returns the updated list.  Any entry that fails `validate_user_id_format`
/// is accepted with a warning so users can still configure non-standard IDs.
///
/// `platform_id` must be the canonical lowercase platform name (e.g. "telegram").
fn edit_allowed_users(platform_id: &str, current: &[String]) -> io::Result<Vec<String>> {
    const MENU_ADD: usize = 0;
    const MENU_REMOVE: usize = 1;
    const MENU_CLEAR: usize = 2;
    const MENU_DONE: usize = 3;

    let mut users: Vec<String> = current.to_vec();

    loop {
        println!();
        if users.is_empty() {
            println!("    (no allowed users configured — new DMs will be denied by default)");
        } else {
            println!("    Allowed users:");
            for (idx, u) in users.iter().enumerate() {
                println!("      {}. {}", idx + 1, u);
            }
        }
        println!();

        let items = [
            "Add a user ID",
            "Remove a user by number",
            "Clear the entire list",
            "Done — keep current list",
        ];
        match prompt_select("Allowlist action", &items, MENU_DONE)? {
            MENU_ADD => {
                let raw = prompt_line("    User ID to add: ")?;
                let id = raw.trim().to_string();
                if id.is_empty() {
                    println!("    ↺ No change (empty input)");
                    continue;
                }
                if let Some(warn) = validate_user_id_format(platform_id, &id) {
                    println!("    ⚠ {warn}");
                    if !prompt_yes_no("    Add anyway?", false)? {
                        continue;
                    }
                }
                if users.contains(&id) {
                    println!("    ↺ Already in the list: {id}");
                } else {
                    users.push(id.clone());
                    println!("    ✓ Added: {id}");
                }
            }
            MENU_REMOVE => {
                if users.is_empty() {
                    println!("    ↺ Nothing to remove");
                    continue;
                }
                let raw = prompt_line("    Enter number to remove (e.g. 1): ")?;
                match raw.trim().parse::<usize>() {
                    Ok(n) if n >= 1 && n <= users.len() => {
                        let removed = users.remove(n - 1);
                        println!("    ✓ Removed: {removed}");
                    }
                    _ => println!(
                        "    ✗ Invalid number; enter a value between 1 and {}",
                        users.len()
                    ),
                }
            }
            MENU_CLEAR => {
                if users.is_empty() {
                    println!("    ↺ List is already empty");
                } else if prompt_yes_no("    Clear all allowed users?", false)? {
                    users.clear();
                    println!("    ✓ List cleared");
                }
            }
            _ => break, // MENU_DONE or any unrecognised index
        }
    }

    Ok(users)
}

fn prompt_secret(prompt_str: &str) -> io::Result<String> {
    println!(
        "  Hidden input. Characters appear as bullets. Paste works. Enter submits. Backspace edits. Ctrl+U clears."
    );

    loop {
        let secret = read_secret_once(prompt_str)?;
        let normalized = sanitize_terminal_input(secret);
        let trimmed = normalized.trim();

        if trimmed.is_empty() {
            println!("  ↺ No new secret entered");
            return Ok(String::new());
        }
        if trimmed == "-" {
            println!("  ✓ Secret marked for clearing");
            return Ok(normalized);
        }

        let confirmation = read_secret_once("  Confirm secret")?;
        let confirmation = sanitize_terminal_input(confirmation);
        if confirmation != normalized {
            println!("  ✗ Secret confirmation did not match. Nothing was changed.");
            continue;
        }

        println!("  ✓ Secret captured ({} chars)", normalized.chars().count());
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
