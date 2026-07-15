use crate::gateway_catalog::{PlatformDiagnostic, PlatformState};
use lingshu_core::AppConfig;
use lingshu_gateway::platform::PlatformRegistry;
#[cfg(test)]
use lingshu_gateway::channel_directory::{ChannelDirectory, load_directory};

#[cfg(test)]
pub type PendingPairingSummary = (String, String, String, String, u64);
#[cfg(test)]
pub type ApprovedPairingSummary = (String, String, String);

pub fn render_gateway_home_channel_summary(config: &AppConfig) -> String {
    let mut lines = Vec::new();
    for (platform, channel) in &config.gateway.home_channels {
        if config.gateway.platform_enabled(platform) {
            lines.push(format!("  {platform:<9} {}", channel));
        }
    }

    if lines.is_empty() {
        "Gateway homes:\n  No supported home-channel platform is configured yet.\n  Set one with: /sethome <platform> <channel>".into()
    } else {
        format!(
            "Gateway homes:\n{}\n  Set with: /sethome <platform> <channel>  or /sethome <channel> when exactly one supported platform is enabled.",
            lines.join("\n")
        )
    }
}

#[cfg(test)]
pub fn render_gateway_platforms_panel(
    config: &AppConfig,
    diagnostics: &[PlatformDiagnostic],
    gateway_status: Option<&crate::gateway_cmd::GatewayStatus>,
    pending_pairings: &[PendingPairingSummary],
    approved_pairings: &[ApprovedPairingSummary],
) -> String {
    let directory = load_directory();
    let mut ready = Vec::new();
    let mut available = Vec::new();
    let mut attention = Vec::new();
    let mut dormant = Vec::new();

    for diagnostic in diagnostics {
        match diagnostic.state {
            PlatformState::Ready => ready.push(diagnostic),
            PlatformState::Available => available.push(diagnostic),
            PlatformState::Incomplete => attention.push(diagnostic),
            PlatformState::NotConfigured => dormant.push(diagnostic),
        }
    }

    let mut text = String::from("Gateway control\n");
    text.push_str(&format_gateway_runtime_summary(
        config,
        diagnostics,
        gateway_status,
    ));
    text.push_str("\n\n");
    text.push_str(&render_gateway_home_channel_summary(config));
    text.push_str("\n\n");
    text.push_str(&format_gateway_pairing_summary(
        pending_pairings,
        approved_pairings,
    ));

    append_gateway_platform_group(&mut text, "Ready now", &ready, &directory);
    append_gateway_platform_group(&mut text, "Needs attention", &attention, &directory);
    append_gateway_platform_group(&mut text, "Ready to enable", &available, &directory);
    append_gateway_platform_group(&mut text, "Not configured yet", &dormant, &directory);

    text.push_str("\n\nNext steps\n");
    if gateway_status.is_some_and(|status| status.running) {
        text.push_str("  lingshu gateway restart     apply config changes cleanly\n");
        text.push_str("  lingshu gateway stop        stop the background gateway\n");
    } else {
        text.push_str("  lingshu gateway start       launch the background gateway\n");
    }
    text.push_str("  lingshu gateway status      inspect runtime health and logs\n");
    text.push_str("  lingshu gateway configure   open the curated setup flow\n");
    text.push_str("  /sethome <platform> <channel>  route proactive messages where they belong");

    text
}

#[cfg(test)]
fn format_gateway_runtime_summary(
    config: &AppConfig,
    diagnostics: &[PlatformDiagnostic],
    gateway_status: Option<&crate::gateway_cmd::GatewayStatus>,
) -> String {
    let process = match gateway_status {
        Some(status) if status.running => match status.pid {
            Some(pid) => format!("running (pid {pid})"),
            None => "running".into(),
        },
        Some(status) if status.stale_pid => "stopped (stale pid cleaned)".into(),
        Some(_) => "stopped".into(),
        None => "unknown".into(),
    };
    let active_routes = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.active)
        .count();
    let attention_count = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.state == PlatformState::Incomplete)
        .count();
    let log_path = gateway_status
        .map(|status| status.log_path.display().to_string())
        .unwrap_or_else(|| {
            lingshu_core::lingshu_home()
                .join("logs")
                .join("gateway.log")
                .display()
                .to_string()
        });

    format!(
        "Runtime\n  Process: {process}\n  Bind: http://{}:{}\n  Active routes: {active_routes}\n  Needs attention: {attention_count}\n  Log: {log_path}",
        config.gateway.host, config.gateway.port
    )
}

#[cfg(test)]
fn format_gateway_pairing_summary(
    pending_pairings: &[PendingPairingSummary],
    approved_pairings: &[ApprovedPairingSummary],
) -> String {
    let mut text = format!(
        "Pairing\n  Pending DM approvals: {}\n  Approved identities: {}",
        pending_pairings.len(),
        approved_pairings.len()
    );

    if !pending_pairings.is_empty() {
        let mut pending = pending_pairings.to_vec();
        pending.sort_by_key(|entry| std::cmp::Reverse(entry.4));
        for (platform, code, user_id, user_name, age_minutes) in pending.into_iter().take(3) {
            let label = if user_name.trim().is_empty() {
                user_id
            } else {
                format!("{user_name} ({user_id})")
            };
            text.push_str(&format!(
                "\n  Pending: {platform}/{label}  code {code}  {age_minutes}m old"
            ));
        }
    }

    text
}

#[cfg(test)]
fn append_gateway_platform_group(
    text: &mut String,
    heading: &str,
    diagnostics: &[&PlatformDiagnostic],
    directory: &ChannelDirectory,
) {
    if diagnostics.is_empty() {
        return;
    }

    text.push_str(&format!("\n\n{heading}\n"));
    for diagnostic in diagnostics {
        text.push_str(&format!("{}\n", format_gateway_platform_line(diagnostic)));
        text.push_str(&format!(
            "    Delivery: {}\n",
            format_gateway_delivery_line(diagnostic.id)
        ));
        let discovered = discovered_target_count(directory, diagnostic.id);
        if discovered > 0 {
            text.push_str(&format!("    Targets: {discovered} known route(s)\n"));
        }
        if let Some(next_step) = gateway_platform_next_step(diagnostic) {
            text.push_str(&format!("    Next: {next_step}\n"));
        }
    }
    text.truncate(text.trim_end_matches('\n').len());
}

#[cfg(test)]
fn format_gateway_platform_line(diagnostic: &PlatformDiagnostic) -> String {
    let marker = match diagnostic.state {
        PlatformState::Ready => "✓",
        PlatformState::Available => "○",
        PlatformState::Incomplete => "!",
        PlatformState::NotConfigured => "·",
    };
    format!("  {marker} {:<12} {}", diagnostic.name, diagnostic.detail)
}

pub(crate) fn format_gateway_delivery_line(platform_id: &str) -> String {
    PlatformRegistry::delivery_line(platform_id)
}

#[cfg(test)]
fn discovered_target_count(directory: &ChannelDirectory, platform_id: &str) -> usize {
    directory
        .platforms
        .get(platform_id)
        .map(|entries| entries.len())
        .unwrap_or(0)
}

pub(crate) fn gateway_platform_next_step(diagnostic: &PlatformDiagnostic) -> Option<String> {
    match diagnostic.state {
        PlatformState::Incomplete => Some(match diagnostic.id {
            "api_server" => "Set `API_SERVER_ENABLED=true` to activate the API surface.".into(),
            _ if !diagnostic.missing_required.is_empty() => format!(
                "Set {} and rerun `lingshu gateway configure`.",
                diagnostic.missing_required.join(", ")
            ),
            _ => "Complete setup in `lingshu gateway configure`.".into(),
        }),
        PlatformState::Available => Some(
            "Enable it in config to make it live in the gateway.".into()
        ),
        PlatformState::NotConfigured => {
            Some("Wire credentials only if this surface matters.".into())
        }
        PlatformState::Ready => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gateway_catalog::collect_platform_diagnostics;

    fn init_descriptors() {
        lingshu_gateway::register_all_descriptors();
    }

    #[test]
    fn delivery_line_highlights_live_editing_platforms() {
        init_descriptors();
        assert!(format_gateway_delivery_line("feishu").contains("live edits"));
        assert!(format_gateway_delivery_line("email").contains("full-message delivery"));
        assert!(format_gateway_delivery_line("wecom").contains("final-message delivery"));
    }

    #[test]
    fn panel_includes_delivery_semantics() {
        init_descriptors();
        let mut config = AppConfig::default();
        config.gateway.enable_platform("feishu");
        let diagnostics = collect_platform_diagnostics(&config);
        let panel = render_gateway_platforms_panel(&config, &diagnostics, None, &[], &[]);
        assert!(panel.contains("Delivery:"));
        assert!(panel.contains("users, chats, threads"));
        assert!(panel.contains("8000 chars max"));
    }
}
