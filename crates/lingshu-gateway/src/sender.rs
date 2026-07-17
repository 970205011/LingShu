//! # GatewaySenderBridge — bridges delivery router to the GatewaySender trait
//!
//! WHY this bridge: `lingshu-tools` defines the `GatewaySender` trait so that
//! tools like `send_message` and the cron delivery system can dispatch outbound
//! messages without depending on `lingshu-gateway`. This module implements that
//! trait using the gateway's `DeliveryRouter`, keeping the dependency arrow
//! pointing in one direction (gateway depends on tools, not vice-versa).
//!
//! ```text
//!   tick_due_jobs (cron)
//!     └── GatewaySenderBridge (this module)
//!           └── DeliveryRouter
//!                 └── PlatformAdapter (Feishu/WeCom/DingTalk/...)
//! ```

use std::sync::Arc;

use async_trait::async_trait;
use lingshu_state::SessionDb;
use lingshu_tools::registry::GatewaySender;
use lingshu_types::Platform;

use crate::channel_directory::{load_directory, resolve_channel_name};
use crate::delivery::DeliveryRouter;
use crate::mirror::mirror_to_session;
use crate::platform::MessageMetadata;

// ─── GatewaySenderBridge ─────────────────────────────────────────────

/// Wraps an `Arc<DeliveryRouter>` and implements the `GatewaySender` trait.
///
/// Used by the cron scheduler to deliver job output to external platforms
/// without creating a circular crate dependency.
pub struct GatewaySenderBridge {
    router: Arc<DeliveryRouter>,
    state_db: Option<Arc<SessionDb>>,
}

impl GatewaySenderBridge {
    pub fn new(router: Arc<DeliveryRouter>, state_db: Option<Arc<SessionDb>>) -> Self {
        Self { router, state_db }
    }
}

#[async_trait]
impl GatewaySender for GatewaySenderBridge {
    /// Send a message to `recipient` (channel/user ID) on `platform`.
    async fn send_message(
        &self,
        platform: &str,
        recipient: &str,
        message: &str,
    ) -> Result<(), String> {
        let platform_name = platform.trim().to_ascii_lowercase();
        let p = parse_platform(platform)
            .ok_or_else(|| format!("GatewaySenderBridge: unknown platform '{platform}'"))?;
        let target = resolve_target(p, &platform_name, recipient)?;

        let metadata = MessageMetadata {
            channel_id: Some(target.channel_id.clone()),
            thread_id: target.thread_id.clone(),
            ..Default::default()
        };

        self.router
            .deliver(message, p, &metadata)
            .await
            .map_err(|e| e.to_string())?;

        if let Some(db) = &self.state_db {
            let _ = mirror_to_session(
                db,
                &platform_name,
                &target.channel_id,
                message,
                "gateway",
                target.thread_id.as_deref(),
            ).await;
        }

        Ok(())
    }

    /// List the platforms currently registered in the delivery router.
    async fn list_targets(&self) -> Result<Vec<String>, String> {
        let mut targets: Vec<String> = self
            .router
            .list_platforms()
            .into_iter()
            .map(|p| p.to_string())
            .collect();

        let directory = load_directory();
        for (platform, entries) in directory.platforms {
            for entry in entries {
                let label = if entry.name.is_empty() {
                    entry.id
                } else {
                    entry.name
                };
                targets.push(format!("{platform}:{label}"));
            }
        }

        targets.sort();
        targets.dedup();
        Ok(targets)
    }
}

// ─── Platform string parsing ─────────────────────────────────────────

/// Convert a lowercase platform name string to the typed `Platform` enum.
///
/// WHY separate function: `Platform` is defined in `lingshu-types` without
/// a `FromStr` impl to keep that crate minimal. We localise the mapping here
/// where it is used.
pub(crate) fn parse_platform(s: &str) -> Option<Platform> {
    match s.to_lowercase().as_str() {
        "feishu" => Some(Platform::Feishu),
        "wecom" => Some(Platform::Wecom),
        "email" => Some(Platform::Email),
        "dingtalk" => Some(Platform::DingTalk),
        "webhook" => Some(Platform::Webhook),
        "homeassistant" | "home_assistant" => Some(Platform::HomeAssistant),
        "api" | "api_server" => Some(Platform::Api),
        _ => None,
    }
}

pub(crate) fn resolve_target(
    platform: Platform,
    platform_name: &str,
    recipient: &str,
) -> Result<crate::platform::ResolvedTarget, String> {
    let trimmed = recipient.trim();
    if trimmed.is_empty() {
        let channel_id = resolve_home_channel(platform).ok_or_else(|| {
            format!(
                "No home channel configured for {platform_name}. Set {}_HOME_CHANNEL or pass an explicit recipient.",
                platform_name.to_ascii_uppercase()
            )
        })?;
        if let Some(target) = crate::platform::parse_numeric_thread_target(&channel_id) {
            return Ok(target);
        }
        return Ok(crate::platform::ResolvedTarget {
            channel_id,
            thread_id: None,
        });
    }

    if let Some(target) = crate::platform::parse_numeric_thread_target(trimmed) {
        return Ok(target);
    }

    if let Some(resolved) = resolve_channel_name(platform_name, trimmed) {
        if let Some(target) = crate::platform::parse_numeric_thread_target(&resolved) {
            return Ok(target);
        }
        return Ok(crate::platform::ResolvedTarget {
            channel_id: resolved,
            thread_id: None,
        });
    }

    if crate::platform::looks_like_named_target(trimmed) {
        return Err(format!(
            "Unknown {platform_name} target '{trimmed}'. Call send_message(action='list') first to see available targets."
        ));
    }

    Ok(crate::platform::ResolvedTarget {
        channel_id: trimmed.to_string(),
        thread_id: None,
    })
}

fn resolve_home_channel(platform: Platform) -> Option<String> {
    let config = lingshu_core::AppConfig::load().unwrap_or_default();
    lingshu_core::resolve_gateway_home_channel(&config.gateway, platform)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_platform_known() {
        assert_eq!(parse_platform("feishu"), Some(Platform::Feishu));
        assert_eq!(parse_platform("wecom"), Some(Platform::Wecom));
        assert_eq!(parse_platform("email"), Some(Platform::Email));
        assert_eq!(
            parse_platform("homeassistant"),
            Some(Platform::HomeAssistant)
        );
        assert_eq!(
            parse_platform("home_assistant"),
            Some(Platform::HomeAssistant)
        );
        assert_eq!(parse_platform("api"), Some(Platform::Api));
        assert_eq!(parse_platform("api_server"), Some(Platform::Api));
    }

    #[test]
    fn parse_platform_unknown() {
        assert_eq!(parse_platform("unknown_platform"), None);
        assert_eq!(parse_platform(""), None);
        assert_eq!(parse_platform("cron"), None); // Cron is not a delivery target
    }

    #[test]
    fn parse_numeric_thread_target_accepts_topic() {
        let target = crate::platform::parse_numeric_thread_target("-100123:17").expect("target");
        assert_eq!(target.channel_id, "-100123");
        assert_eq!(target.thread_id.as_deref(), Some("17"));
    }

    #[test]
    fn parse_name_like_target_is_not_treated_as_explicit() {
        assert!(crate::platform::parse_numeric_thread_target("#engineering").is_none());
        assert!(crate::platform::parse_numeric_thread_target("My Server/general").is_none());
    }

    #[test]
    fn resolve_target_uses_raw_ids_for_email() {
        let email = resolve_target(Platform::Email, "email", "alice@example.com").expect("email");
        assert_eq!(email.channel_id, "alice@example.com");
    }

    #[test]
    fn resolve_target_handles_wecom_format() {
        let wecom = resolve_target(Platform::Wecom, "wecom", "user:Alice").expect("wecom");
        assert_eq!(wecom.channel_id, "user:Alice");
    }
}
