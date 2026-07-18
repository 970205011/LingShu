#[derive(Debug, Clone)]
pub struct RegistrationResult {
    pub app_id: String,
    pub app_secret: String,
    pub extra_config: Option<serde_yml::Value>,
    pub user_info: Option<UserInfo>,
}

#[derive(Debug, Clone)]
pub struct UserInfo {
    pub open_id: String,
    pub tenant_brand: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlatformType {
    LongPoll,
    Webhook,
    WebSocket,
    BotApi,
}

#[derive(Debug, Clone)]
pub struct PlatformCapabilities {
    pub platform_type: PlatformType,
    pub supports_real_time: bool,
    pub requires_public_ip: bool,
    pub requires_cli_install: bool,
    pub cli_name: Option<String>,
}