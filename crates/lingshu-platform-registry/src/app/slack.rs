use anyhow::Result;
use async_trait::async_trait;

use crate::ids::{common::RegistrationResult, registrar::PlatformRegistrar};

pub struct SlackRegistrar;

impl SlackRegistrar {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl PlatformRegistrar for SlackRegistrar {
    fn platform_id(&self) -> &str {
        "slack"
    }

    fn platform_name(&self) -> &str {
        "Slack"
    }

    async fn register(&self) -> Result<RegistrationResult> {
        anyhow::bail!("Slack registration requires manual configuration. Please create a Slack app and obtain bot token.")
    }

    fn requires_manual_config(&self) -> bool {
        true
    }
}

impl Default for SlackRegistrar {
    fn default() -> Self {
        Self::new()
    }
}
