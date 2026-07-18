use anyhow::Result;
use async_trait::async_trait;

use crate::ids::common::{PlatformCapabilities, RegistrationResult};

#[async_trait]
pub trait PlatformRegistrar: Send + Sync {
    fn platform_id(&self) -> &str;
    fn platform_name(&self) -> &str;
    async fn register(&self) -> Result<RegistrationResult>;
    fn requires_manual_config(&self) -> bool {
        false
    }
    fn capabilities(&self) -> PlatformCapabilities;
}