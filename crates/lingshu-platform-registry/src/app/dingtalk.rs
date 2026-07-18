use anyhow::Result;
use async_trait::async_trait;

use crate::ids::{common::RegistrationResult, registrar::PlatformRegistrar};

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
