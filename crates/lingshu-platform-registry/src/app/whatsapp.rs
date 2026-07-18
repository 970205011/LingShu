use anyhow::Result;
use async_trait::async_trait;

use crate::ids::{common::*, registrar::PlatformRegistrar};

pub struct WhatsAppRegistrar;

impl WhatsAppRegistrar {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl PlatformRegistrar for WhatsAppRegistrar {
    fn platform_id(&self) -> &str {
        "whatsapp"
    }

    fn platform_name(&self) -> &str {
        "WhatsApp"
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
        anyhow::bail!("WhatsApp registration requires manual configuration. Please obtain credentials from Meta Business Platform.")
    }

    fn requires_manual_config(&self) -> bool {
        true
    }
}

impl Default for WhatsAppRegistrar {
    fn default() -> Self {
        Self::new()
    }
}
