//! API modes, platform identifiers, and constants.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const DEFAULT_MODEL: &str = "openai/gpt-4o-mini";
pub const OPENROUTER_BASE_URL: &str = "https://openrouter.ai/api/v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApiMode {
    ChatCompletions,
}

impl ApiMode {
    pub fn detect(_base_url: &str, _model: &str) -> Self {
        ApiMode::ChatCompletions
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    #[default]
    Cli,
    Feishu,
    Wecom,
    Email,
    DingTalk,
    Webhook,
    Api,
    HomeAssistant,
    Acp,
    Weixin,
    Cron,
}

impl std::fmt::Display for Platform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Platform::Cli => "cli",
            Platform::Feishu => "feishu",
            Platform::Wecom => "wecom",
            Platform::Email => "email",
            Platform::DingTalk => "dingtalk",
            Platform::Webhook => "webhook",
            Platform::Api => "api",
            Platform::HomeAssistant => "homeassistant",
            Platform::Acp => "acp",
            Platform::Weixin => "weixin",
            Platform::Cron => "cron",
        };
        write!(f, "{s}")
    }
}

impl std::str::FromStr for Platform {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "cli" => Ok(Platform::Cli),
            "feishu" => Ok(Platform::Feishu),
            "wecom" => Ok(Platform::Wecom),
            "email" => Ok(Platform::Email),
            "dingtalk" => Ok(Platform::DingTalk),
            "webhook" => Ok(Platform::Webhook),
            "api" | "api_server" => Ok(Platform::Api),
            "homeassistant" | "home_assistant" => Ok(Platform::HomeAssistant),
            "acp" => Ok(Platform::Acp),
            "weixin" => Ok(Platform::Weixin),
            "cron" => Ok(Platform::Cron),
            other => Err(format!("Unknown platform: {}", other)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct OriginChat {
    pub platform: String,
    pub chat_id: String,
}

impl OriginChat {
    pub fn new(platform: impl Into<String>, chat_id: impl Into<String>) -> Self {
        Self {
            platform: platform.into(),
            chat_id: chat_id.into(),
        }
    }

    pub fn session_key(&self) -> String {
        format!("{}:{}", self.platform, self.chat_id)
    }
}

pub fn lingshu_home() -> PathBuf {
    std::env::var("LINGSHU_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            dirs::home_dir()
                .expect("no home directory found")
                .join(".lingshu")
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_mode_detect_default() {
        assert_eq!(
            ApiMode::detect("https://openrouter.ai/api/v1", "gpt-4o-mini"),
            ApiMode::ChatCompletions
        );
    }

    #[test]
    fn platform_display() {
        assert_eq!(format!("{}", Platform::Cli), "cli");
        assert_eq!(format!("{}", Platform::Feishu), "feishu");
    }

    #[test]
    fn platform_serde_roundtrip() {
        for p in [Platform::Cli, Platform::Feishu, Platform::Wecom] {
            let json = serde_json::to_string(&p).expect("serialize");
            let deser: Platform = serde_json::from_str(&json).expect("deserialize");
            assert_eq!(p, deser);
        }
    }

    #[test]
    fn origin_chat_session_key() {
        let origin = OriginChat::new("feishu", "chat-123");
        assert_eq!(origin.session_key(), "feishu:chat-123");
    }

    #[test]
    fn origin_chat_serde_roundtrip() {
        let origin = OriginChat::new("wecom", "chan-456");
        let json = serde_json::to_string(&origin).expect("serialize");
        let deser: OriginChat = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(origin, deser);
    }
}
