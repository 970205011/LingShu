use anyhow::Result;
use async_trait::async_trait;

use crate::ids::{common::*, registrar::PlatformRegistrar};

pub struct EmailRegistrar;

impl EmailRegistrar {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl PlatformRegistrar for EmailRegistrar {
    fn platform_id(&self) -> &str {
        "email"
    }

    fn platform_name(&self) -> &str {
        "Email"
    }

    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities {
            platform_type: PlatformType::BotApi,
            supports_real_time: false,
            requires_public_ip: false,
            requires_cli_install: false,
            cli_name: None,
        }
    }

    async fn register(&self) -> Result<RegistrationResult> {
        anyhow::bail!("Email registration requires manual configuration. Please provide SMTP server settings.")
    }

    fn requires_manual_config(&self) -> bool {
        true
    }
}

impl Default for EmailRegistrar {
    fn default() -> Self {
        Self::new()
    }
}
