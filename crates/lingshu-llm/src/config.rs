use serde::{Deserialize, Serialize};

/// LLM 配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct LlmConfig {
    /// 提供商名称。当前只支持 `openai`。
    #[serde(default = "default_provider")]
    pub provider: String,

    /// 模型名称。
    #[serde(default = "default_model")]
    pub model: String,

    /// API 基础 URL。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,

    /// API key 环境变量名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_env: Option<String>,

    /// 默认 API key（不推荐，仅用于测试）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,

    /// 备用模型链。
    #[serde(default)]
    pub fallback: Vec<FallbackConfig>,

    /// 超时秒数。
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,

    /// 最大重试次数。
    #[serde(default = "default_max_retries")]
    pub max_retries: u32,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            provider: default_provider(),
            model: default_model(),
            base_url: None,
            api_key_env: Some("OPENAI_API_KEY".to_string()),
            api_key: None,
            fallback: vec![],
            timeout_seconds: default_timeout(),
            max_retries: default_max_retries(),
        }
    }
}

impl LlmConfig {
    /// 从环境变量构建（默认 base_url + key）。
    pub fn from_env() -> Self {
        Self::default()
    }

    /// 获取实际 API key。
    pub fn resolve_api_key(&self) -> Option<String> {
        if let Some(key) = &self.api_key {
            return Some(key.clone());
        }
        
        let provider_upper = self.provider.to_uppercase().replace('-', "_");
        let provider_api_key_env = format!("{}_API_KEY", provider_upper);
        if let Ok(key) = std::env::var(&provider_api_key_env) {
            let trimmed = key.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
        
        if let Some(env_name) = &self.api_key_env
            && let Ok(key) = std::env::var(env_name)
        {
            let trimmed = key.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
        // 兼容旧 OPENAI_API_KEY
        if self.api_key_env.as_deref() != Some("OPENAI_API_KEY")
            && let Ok(key) = std::env::var("OPENAI_API_KEY")
        {
            let trimmed = key.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
        None
    }

    /// 获取实际 base_url。
    pub fn resolve_base_url(&self) -> String {
        if let Some(url) = &self.base_url {
            let url = url.trim().trim_end_matches('/').to_string();
            if !url.is_empty() {
                return if url.ends_with("/v1") { url } else { format!("{url}/v1") };
            }
        }
        
        let provider_upper = self.provider.to_uppercase().replace('-', "_");
        let provider_base_url_env = format!("{}_BASE_URL", provider_upper);
        if let Ok(url) = std::env::var(&provider_base_url_env) {
            let url = url.trim().trim_end_matches('/').to_string();
            if !url.is_empty() {
                return if url.ends_with("/v1") { url } else { format!("{url}/v1") };
            }
        }
        
        if let Ok(url) = std::env::var("OPENAI_BASE_URL") {
            let url = url.trim().trim_end_matches('/').to_string();
            if !url.is_empty() {
                return if url.ends_with("/v1") { url } else { format!("{url}/v1") };
            }
        }
        "https://api.openai.com/v1".to_string()
    }
}

/// 备用模型配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FallbackConfig {
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_env: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
}

impl FallbackConfig {
    pub fn resolve_api_key(&self) -> Option<String> {
        if let Some(key) = &self.api_key {
            return Some(key.clone());
        }
        if let Some(env_name) = &self.api_key_env
            && let Ok(key) = std::env::var(env_name)
        {
            let trimmed = key.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
        None
    }

    pub fn resolve_base_url(&self) -> String {
        if let Some(url) = &self.base_url {
            let url = url.trim().trim_end_matches('/').to_string();
            if !url.is_empty() {
                return if url.ends_with("/v1") { url } else { format!("{url}/v1") };
            }
        }
        // fallback 使用主配置的 base_url
        LlmConfig::default().resolve_base_url()
    }
}

fn default_provider() -> String {
    "openai".to_string()
}

fn default_model() -> String {
    "gpt-4o-mini".to_string()
}

fn default_timeout() -> u64 {
    60
}

fn default_max_retries() -> u32 {
    3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn llm_config_default() {
        let config = LlmConfig::default();
        assert_eq!(config.provider, "openai");
        assert_eq!(config.model, "gpt-4o-mini");
        assert_eq!(config.timeout_seconds, 60);
        assert_eq!(config.max_retries, 3);
    }

    #[test]
    fn llm_config_resolve_api_key() {
        let config = LlmConfig::default();
        unsafe { std::env::set_var("OPENAI_API_KEY", "test-key") };
        assert_eq!(config.resolve_api_key(), Some("test-key".to_string()));
    }

    #[test]
    fn llm_config_resolve_base_url() {
        let config = LlmConfig::default();
        assert_eq!(config.resolve_base_url(), "https://api.openai.com/v1");

        let config = LlmConfig {
            base_url: Some("https://custom.api.com".to_string()),
            ..Default::default()
        };
        assert_eq!(config.resolve_base_url(), "https://custom.api.com/v1");
    }

    #[test]
    fn fallback_config_resolve_api_key() {
        let fallback = FallbackConfig {
            model: "gpt-4".to_string(),
            base_url: None,
            api_key_env: None,
            api_key: Some("fallback-key".to_string()),
        };
        assert_eq!(fallback.resolve_api_key(), Some("fallback-key".to_string()));
    }
}
