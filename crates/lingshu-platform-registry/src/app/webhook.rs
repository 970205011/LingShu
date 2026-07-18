use anyhow::Result;
use async_trait::async_trait;

use crate::ids::{common::RegistrationResult, registrar::PlatformRegistrar};

pub struct WebhookRegistrar;

impl WebhookRegistrar {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl PlatformRegistrar for WebhookRegistrar {
    fn platform_id(&self) -> &str {
        "webhook"
    }

    fn platform_name(&self) -> &str {
        "Webhook"
    }

    async fn register(&self) -> Result<RegistrationResult> {
        anyhow::bail!("Webhook registration requires manual configuration. Please provide webhook endpoint URL.")
    }

    fn requires_manual_config(&self) -> bool {
        true
    }
}

impl Default for WebhookRegistrar {
    fn default() -> Self {
        Self::new()
    }
}
