use anyhow::Result;
use async_trait::async_trait;

use crate::ids::{common::*, registrar::PlatformRegistrar};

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
