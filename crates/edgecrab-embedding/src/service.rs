//! Embedding service with automatic fallback

use std::sync::Arc;

use tracing::{debug, warn};

use crate::cloud::CloudEmbedding;
use crate::local::LocalEmbedding;
use crate::{EmbeddingConfig, EmbeddingError, EmbeddingModel, EmbeddingResult};

/// Embedding service with cloud priority and local fallback
pub struct EmbeddingService {
    /// Primary provider (cloud)
    primary: Option<Arc<dyn EmbeddingModel>>,

    /// Fallback provider (local)
    fallback: Option<Arc<dyn EmbeddingModel>>,

    /// Global enabled flag
    enabled: bool,
}

impl EmbeddingService {
    /// Create a new embedding service from configuration
    pub fn new(config: &EmbeddingConfig) -> EmbeddingResult<Self> {
        if !config.enabled {
            return Ok(Self {
                primary: None,
                fallback: None,
                enabled: false,
            });
        }

        // Try to create cloud provider (primary)
        let primary: Option<Arc<dyn EmbeddingModel>> = if config.cloud.enabled {
            match CloudEmbedding::new(config) {
                Ok(cloud) => Some(Arc::new(cloud)),
                Err(e) => {
                    warn!("Failed to create cloud embedding: {}", e);
                    None
                }
            }
        } else {
            None
        };

        // Try to create local provider (fallback)
        let fallback: Option<Arc<dyn EmbeddingModel>> = if config.local.enabled {
            match LocalEmbedding::new(config) {
                Ok(local) => Some(Arc::new(local)),
                Err(e) => {
                    warn!("Failed to create local embedding: {}", e);
                    None
                }
            }
        } else {
            None
        };

        // Validate that at least one provider exists
        if primary.is_none() && fallback.is_none() {
            return Err(EmbeddingError::NoProviders);
        }

        Ok(Self {
            primary,
            fallback,
            enabled: true,
        })
    }

    /// Embed texts with automatic fallback
    ///
    /// Priority: Cloud → Local → Error
    pub async fn embed(&self, texts: &[String]) -> EmbeddingResult<Vec<Vec<f32>>> {
        if !self.enabled {
            return Err(EmbeddingError::Disabled);
        }

        if texts.is_empty() {
            return Ok(Vec::new());
        }

        // Try primary (cloud) first
        if let Some(primary) = &self.primary {
            debug!("Trying cloud embedding for {} texts", texts.len());

            match primary.embed(texts).await {
                Ok(vectors) => {
                    debug!("Cloud embedding successful");
                    return Ok(vectors);
                }
                Err(e) => {
                    warn!("Cloud embedding failed: {}, trying fallback", e);
                }
            }
        }

        // Try fallback (local)
        if let Some(fallback) = &self.fallback {
            debug!("Trying local embedding for {} texts", texts.len());

            match fallback.embed(texts).await {
                Ok(vectors) => {
                    debug!("Local embedding successful");
                    return Ok(vectors);
                }
                Err(e) => {
                    warn!("Local embedding failed: {}", e);
                }
            }
        }

        // All providers failed
        Err(EmbeddingError::NoProviders)
    }

    /// Check if embedding service is enabled
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Get vector dimension
    ///
    /// Returns the dimension of the primary provider, or fallback if primary unavailable
    pub fn dimension(&self) -> Option<usize> {
        if let Some(primary) = &self.primary {
            Some(primary.dimension())
        } else if let Some(fallback) = &self.fallback {
            Some(fallback.dimension())
        } else {
            None
        }
    }

    /// Get primary model name
    pub fn primary_model_name(&self) -> Option<&str> {
        self.primary.as_ref().map(|p| p.model_name())
    }

    /// Get fallback model name
    pub fn fallback_model_name(&self) -> Option<&str> {
        self.fallback.as_ref().map(|f| f.model_name())
    }

    /// Check if cloud provider is available
    pub async fn cloud_available(&self) -> bool {
        if let Some(primary) = &self.primary {
            primary.is_available().await
        } else {
            false
        }
    }

    /// Check if local provider is available
    pub async fn local_available(&self) -> bool {
        if let Some(fallback) = &self.fallback {
            fallback.is_available().await
        } else {
            false
        }
    }
}