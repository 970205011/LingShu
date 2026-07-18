use anyhow::Result;
use async_trait::async_trait;

use crate::ids::{common::RegistrationResult, registrar::PlatformRegistrar};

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
