use anyhow::Result;
use async_trait::async_trait;

use crate::ids::{common::RegistrationResult, registrar::PlatformRegistrar};

pub struct DiscordRegistrar;

impl DiscordRegistrar {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl PlatformRegistrar for DiscordRegistrar {
    fn platform_id(&self) -> &str {
        "discord"
    }

    fn platform_name(&self) -> &str {
        "Discord"
    }

    async fn register(&self) -> Result<RegistrationResult> {
        anyhow::bail!("Discord registration requires manual configuration. Please create an application at Discord Developer Portal and obtain bot token.")
    }

    fn requires_manual_config(&self) -> bool {
        true
    }
}

impl Default for DiscordRegistrar {
    fn default() -> Self {
        Self::new()
    }
}
