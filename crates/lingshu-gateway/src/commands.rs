use std::collections::HashMap;
use std::sync::Arc;

use lingshu_command_catalog::{SlashSurface, slash_commands_for_surface};
use lingshu_core::{Agent, resolve_personality};
use lingshu_types::OriginChat;
use lingshu_llm::ModelCatalog;
use lingshu_tools::skills;

use crate::platform::IncomingMessage;
use crate::session::{SessionKey, SessionManager};

pub fn gateway_builtin_commands() -> Vec<(String, String)> {
    let mut commands = Vec::new();
    for command in slash_commands_for_surface(SlashSurface::Gateway) {
        commands.push((
            format!("/{}", command.name),
            command.description.to_string(),
        ));
        for alias in command.aliases {
            commands.push((format!("/{alias}"), format!("Alias for /{}", command.name)));
        }
    }
    commands.sort_by(|a, b| a.0.cmp(&b.0));
    commands
}

fn skills_scan_context(platform: Option<&str>) -> skills::SkillsScanContext {
    let config = lingshu_core::AppConfig::load().unwrap_or_default();
    skills::SkillsScanContext::from_config(
        &lingshu_core::lingshu_home(),
        &config.skills.external_dirs,
        &config.skills.disabled,
        &config.skills.platform_disabled,
        platform,
    )
    .with_interactive(false)
}

pub fn installed_skill_commands() -> Vec<(String, String)> {
    let ctx = skills_scan_context(None);
    let mut entries = Vec::new();
    for (slug, info) in skills::scan_skill_commands(&ctx) {
        entries.push((format!("/{slug}"), info.description));
    }
    for (slug, bundle) in skills::get_skill_bundles(&ctx) {
        entries.push((
            format!("/{slug}"),
            format!("Bundle: {}", bundle.description),
        ));
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    entries
}

pub fn enrich_text_for_skill_slash(
    text: &str,
    session_id: Option<&str>,
    platform: Option<&str>,
) -> String {
    if !text.trim_start().starts_with('/') {
        return text.to_string();
    }
    let ctx = skills_scan_context(platform);
    skills::enrich_message_for_skill_slash(&ctx, text, session_id)
}

pub fn gateway_commands_page(page: usize) -> String {
    const PAGE_SIZE: usize = 12;

    let mut entries = gateway_builtin_commands();
    entries.extend(installed_skill_commands());
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    let total_pages = entries.len().max(1).div_ceil(PAGE_SIZE);
    let page = page.clamp(1, total_pages);
    let start = (page - 1) * PAGE_SIZE;
    let end = (start + PAGE_SIZE).min(entries.len());

    let mut text = format!("Available commands page {page}/{total_pages}\n\n");
    for (name, description) in &entries[start..end] {
        text.push_str(&format!("{name:<18} {description}\n"));
    }
    if total_pages > 1 {
        text.push_str("\nUse /commands <page> to browse more.");
    }
    text
}

pub fn gateway_help_text() -> String {
    let mut text = String::from("*Available commands:*\n\n");
    for (name, description) in gateway_builtin_commands() {
        text.push_str(&format!("{name} - {description}\n"));
    }
    text.push_str(
        "\nAny other message is forwarded to the AI agent.\n\n\
         Tip: if you send a message while the agent is responding, it will be\n\
         queued and processed after the current response finishes. Use /stop\n\
         to cancel the current response and discard the queue.\n\n\
         When the agent asks for clarification, reply with plain text or a\n\
         choice number. When it asks for approval, reply `/approve`,\n\
         `/approve session`, `/approve always`, or `/deny`.",
    );
    text
}

pub fn handle_computer_command(msg: &IncomingMessage) -> String {
    let config = lingshu_core::AppConfig::load().unwrap_or_default();
    let status_cfg = lingshu_tools::ComputerUseStatusConfig {
        enabled: config.computer_use.enabled,
        keep_last_n_screenshots: config.computer_use.keep_last_n_screenshots,
        confirm_destructive: config.computer_use.confirm_destructive,
        cua_driver_cmd: config.computer_use.cua_driver_cmd.clone(),
    };
    let ctx = lingshu_tools::ComputerUseReportContext {
        active_model: String::new(),
        enabled_toolsets: config.tools.enabled_toolsets.clone().unwrap_or_default(),
        disabled_toolsets: config.tools.disabled_toolsets.clone().unwrap_or_default(),
        auxiliary_provider: config.auxiliary.provider.clone(),
        auxiliary_model: config.auxiliary.model.clone(),
        auxiliary_base_url: config.auxiliary.base_url.clone(),
        ..Default::default()
    };
    let sub = msg.get_command_args().trim().to_ascii_lowercase();
    let first = sub.split_whitespace().next().unwrap_or("");
    match first {
        "enable" | "on" | "disable" | "off" => {
            let enabled = matches!(first, "enable" | "on");
            let persist_result = lingshu_core::AppConfig::persist_computer_use_enabled(enabled);
            lingshu_tools::format_computer_enable_result(
                enabled,
                persist_result.is_ok(),
                persist_result
                    .err()
                    .as_ref()
                    .map(|e| e.to_string())
                    .as_deref(),
            )
        }
        "setup" => {
            let install = lingshu_tools::install_cua_driver(&status_cfg.cua_driver_cmd, false);
            let persist_result = lingshu_core::AppConfig::persist_computer_use_enabled(true);
            let open_notes = lingshu_tools::open_computer_use_settings();
            lingshu_tools::format_computer_setup_report(
                &status_cfg,
                &ctx,
                &install,
                Some(persist_result.is_ok()),
                &open_notes,
            )
        }
        other if lingshu_tools::parse_install_args(other).0 => {
            let upgrade = lingshu_tools::parse_install_args(other).1;
            let result = lingshu_tools::install_cua_driver(&status_cfg.cua_driver_cmd, upgrade);
            lingshu_tools::render_install_report(&result)
        }
        _ => lingshu_tools::format_computer_command(&sub, &status_cfg, &ctx),
    }
}

pub fn format_gateway_insights(
    snapshot: &lingshu_core::SessionSnapshot,
    historical: Option<&lingshu_state::InsightsReport>,
    handoffs: Option<&[lingshu_state::HandoffRecord]>,
) -> String {
    let cost = lingshu_llm::estimate_cost(
        &lingshu_llm::CanonicalUsage {
            input_tokens: snapshot.input_tokens,
            output_tokens: snapshot.output_tokens,
            cache_read_tokens: snapshot.cache_read_tokens,
            cache_write_tokens: snapshot.cache_write_tokens,
            reasoning_tokens: snapshot.reasoning_tokens,
        },
        &snapshot.model,
    );

    let mut text = String::from("Current chat session\n");
    text.push_str(&format!("• Model: {}\n", snapshot.model));
    text.push_str(&format!("• User turns: {}\n", snapshot.user_turn_count));
    text.push_str(&format!("• Messages: {}\n", snapshot.message_count));
    text.push_str(&format!("• API calls: {}\n", snapshot.api_call_count));
    text.push_str(&format!(
        "• Tokens: {}\n",
        snapshot.input_tokens
            + snapshot.output_tokens
            + snapshot.cache_read_tokens
            + snapshot.cache_write_tokens
            + snapshot.reasoning_tokens
    ));
    text.push_str(&format!(
        "• Estimated cost: ${:.4}\n",
        cost.amount_usd.unwrap_or(0.0)
    ));

    if let Some(records) = handoffs {
        text.push_str(&lingshu_core::format_model_transfer_insights_section(
            records,
        ));
    }

    if let Some(report) = historical {
        let ov = &report.overview;
        text.push_str(&format!("\nLast {} days\n", report.days));
        text.push_str(&format!("• Sessions: {}\n", ov.total_sessions));
        text.push_str(&format!("• Messages: {}\n", ov.total_messages));
        text.push_str(&format!("• Tool calls: {}\n", ov.total_tool_calls));
        text.push_str(&format!(
            "• Estimated cost: ${:.2}\n",
            ov.estimated_total_cost_usd
        ));
        if !report.models.is_empty() {
            text.push_str("\nTop models:\n");
            for model in report.models.iter().take(5) {
                text.push_str(&format!(
                    "• {}: {} sessions, ${:.2}\n",
                    model.model, model.sessions, model.estimated_cost_usd
                ));
            }
        }
        if !report.top_tools.is_empty() {
            text.push_str("\nTop tools:\n");
            for tool in report.top_tools.iter().take(5) {
                text.push_str(&format!("• {}: {}\n", tool.name, tool.count));
            }
        }
    }

    text
}

pub fn parse_approval_reply(text: &str) -> Option<lingshu_core::ApprovalChoice> {
    let normalized = text.trim().to_ascii_lowercase();
    match normalized.as_str() {
        "/approve" | "approve" | "allow" | "yes" | "y" => Some(lingshu_core::ApprovalChoice::Once),
        "/approve session" | "approve session" | "allow session" => {
            Some(lingshu_core::ApprovalChoice::Session)
        }
        "/approve always" | "approve always" | "allow always" => {
            Some(lingshu_core::ApprovalChoice::Always)
        }
        "/deny" | "deny" | "reject" | "no" | "n" => Some(lingshu_core::ApprovalChoice::Deny),
        _ => None,
    }
}

pub fn parse_clarify_answer(text: &str, choices: &[String]) -> String {
    let trimmed = text.trim();
    if let Ok(index) = trimmed.parse::<usize>()
        && (1..=choices.len()).contains(&index)
    {
        return choices[index - 1].clone();
    }
    trimmed.to_string()
}

pub async fn resolve_command_session_agent(
    base_agent: &Arc<Agent>,
    session_manager: &SessionManager,
    msg: &IncomingMessage,
    origin_chat_id: &str,
) -> Result<Arc<Agent>, String> {
    let session_lookup = SessionKey::new(
        msg.platform,
        &msg.user_id,
        msg.channel_id
            .as_deref()
            .or(msg.metadata.channel_id.as_deref()),
    );
    let session = session_manager
        .resolve(
            &session_lookup,
            base_agent,
            OriginChat::new(msg.platform.to_string(), origin_chat_id.to_string()),
        )
        .await
        .map_err(|error| error.to_string())?;
    let mut guard = session.write().await;
    guard.touch();
    Ok(guard.agent.clone())
}

pub async fn handle_model_command(
    agent: &Arc<Agent>,
    msg: &IncomingMessage,
) -> String {
    let target = msg.get_command_args().trim();
    if target.is_empty() || target.eq_ignore_ascii_case("status") {
        let current = agent.model().await;
        return format!(
            "Current model: {current}\nUsage: /model <provider>/<model>\n\
             Switches instantly (Hermes parity). Use /transfer-model for brief + window check."
        );
    }

    if target.split_once('/').is_none() {
        return format!("Invalid model target '{target}'. Use /model <provider>/<model>.");
    }

    lingshu_core::format_model_change_result(
        agent
            .switch_model_fast(target)
            .await
            .map(lingshu_core::ModelChangeOutcome::Fast),
    )
}

pub async fn handle_provider_command(agent: &Arc<Agent>) -> String {
    let current_model = agent.model().await;
    let current_provider = current_model.split('/').next().unwrap_or("unknown");
    let catalog = ModelCatalog::get();
    let providers = catalog
        .providers
        .keys()
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    format!("Current provider: {current_provider}\nAvailable providers: {providers}")
}

pub async fn handle_reasoning_command(agent: &Arc<Agent>, msg: &IncomingMessage) -> String {
    let level = msg.get_command_args().trim().to_ascii_lowercase();
    match level.as_str() {
        "" | "status" => {
            "Usage: /reasoning <low|medium|high|status>\nGateway mode supports effort selection; reasoning-visibility toggles remain TUI-only.".into()
        }
        "low" | "medium" | "high" => {
            agent.set_reasoning_effort(Some(level.clone())).await;
            format!("Reasoning effort set to {level} for this chat session.")
        }
        _ => "Unknown reasoning option. Use: low, medium, high, status".into(),
    }
}

pub async fn handle_personality_command(agent: &Arc<Agent>, msg: &IncomingMessage) -> String {
    let config = lingshu_core::AppConfig::load().unwrap_or_default();
    let name = msg.get_command_args().trim().to_ascii_lowercase();

    if name.is_empty() || name == "status" {
        let catalog = lingshu_core::personality_catalog(&config)
            .into_iter()
            .map(|(name, _)| name)
            .collect::<Vec<_>>()
            .join(", ");
        return format!("Usage: /personality <name|clear>\nAvailable presets: {catalog}");
    }

    if name == "clear" {
        let configured = resolve_personality(&config, &config.display.personality);
        agent.set_personality_addon(configured).await;
        return "Cleared the temporary personality overlay for this chat session.".into();
    }

    match resolve_personality(&config, &name) {
        Some(addon) => {
            agent.set_personality_addon(Some(addon)).await;
            format!("Personality switched to '{name}' for this chat session.")
        }
        None => {
            let catalog = lingshu_core::personality_catalog(&config)
                .into_iter()
                .map(|(name, _)| name)
                .collect::<Vec<_>>()
                .join(", ");
            format!("Unknown personality '{name}'. Available: {catalog}")
        }
    }
}

pub async fn handle_resume_command(agent: &Arc<Agent>, msg: &IncomingMessage) -> String {
    let query = msg.get_command_args().trim();
    if query.is_empty() {
        return "Usage: /resume <session-id-or-title>".into();
    }

    let Some(db) = agent.state_db_handle() else {
        return "Session database is not configured.".into();
    };

    match db.resolve_session(query).await {
        Ok(Some(id)) => match agent.restore_session(&id).await {
            Ok(count) => format!("Resumed session {} ({} message(s) restored).", id, count),
            Err(error) => format!("Failed to restore session {}: {}", id, error),
        },
        Ok(None) => format!("No session found matching '{}'.", query),
        Err(error) => format!("Failed to resolve session '{}': {}", query, error),
    }
}

pub async fn handle_title_command(agent: &Arc<Agent>, msg: &IncomingMessage) -> String {
    let title = msg.get_command_args().trim();
    if title.is_empty() {
        return "Usage: /title <name>".into();
    }
    agent.set_session_title(title.to_string()).await;
    format!("Session title set to '{title}'.")
}

pub async fn handle_insights_command(
    agent: &Arc<Agent>,
    msg: &IncomingMessage,
) -> String {
    let days = msg
        .get_command_args()
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|days| *days > 0)
        .unwrap_or(30);
    let snapshot = agent.session_snapshot().await;
    let handoffs = match agent.state_db_handle() {
        Some(db) => {
            if let Some(sid) = snapshot.session_id.as_deref() {
                db.list_model_transfers(sid).await.ok()
            } else {
                None
            }
        }
        None => None,
    };
    let historical = match agent.state_db_handle() {
        Some(db) => db.query_insights(days).await.ok(),
        None => None,
    };
    format_gateway_insights(&snapshot, historical.as_ref(), handoffs.as_deref())
}

pub async fn handle_transfer_model_command(
    agent: &Arc<Agent>,
    msg: &IncomingMessage,
) -> String {
    let target = msg.get_command_args().trim();
    if target.is_empty() {
        return lingshu_core::MODEL_TRANSFER_USAGE.into();
    }
    lingshu_core::format_model_change_result(
        agent
            .perform_model_transfer(target, None)
            .await
            .map(lingshu_core::ModelChangeOutcome::Transfer),
    )
}

pub async fn handle_lsp_command(agent: &Arc<Agent>, msg: &IncomingMessage) -> String {
    let args = msg.get_command_args().trim().to_ascii_lowercase();
    let current = agent.lsp_config().await;
    match args.as_str() {
        "" | "status" => lingshu_core::AppConfig::lsp_status_summary(&current),
        "on" | "enable" => {
            agent.set_lsp_enabled(true).await;
            match lingshu_core::AppConfig::persist_lsp_enabled(true) {
                Ok(()) => {
                    "LSP enabled. Post-write diagnostics active on write_file, patch, and apply_patch.".into()
                }
                Err(err) => format!(
                    "LSP enabled for this session, but config save failed: {err}"
                ),
            }
        }
        "off" | "disable" => {
            agent.set_lsp_enabled(false).await;
            match lingshu_core::AppConfig::persist_lsp_enabled(false) {
                Ok(()) => {
                    "LSP disabled. File mutations will not attach post-write diagnostics.".into()
                }
                Err(err) => format!(
                    "LSP disabled for this session, but config save failed: {err}"
                ),
            }
        }
        "toggle" => {
            let next = !current.enabled;
            agent.set_lsp_enabled(next).await;
            match lingshu_core::AppConfig::persist_lsp_enabled(next) {
                Ok(()) => format!(
                    "LSP {}. Post-write diagnostics are {}.",
                    if next { "enabled" } else { "disabled" },
                    if next { "on" } else { "off" }
                ),
                Err(err) => format!(
                    "LSP toggled for this session, but config save failed: {err}"
                ),
            }
        }
        _ => "Usage: /lsp [on|off|status|toggle]\n\
             Controls LSP and post-write diagnostics on file mutations."
            .into(),
    }
}

pub fn persist_skills_write_approval(enabled: bool) -> Result<(), String> {
    lingshu_core::AppConfig::persist_skills_write_approval(enabled).map_err(|e| e.to_string())
}

pub fn persist_memory_write_approval(enabled: bool) -> Result<(), String> {
    lingshu_core::AppConfig::persist_memory_write_approval(enabled).map_err(|e| e.to_string())
}

pub fn persist_approvals_mode(mode: lingshu_security::approval::ApprovalMode) -> Result<(), String> {
    lingshu_core::AppConfig::persist_approvals_mode(mode).map_err(|e| e.to_string())
}

pub fn persist_skills_inline_shell(enabled: bool) -> Result<(), String> {
    lingshu_core::AppConfig::persist_skills_inline_shell(enabled).map_err(|e| e.to_string())
}