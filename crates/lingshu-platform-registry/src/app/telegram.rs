use anyhow::Result;
use async_trait::async_trait;

use crate::ids::{common::RegistrationResult, registrar::PlatformRegistrar};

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
