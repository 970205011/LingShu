//! Configuration structures for embedding service

use serde::{Deserialize, Serialize};

/// Main embedding configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct EmbeddingConfig {
    /// Global enable/disable switch
    pub enabled: bool,

    /// Primary embedding service (cloud or local)
    pub primary: EmbeddingProviderConfig,

    /// Fallback embedding service (inherits model/dimension from primary)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback: Option<FallbackConfig>,
}

/// Primary embedding provider configuration
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EmbeddingProviderConfig {
    /// API endpoint URL
    /// Examples:
    /// - "https://api.siliconflow.cn/v1/embeddings" (SiliconFlow)
    /// - "https://api.openai.com/v1/embeddings" (OpenAI)
    /// - "http://localhost:11434/api/embeddings" (Ollama)
    pub endpoint: String,

    /// Model name
    pub model: String,

    /// API key (optional for local services)
    /// Can be:
    /// - Direct value: "sk-xxx"
    /// - Env reference: "${SILICONFLOW_API_KEY}"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,

    /// Vector dimension
    pub dimension: usize,

    /// API style: "openai" | "ollama"
    /// OpenAI style: batch embedding with input array
    /// Ollama style: single text with prompt field
    #[serde(default = "default_api_style")]
    pub api_style: String,
}

/// Fallback configuration (only endpoint and api_key needed, rest inherited from primary)
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FallbackConfig {
    /// Enable fallback
    #[serde(default = "default_true")]
    pub enabled: bool,

    /// Fallback endpoint URL
    pub endpoint: String,

    /// Fallback API key (optional for local services)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
}

fn default_api_style() -> String {
    "openai".to_string()
}

fn default_true() -> bool {
    true
}

impl Default for EmbeddingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            primary: EmbeddingProviderConfig {
                endpoint: "https://api.siliconflow.cn/v1/embeddings".to_string(),
                model: "BAAI/bge-reranker-v2-m3".to_string(),
                api_key: None,
                dimension: 1024,
                api_style: "openai".to_string(),
            },
            fallback: None,
        }
    }
}

impl EmbeddingConfig {
    /// Check if embedding is configured
    pub fn is_configured(&self) -> bool {
        self.enabled && !self.primary.endpoint.is_empty()
    }

    /// Check if fallback is enabled
    pub fn has_fallback(&self) -> bool {
        self.fallback.as_ref().map(|f| f.enabled).unwrap_or(false)
    }

    /// Resolve API key from env reference or direct value
    ///
    /// Supports:
    /// - "${VAR_NAME}" -> reads from environment
    /// - "direct-value" -> returns as-is
    pub fn resolve_api_key(key: &str) -> Option<String> {
        if key.starts_with("${") && key.ends_with('}') {
            // Env reference: ${VAR_NAME}
            let var_name = &key[2..key.len() - 1];
            std::env::var(var_name).ok()
        } else if key.starts_with("$") {
            // Env reference: $VAR_NAME
            let var_name = &key[1..];
            std::env::var(var_name).ok()
        } else {
            // Direct value
            Some(key.to_string())
        }
    }

    /// Get resolved API key for primary provider
    pub fn get_primary_api_key(&self) -> Option<String> {
        self.primary.api_key.as_ref().and_then(|k| Self::resolve_api_key(k))
    }

    /// Get resolved API key for fallback provider
    pub fn get_fallback_api_key(&self) -> Option<String> {
        self.fallback.as_ref().and_then(|f| {
            f.api_key.as_ref().and_then(|k| Self::resolve_api_key(k))
        })
    }

    /// Build fallback provider config (inherits model/dimension from primary)
    pub fn build_fallback_provider_config(&self) -> Option<EmbeddingProviderConfig> {
        self.fallback.as_ref().map(|f| EmbeddingProviderConfig {
            endpoint: f.endpoint.clone(),
            model: self.primary.model.clone(),
            api_key: f.api_key.clone(),
            dimension: self.primary.dimension,
            api_style: self.primary.api_style.clone(),
        })
    }
}

impl EmbeddingProviderConfig {
    /// Check if this is a local endpoint
    pub fn is_local(&self) -> bool {
        self.endpoint.contains("localhost") || self.endpoint.contains("127.0.0.1")
    }

    /// Check if API key is needed
    pub fn needs_api_key(&self) -> bool {
        !self.is_local()
    }

    /// Check if this uses Ollama-style API
    pub fn is_ollama_style(&self) -> bool {
        self.api_style == "ollama" || self.endpoint.contains("/api/embeddings")
    }
}