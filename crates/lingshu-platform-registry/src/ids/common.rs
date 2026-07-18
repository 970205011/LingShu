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
