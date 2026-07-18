use anyhow::Result;
use async_trait::async_trait;

use crate::ids::{common::RegistrationResult, registrar::PlatformRegistrar};

pub struct ApiServerRegistrar;

impl ApiServerRegistrar {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl PlatformRegistrar for ApiServerRegistrar {
    fn platform_id(&self) -> &str {
        "api_server"
    }

    fn platform_name(&self) -> &str {
        "API Server"
    }

    async fn register(&self) -> Result<RegistrationResult> {
        anyhow::bail!("API Server registration requires manual configuration. Please provide API server settings.")
    }

    fn requires_manual_config(&self) -> bool {
        true
    }
}

impl Default for ApiServerRegistrar {
    fn default() -> Self {
        Self::new()
    }
}
