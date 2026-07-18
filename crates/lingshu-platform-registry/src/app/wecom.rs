use anyhow::Result;
use async_trait::async_trait;

use crate::ids::{common::RegistrationResult, registrar::PlatformRegistrar};

pub struct WeComRegistrar;

impl WeComRegistrar {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl PlatformRegistrar for WeComRegistrar {
    fn platform_id(&self) -> &str {
        "wecom"
    }

    fn platform_name(&self) -> &str {
        "WeCom"
    }

    async fn register(&self) -> Result<RegistrationResult> {
        anyhow::bail!("WeCom registration requires manual configuration. Please obtain CorpID and Secret from WeCom admin console.")
    }

    fn requires_manual_config(&self) -> bool {
        true
    }
}

impl Default for WeComRegistrar {
    fn default() -> Self {
        Self::new()
    }
}
