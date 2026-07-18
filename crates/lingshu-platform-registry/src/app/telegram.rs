use anyhow::Result;
use async_trait::async_trait;

use crate::ids::{common::*, registrar::PlatformRegistrar};

pub struct TelegramRegistrar;

impl TelegramRegistrar {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl PlatformRegistrar for TelegramRegistrar {
    fn platform_id(&self) -> &str {
        "telegram"
    }

    fn platform_name(&self) -> &str {
        "Telegram"
    }

    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities {
            platform_type: PlatformType::BotApi,
            supports_real_time: true,
            requires_public_ip: false,
            requires_cli_install: false,
            cli_name: None,
        }
    }

    async fn register(&self) -> Result<RegistrationResult> {
        anyhow::bail!("Telegram registration requires manual configuration. Please create a bot with @BotFather and obtain token.")
    }

    fn requires_manual_config(&self) -> bool {
        true
    }
}

impl Default for TelegramRegistrar {
    fn default() -> Self {
        Self::new()
    }
}
