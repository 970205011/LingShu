use anyhow::Result;
use async_trait::async_trait;

use crate::ids::{common::*, registrar::PlatformRegistrar};

pub struct WeixinRegistrar;

impl WeixinRegistrar {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl PlatformRegistrar for WeixinRegistrar {
    fn platform_id(&self) -> &str {
        "weixin"
    }

    fn platform_name(&self) -> &str {
        "Weixin"
    }

    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities {
            platform_type: PlatformType::Webhook,
            supports_real_time: false,
            requires_public_ip: true,
            requires_cli_install: false,
            cli_name: None,
        }
    }

    async fn register(&self) -> Result<RegistrationResult> {
        anyhow::bail!("Weixin registration requires manual configuration. Please obtain AppID and AppSecret from Weixin MP platform.")
    }

    fn requires_manual_config(&self) -> bool {
        true
    }
}

impl Default for WeixinRegistrar {
    fn default() -> Self {
        Self::new()
    }
}
