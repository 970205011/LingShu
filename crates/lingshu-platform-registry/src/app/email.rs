use anyhow::Result;
use async_trait::async_trait;

use crate::ids::{common::RegistrationResult, registrar::PlatformRegistrar};

pub struct EmailRegistrar;

impl EmailRegistrar {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl PlatformRegistrar for EmailRegistrar {
    fn platform_id(&self) -> &str {
        "email"
    }

    fn platform_name(&self) -> &str {
        "Email"
    }

    async fn register(&self) -> Result<RegistrationResult> {
        anyhow::bail!("Email registration requires manual configuration. Please provide SMTP server settings.")
    }

    fn requires_manual_config(&self) -> bool {
        true
    }
}

impl Default for EmailRegistrar {
    fn default() -> Self {
        Self::new()
    }
}
