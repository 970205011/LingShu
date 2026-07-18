use anyhow::Result;
use async_trait::async_trait;

use crate::ids::{common::*, registrar::PlatformRegistrar};

pub struct HomeAssistantRegistrar;

impl HomeAssistantRegistrar {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl PlatformRegistrar for HomeAssistantRegistrar {
    fn platform_id(&self) -> &str {
        "homeassistant"
    }

    fn platform_name(&self) -> &str {
        "HomeAssistant"
    }

    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities {
            platform_type: PlatformType::WebSocket,
            supports_real_time: true,
            requires_public_ip: false,
            requires_cli_install: false,
            cli_name: None,
        }
    }

    async fn register(&self) -> Result<RegistrationResult> {
        anyhow::bail!("HomeAssistant registration requires manual configuration. Please provide HomeAssistant API URL and token.")
    }

    fn requires_manual_config(&self) -> bool {
        true
    }
}

impl Default for HomeAssistantRegistrar {
    fn default() -> Self {
        Self::new()
    }
}
