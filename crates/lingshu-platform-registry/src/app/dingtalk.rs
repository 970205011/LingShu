use anyhow::Result;
use async_trait::async_trait;

use crate::ids::{common::*, registrar::PlatformRegistrar};

pub struct DingTalkRegistrar;

impl DingTalkRegistrar {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl PlatformRegistrar for DingTalkRegistrar {
    fn platform_id(&self) -> &str {
        "dingtalk"
    }

    fn platform_name(&self) -> &str {
        "DingTalk"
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
        anyhow::bail!("DingTalk registration requires manual configuration. Please obtain AppKey and AppSecret from DingTalk Open Platform.")
    }

    fn requires_manual_config(&self) -> bool {
        true
    }
}

impl Default for DingTalkRegistrar {
    fn default() -> Self {
        Self::new()
    }
}
