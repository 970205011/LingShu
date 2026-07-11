//! Cloud embedding provider implementation (SiliconFlow, OpenAI, etc.)

use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::{debug, warn};

use crate::{EmbeddingConfig, EmbeddingError, EmbeddingModel, EmbeddingResult};

/// Cloud embedding provider
pub struct CloudEmbedding {
    client: Client,
    config: EmbeddingConfig,
    dimension: usize,
}

/// Request body for cloud embedding API
#[derive(Serialize)]
struct EmbeddingRequest {
    model: String,
    input: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    encoding_format: Option<String>,
}

/// Response from cloud embedding API
#[derive(Deserialize)]
struct EmbeddingResponse {
    data: Vec<EmbeddingData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    usage: Option<UsageInfo>,
}

#[derive(Deserialize)]
struct EmbeddingData {
    #[serde(rename = "embedding")]
    vector: Vec<f32>,
    index: usize,
}

#[derive(Deserialize)]
struct UsageInfo {
    prompt_tokens: usize,
    total_tokens: usize,
}

impl CloudEmbedding {
    /// Create a new cloud embedding provider
    pub fn new(config: &EmbeddingConfig) -> EmbeddingResult<Self> {
        let api_key = config.get_api_key();

        if api_key.is_none() && config.cloud.enabled {
            return Err(EmbeddingError::Config(
                "No API key provided for cloud embedding".to_string(),
            ));
        }

        // Determine dimension based on model
        let dimension = Self::get_model_dimension(&config.cloud.model);

        Ok(Self {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .map_err(|e| EmbeddingError::Config(format!("Failed to create HTTP client: {}", e)))?,
            config: config.clone(),
            dimension,
        })
    }

    /// Get vector dimension based on model name
    fn get_model_dimension(model: &str) -> usize {
        // Common embedding model dimensions
        match model {
            // BGE models
            "BAAI/bge-reranker-v2-m3" | "BAAI/bge-large-zh" => 1024,
            "BAAI/bge-small-en" => 384,
            "BAAI/bge-base-en" => 768,
            // OpenAI models
            "text-embedding-3-small" => 1536,
            "text-embedding-3-large" => 3072,
            "text-embedding-ada-002" => 1536,
            // Nomic
            "nomic-embed-text" => 768,
            // Default
            _ => 1024,
        }
    }

    /// Get authorization header value
    fn get_auth_header(&self) -> Option<String> {
        self.config.get_api_key().map(|key| {
            match self.config.cloud.provider.as_str() {
                "siliconflow" => format!("Bearer {}", key),
                "openai" => format!("Bearer {}", key),
                _ => format!("Bearer {}", key),
            }
        })
    }
}

#[async_trait]
impl EmbeddingModel for CloudEmbedding {
    async fn embed(&self, texts: &[String]) -> EmbeddingResult<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        let endpoint = self.config.get_cloud_endpoint();
        let auth_header = self.get_auth_header();

        let request = EmbeddingRequest {
            model: self.config.cloud.model.clone(),
            input: texts.to_vec(),
            encoding_format: Some("float".to_string()),
        };

        debug!(
            "Calling cloud embedding API: {} texts, model: {}",
            texts.len(),
            self.config.cloud.model
        );

        let mut req = self.client.post(&endpoint).json(&request);

        if let Some(auth) = auth_header {
            req = req.header("Authorization", auth);
        }

        let response = req
            .send()
            .await
            .map_err(|e| EmbeddingError::CloudApi(format!("Request failed: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            warn!("Cloud embedding API error: {} - {}", status, body);
            return Err(EmbeddingError::CloudApi(format!(
                "API returned error {}: {}",
                status, body
            )));
        }

        let embedding_response: EmbeddingResponse = response
            .json()
            .await
            .map_err(|e| EmbeddingError::CloudApi(format!("Failed to parse response: {}", e)))?;

        // Sort by index to maintain order
        let mut vectors: Vec<(usize, Vec<f32>)> = embedding_response
            .data
            .into_iter()
            .map(|d| (d.index, d.vector))
            .collect();
        vectors.sort_by_key(|(i, _)| *i);

        let result: Vec<Vec<f32>> = vectors.into_iter().map(|(_, v)| v).collect();

        // Validate dimensions
        for vec in &result {
            if vec.len() != self.dimension {
                return Err(EmbeddingError::DimensionMismatch {
                    expected: self.dimension,
                    actual: vec.len(),
                });
            }
        }

        if let Some(usage) = embedding_response.usage {
            debug!(
                "Embedding usage: {} prompt tokens, {} total tokens",
                usage.prompt_tokens, usage.total_tokens
            );
        }

        Ok(result)
    }

    fn dimension(&self) -> usize {
        self.dimension
    }

    fn model_name(&self) -> &str {
        &self.config.cloud.model
    }

    async fn is_available(&self) -> bool {
        // Check if API key exists
        self.config.get_api_key().is_some()
    }
}