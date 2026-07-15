//! # Embedding Config IDS
//!
//! Configuration types for embedding service.
//!
//! This module defines the **business contract** for embedding configuration.
//! Implementation details live in `app/`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct EmbeddingConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,

    #[serde(default)]
    pub primary: EmbeddingProviderConfig,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback: Option<FallbackConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct EmbeddingProviderConfig {
    pub endpoint: String,
    pub model: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,

    pub dimension: usize,

    #[serde(default)]
    pub api_style: ApiStyle,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, Default)]
pub enum ApiStyle {
    #[default]
    #[serde(rename = "openai")]
    OpenAI,
    #[serde(rename = "ollama")]
    Ollama,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FallbackConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,

    pub endpoint: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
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
                api_style: ApiStyle::OpenAI,
            },
            fallback: None,
        }
    }
}

impl EmbeddingConfig {
    pub fn is_configured(&self) -> bool {
        self.enabled && !self.primary.endpoint.is_empty()
    }

    pub fn has_fallback(&self) -> bool {
        self.fallback.as_ref().map(|f| f.enabled).unwrap_or(false)
    }

    pub fn resolve_api_key(key: &str) -> Option<String> {
        if let Some(var_name) = key.strip_prefix("${").and_then(|k| k.strip_suffix('}')) {
            std::env::var(var_name).ok()
        } else if let Some(var_name) = key.strip_prefix("$") {
            std::env::var(var_name).ok()
        } else {
            Some(key.to_string())
        }
    }

    pub fn get_primary_api_key(&self) -> Option<String> {
        self.primary.api_key.as_ref().and_then(|k| Self::resolve_api_key(k))
    }

    pub fn get_fallback_api_key(&self) -> Option<String> {
        self.fallback.as_ref().and_then(|f| {
            f.api_key.as_ref().and_then(|k| Self::resolve_api_key(k))
        })
    }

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
    pub fn is_local(&self) -> bool {
        self.endpoint.contains("localhost") || self.endpoint.contains("127.0.0.1")
    }

    pub fn needs_api_key(&self) -> bool {
        !self.is_local()
    }

    pub fn is_ollama_style(&self) -> bool {
        matches!(self.api_style, ApiStyle::Ollama) || self.endpoint.contains("/api/embeddings")
    }
}