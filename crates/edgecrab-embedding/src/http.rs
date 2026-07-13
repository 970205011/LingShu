//! HTTP-based embedding implementation (unified for cloud and local)

use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::{debug, warn};

use crate::{EmbeddingConfig, EmbeddingProviderConfig, EmbeddingError, EmbeddingModel, EmbeddingResult};

/// HTTP-based embedding provider (works with OpenAI-compatible and Ollama APIs)
pub struct HttpEmbedding {
    client: Client,
    config: EmbeddingProviderConfig,
}

/// Request body for OpenAI-style embedding API
#[derive(Serialize)]
struct OpenAIEmbeddingRequest {
    model: String,
    input: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    encoding_format: Option<String>,
}

/// Response from OpenAI-style embedding API
#[derive(Deserialize)]
struct OpenAIEmbeddingResponse {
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

impl HttpEmbedding {
    /// Create a new HTTP embedding provider
    pub fn new(config: &EmbeddingProviderConfig) -> EmbeddingResult<Self> {
        // Validate configuration
        if config.endpoint.is_empty() {
            return Err(EmbeddingError::Config("Endpoint URL is empty".to_string()));
        }

        if config.model.is_empty() {
            return Err(EmbeddingError::Config("Model name is empty".to_string()));
        }

        // Check API key requirement
        if config.needs_api_key() && config.api_key.is_none() {
            return Err(EmbeddingError::Config(
                format!("API key required for endpoint: {}", config.endpoint)
            ));
        }

        Ok(Self {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .map_err(|e| EmbeddingError::Config(format!("Failed to create HTTP client: {}", e)))?,
            config: config.clone(),
        })
    }

    /// Get authorization header value
    fn get_auth_header(&self) -> Option<String> {
        self.config.api_key.as_ref().and_then(|key| {
            // Resolve env reference
            let resolved = EmbeddingConfig::resolve_api_key(key);
            resolved.map(|k| format!("Bearer {}", k))
        })
    }

    /// Embed using OpenAI-style API (batch)
    async fn embed_openai_style(&self, texts: &[String]) -> EmbeddingResult<Vec<Vec<f32>>> {
        let request = OpenAIEmbeddingRequest {
            model: self.config.model.clone(),
            input: texts.to_vec(),
            encoding_format: Some("float".to_string()),
        };

        debug!(
            "Calling OpenAI-style embedding API: {} texts, model={}",
            texts.len(),
            self.config.model
        );

        let mut req = self.client.post(&self.config.endpoint).json(&request);

        if let Some(auth) = self.get_auth_header() {
            req = req.header("Authorization", auth);
        }

        let response = req
            .send()
            .await
            .map_err(|e| EmbeddingError::Network(e))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            warn!("Embedding API error: {} - {}", status, body);
            return Err(EmbeddingError::CloudApi(format!(
                "API returned error {}: {}",
                status, body
            )));
        }

        let embedding_response: OpenAIEmbeddingResponse = response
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
            if vec.len() != self.config.dimension {
                return Err(EmbeddingError::DimensionMismatch {
                    expected: self.config.dimension,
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

    /// Embed using Ollama-style API (single text at a time)
    async fn embed_ollama_style(&self, texts: &[String]) -> EmbeddingResult<Vec<Vec<f32>>> {
        let mut results = Vec::new();

        for text in texts {
            let request = OllamaEmbedRequest {
                model: self.config.model.clone(),
                prompt: text.clone(),
            };

            debug!(
                "Calling Ollama embedding: model={}, text_len={}",
                self.config.model,
                text.len()
            );

            let response = self.client
                .post(&self.config.endpoint)
                .json(&request)
                .send()
                .await
                .map_err(|e| EmbeddingError::Network(e))?;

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
            if embed_response.embedding.len() != self.config.dimension {
                return Err(EmbeddingError::DimensionMismatch {
                    expected: self.config.dimension,
                    actual: embed_response.embedding.len(),
                });
            }

            results.push(embed_response.embedding);
        }

        Ok(results)
    }
}

#[async_trait]
impl EmbeddingModel for HttpEmbedding {
    async fn embed(&self, texts: &[String]) -> EmbeddingResult<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }

        // Detect API style and use appropriate method
        if self.config.is_ollama_style() {
            self.embed_ollama_style(texts).await
        } else {
            self.embed_openai_style(texts).await
        }
    }

    fn dimension(&self) -> usize {
        self.config.dimension
    }

    fn model_name(&self) -> &str {
        &self.config.model
    }

    async fn is_available(&self) -> bool {
        // Check API key if needed
        if self.config.needs_api_key() {
            self.config.api_key.is_some()
        } else {
            true
        }
    }
}