pub use crate::app::config::{
    configured_servers, configured_servers_with_disabled, probe_configured_server,
};

use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct McpServerConfig {
    pub url: Option<String>,
    pub bearer_token: Option<String>,
    pub oauth: Option<OAuthConfig>,
    pub headers: HashMap<String, String>,
    pub command: String,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
    pub envs: HashMap<String, String>,
    pub timeout: Option<u64>,
    pub connect_timeout: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct ConfiguredMcpServer {
    pub name: String,
    pub enabled: bool,
    pub url: Option<String>,
    pub bearer_token: Option<String>,
    pub oauth: Option<OAuthConfig>,
    pub command: String,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
    pub env: HashMap<String, String>,
    pub headers: HashMap<String, String>,
    pub timeout: Option<u64>,
    pub connect_timeout: Option<u64>,
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    pub token_from_config: bool,
    pub token_from_store: bool,
}

#[derive(Debug, Clone)]
pub struct OAuthConfig {
    pub token_url: String,
    pub grant_type: OAuthGrantType,
    pub client_id: Option<String>,
    pub client_secret: Option<String>,
    pub auth_method: OAuthClientAuthMethod,
    pub device_authorization_url: Option<String>,
    pub authorization_url: Option<String>,
    pub redirect_url: Option<String>,
    pub use_pkce: Option<bool>,
    pub scopes: Vec<String>,
    pub audience: Option<String>,
    pub resource: Option<String>,
    pub refresh_token: Option<String>,
    pub authorization_params: HashMap<String, String>,
    pub extra_params: HashMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OAuthGrantType {
    Auto,
    ClientCredentials,
    RefreshToken,
    DeviceCode,
    AuthorizationCode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OAuthClientAuthMethod {
    ClientSecretPost,
    ClientSecretBasic,
    None,
}

impl OAuthConfig {
    pub fn token_url(&self) -> &str {
        &self.token_url
    }

    pub fn grant_type_label(&self) -> &'static str {
        match self.grant_type {
            OAuthGrantType::Auto => "auto",
            OAuthGrantType::ClientCredentials => "client_credentials",
            OAuthGrantType::RefreshToken => "refresh_token",
            OAuthGrantType::DeviceCode => "device_code",
            OAuthGrantType::AuthorizationCode => "authorization_code",
        }
    }

    pub fn auth_method_label(&self) -> &'static str {
        match self.auth_method {
            OAuthClientAuthMethod::ClientSecretPost => "client_secret_post",
            OAuthClientAuthMethod::ClientSecretBasic => "client_secret_basic",
            OAuthClientAuthMethod::None => "none",
        }
    }

    pub fn has_client_id(&self) -> bool {
        self.client_id.as_deref().is_some_and(|value| !value.trim().is_empty())
    }

    pub fn has_client_secret(&self) -> bool {
        self.client_secret.as_deref().is_some_and(|value| !value.trim().is_empty())
    }

    pub fn has_refresh_token(&self) -> bool {
        self.refresh_token.as_deref().is_some_and(|value| !value.trim().is_empty())
    }

    pub fn device_authorization_url(&self) -> Option<&str> {
        self.device_authorization_url.as_deref()
    }

    pub fn authorization_url(&self) -> Option<&str> {
        self.authorization_url.as_deref()
    }

    pub fn redirect_url(&self) -> Option<&str> {
        self.redirect_url.as_deref()
    }

    pub fn uses_pkce(&self) -> bool {
        self.use_pkce.unwrap_or(true)
    }

    pub fn client_id(&self) -> Option<&str> {
        self.client_id.as_deref()
    }

    pub fn client_secret(&self) -> Option<&str> {
        self.client_secret.as_deref()
    }

    pub fn scopes(&self) -> &[String] {
        &self.scopes
    }

    pub fn audience(&self) -> Option<&str> {
        self.audience.as_deref()
    }

    pub fn resource(&self) -> Option<&str> {
        self.resource.as_deref()
    }

    pub fn authorization_params(&self) -> &HashMap<String, String> {
        &self.authorization_params
    }

    pub fn extra_params(&self) -> &HashMap<String, String> {
        &self.extra_params
    }

    pub fn uses_basic_auth(&self) -> bool {
        self.auth_method == OAuthClientAuthMethod::ClientSecretBasic
    }

    pub fn uses_post_auth(&self) -> bool {
        self.auth_method == OAuthClientAuthMethod::ClientSecretPost
    }

    pub fn grant_type(&self) -> OAuthGrantType {
        self.grant_type
    }

    pub fn auth_method(&self) -> OAuthClientAuthMethod {
        self.auth_method
    }

    pub fn refresh_token(&self) -> Option<&str> {
        self.refresh_token.as_deref()
    }
}