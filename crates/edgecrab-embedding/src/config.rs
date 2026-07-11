//! Configuration structures for embedding service

use serde::{Deserialize, Serialize};

/// Main embedding configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct EmbeddingConfig {
    /// Global enable/disable switch
    pub enabled: bool,

    /// Cloud embedding configuration (priority)
    pub cloud: CloudEmbeddingConfig,

    /// Local embedding configuration (fallback)
    pub local: LocalEmbeddingConfig,
}

/// Cloud embedding provider configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct CloudEmbeddingConfig {
    /// Enable cloud embedding
    pub enabled: bool,

    /// Provider name: "siliconflow" | "openai" | "custom"
    pub provider: String,

    /// Model name (e.g., "BAAI/bge-reranker-v2-m3")
    pub model: String,

    /// Environment variable name for API key
    /// The service will read the API key from this env var
    pub env_key: Option<String>,

    /// Direct API key (not recommended, use env_key instead)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,

    /// Custom endpoint URL (for "custom" provider)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,
}

/// Local embedding service configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct LocalEmbeddingConfig {
    /// Enable local embedding
    pub enabled: bool,

    /// Embedding service endpoint (e.g., "http://localhost:11434/api/embeddings")
    pub endpoint: String,

    /// Model name
    pub model: String,

    /// Vector dimension
    pub dimension: usize,
}

impl Default for EmbeddingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            cloud: CloudEmbeddingConfig::default(),
            local: LocalEmbeddingConfig::default(),
        }
    }
}

impl Default for CloudEmbeddingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            provider: "siliconflow".to_string(),
            model: "BAAI/bge-reranker-v2-m3".to_string(),
            env_key: Some("SILICONFLOW_API_KEY".to_string()),
            api_key: None,
            endpoint: None,
        }
    }
}

impl Default for LocalEmbeddingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            endpoint: "http://localhost:11434/api/embeddings".to_string(),
            model: "nomic-embed-text".to_string(),
            dimension: 768,
        }
    }
}

impl EmbeddingConfig {
    /// Check if any embedding provider is enabled
    pub fn has_provider(&self) -> bool {
        self.enabled && (self.cloud.enabled || self.local.enabled)
    }

    /// Get API key from environment or config
    pub fn get_api_key(&self) -> Option<String> {
        // Priority: env_key > direct api_key
        if let Some(env_key) = &self.cloud.env_key {
            if let Ok(key) = std::env::var(env_key) {
                return Some(key);
            }
        }
        self.cloud.api_key.clone()
    }

    /// Get cloud endpoint URL based on provider
    pub fn get_cloud_endpoint(&self) -> String {
        if let Some(endpoint) = &self.cloud.endpoint {
            return endpoint.clone();
        }

        match self.cloud.provider.as_str() {
            "siliconflow" => "https://api.siliconflow.cn/v1/embeddings".to_string(),
            "openai" => "https://api.openai.com/v1/embeddings".to_string(),
            _ => "https://api.siliconflow.cn/v1/embeddings".to_string(),
        }
    }
}