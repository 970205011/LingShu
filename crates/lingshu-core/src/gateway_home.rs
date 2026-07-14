//! Gateway home-channel resolution — single source for handoff, send_message, /sethome.
//!
//! Config YAML values take precedence; env vars are the fallback (useful for
//! containers and platforms without dedicated config structs yet).

use std::str::FromStr;

use lingshu_types::Platform;

use crate::config::GatewayConfig;

fn non_empty(value: Option<String>) -> Option<String> {
    value.and_then(|v| {
        let trimmed = v.trim().to_string();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}

/// Resolve the configured home channel for proactive delivery / session handoff.
pub fn resolve_gateway_home_channel(gateway: &GatewayConfig, platform: Platform) -> Option<String> {
    home_channel_from_config(gateway, platform).or_else(|| home_channel_from_env(platform))
}

fn home_channel_from_config(gateway: &GatewayConfig, platform: Platform) -> Option<String> {
    non_empty(gateway.home_channels.get(&platform.to_string()).cloned())
}

fn home_channel_from_env(platform: Platform) -> Option<String> {
    let key = format!("{}_HOME_CHANNEL", platform.to_string().to_ascii_uppercase());
    non_empty(std::env::var(key).ok())
}

/// Platforms that support `/handoff` from CLI.
/// Uses Platform::from_str to support all platforms without hardcoding.
pub fn handoff_platform_from_name(name: &str) -> Option<Platform> {
    Platform::from_str(name).ok()
}

/// Human-readable list for CLI errors.
pub const HANDOFF_PLATFORM_HINT: &str = "dingtalk, feishu, wecom, weixin, email, webhook, homeassistant, api_server";

impl GatewayConfig {
    /// Persist a home channel for a named gateway platform (`/sethome`).
    pub fn set_home_channel(
        &mut self,
        platform: &str,
        channel: Option<String>,
    ) -> Result<(), String> {
        let platform_lower = platform.trim().to_ascii_lowercase();

        let channel = non_empty(channel);
        if let Some(channel) = channel {
            self.home_channels.insert(platform_lower, channel);
        } else {
            self.home_channels.remove(platform_lower.as_str());
        }
        Ok(())
    }

    /// List platform names that are enabled and accept `/sethome`.
    pub fn home_channel_platforms(&self) -> Vec<&'static str> {
        let mut platforms = Vec::new();
        for name in [
            "dingtalk", "feishu", "wecom", "weixin", "email", "webhook", "homeassistant", "api_server"
        ] {
            if self.platform_enabled(name) {
                platforms.push(name);
            }
        }
        platforms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_home_channel_via_hashmap() {
        let mut gateway = GatewayConfig::default();
        gateway.home_channels.insert("dingtalk".into(), "chat-1".into());
        assert_eq!(
            resolve_gateway_home_channel(&gateway, Platform::DingTalk).as_deref(),
            Some("chat-1")
        );
    }

    #[test]
    fn set_home_channel_generic() {
        let mut gateway = GatewayConfig::default();
        gateway
            .set_home_channel("dingtalk", Some("room-id".into()))
            .expect("set");
        assert_eq!(
            gateway.home_channels.get("dingtalk"),
            Some(&"room-id".to_string())
        );
    }

    #[test]
    fn handoff_platform_from_name_generic() {
        assert_eq!(handoff_platform_from_name("dingtalk"), Some(Platform::DingTalk));
        assert_eq!(handoff_platform_from_name("feishu"), Some(Platform::Feishu));
        assert_eq!(handoff_platform_from_name("wecom"), Some(Platform::Wecom));
        assert_eq!(handoff_platform_from_name("weixin"), Some(Platform::Weixin));
        assert_eq!(handoff_platform_from_name("email"), Some(Platform::Email));
        assert_eq!(handoff_platform_from_name("webhook"), Some(Platform::Webhook));
        assert_eq!(handoff_platform_from_name("api_server"), Some(Platform::Api));
        assert_eq!(handoff_platform_from_name("homeassistant"), Some(Platform::HomeAssistant));
    }
}
