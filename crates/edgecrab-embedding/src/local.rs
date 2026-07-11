//! Local embedding service implementation (Ollama, LocalAI, etc.)

use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::{debug, warn};

use crate::{EmbeddingConfig, EmbeddingError, EmbeddingModel, EmbeddingResult};

/// Local embedding provider (calls external service)
pub struct LocalEmbedding {
    client: Client,
    config: EmbeddingConfig,
}

/// Request body for Ollama embedding API
#[derive(Serialize)]
struct OllamaEmbedRequest {
    model: String,
    prompt: String,
}

/// Response from Ollama embedding API
#[derive(Deserialize)]
struct OllamaEmbedResponse {
    embedding: Vec<f32>,
}

/// Request body for OpenAI-compatible local embedding API
#[derive(Serialize)]
struct OpenAICompatibleRequest {
    model: String,
    input: Vec<String>,
}

#[derive(Deserialize)]
struct OpenAICompatibleResponse {
    data: Vec<EmbeddingData>,
}

#[derive(Deserialize)]
struct EmbeddingData {
    #[serde(rename = "embedding")]
    vector: Vec<f32>,
    index: usize,
}

impl LocalEmbedding {
    /// Create a new local embedding provider
    pub fn new(config: &EmbeddingConfig) -> EmbeddingResult<Self> {
        Ok(Self {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(60)) // Local may be slower
                .build()
                .map_err(|e| EmbeddingError::Config(format!("Failed to create HTTP client: {}", e)))?,
            config: config.clone(),
        })
    }

    /// Check if the endpoint is Ollama style
    fn is_ollama_endpoint(&self) -> bool {
        self.config.local.endpoint.contains("/api/embeddings")
    }

    /// Embed using Ollama API (single text at a time)
    async fn embed_ollama(&self, texts: &[String]) -> EmbeddingResult<Vec<Vec<f32>>> {
        let mut results = Vec::new();

        for text in texts {
            let request = OllamaEmbedRequest {
                model: self.config.local.model.clone(),
                prompt: text.clone(),
            };

            debug!(
                "Calling Ollama embedding: model={}, text_len={}",
                self.config.local.model,
                text.len()
            );

            let response = self.client
                .post(&self.config.local.endpoint)
                .json(&request)
                .send()
                .await
                .map_err(|e| EmbeddingError::LocalService(format!("Request failed: {}", e)))?;

            if !response.status().is_success() {
                let status = response.status();
                let body = response.text().await.unwrap_or_default();
                warn!("Ollama embedding error: {} - {}", status, body);
                return Err(EmbeddingError::LocalService(format!(
                    "Ollama returned error {}: {}",
                    status, body
                )));
            }

            let embed_response: OllamaEmbedResponse = response
                .json()
                .await
                .map_err(|e| EmbeddingError::LocalService(format!("Failed to parse response: {}", e)))?;

            // Validate dimension
            if embed_response.embedding.len() != self.config.local.dimension {
                return Err(EmbeddingError::DimensionMismatch {
                    expected: self.config.local.dimension,
                    actual: embed_response.embedding.len(),
                });
            }

            results.push(embed_response.embedding);
        }

        Ok(results)
    }

    /// Embed using OpenAI-compatible API (batch)
    async fn embed_openai_compatible(&self, texts: &[String]) -> EmbeddingResult<Vec<Vec<f32>>> {
        let request = OpenAICompatibleRequest {
            model: self.config.local.model.clone(),
            input: texts.to_vec(),
        };

        debug!(
            "Calling OpenAI-compatible local embedding: {} texts, model={}",
            texts.len(),
            self.config.local.model
        );

        let response = self.client
            .post(&self.config.local.endpoint)
            .json(&request)
            .send()
            .await
            .map_err(|e| EmbeddingError::LocalService(format!("Request failed: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            warn!("Local embedding error: {} - {}", status, body);
            return Err(EmbeddingError::LocalService(format!(
                "Local service returned error {}: {}",
                status, body
            )));
        }

        let embed_response: OpenAICompatibleResponse = response
            .json()
            .await
            .map_err(|e| EmbeddingError::LocalService(format!("Failed to parse response: {}", e)))?;

        // Sort by index
        let mut vectors: Vec<(usize, Vec<f32>)> = embed_response
            .data
            .into_iter()
            .map(|d| (d.index, d.vector))
            .collect();
        vectors.sort_by_key(|(i, _)| *i);

        let result: Vec<Vec<f32>> = vectors.into_iter().map(|(_, v)| v).collect();

        // Validate dimensions
        for vec in &result {
            if vec.len() != self.config.local.dimension {
                return Err(EmbeddingError::DimensionMismatch {
                    expected: self.config.local.dimension,
                    actual: vec.len(),
                });
            }
        }

        Ok(result)
    }
}

#[async_trait]
impl EmbeddingModel for LocalEmbedding {
    async fn embed(&self, texts: &[String]) -> EmbeddingResult<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        // Detect API style and use appropriate method
        if self.is_ollama_endpoint() {
            self.embed_ollama(texts).await
        } else {
            self.embed_openai_compatible(texts).await
        }
    }

    fn dimension(&self) -> usize {
        self.config.local.dimension
    }

    fn model_name(&self) -> &str {
        &self.config.local.model
    }

    async fn is_available(&self) -> bool {
        // Try to ping the endpoint
        let endpoint = if self.is_ollama_endpoint() {
            // Ollama health check
            self.config.local.endpoint.replace("/api/embeddings", "/api/tags")
        } else {
            // OpenAI-compatible health check
            self.config.local.endpoint.replace("/embeddings", "/models")
        };

        self.client
            .get(&endpoint)
            .timeout(std::time::Duration::from_secs(5))
            .send()
            .await
            .map(|r| r.status().is_success())
            .unwrap_or(false)
    }
}