//! Embedding service with automatic fallback

use std::sync::Arc;

use tracing::{debug, warn};

use crate::http::HttpEmbedding;
use crate::{EmbeddingConfig, EmbeddingError, EmbeddingModel, EmbeddingResult};

/// Embedding service with primary and fallback providers
pub struct EmbeddingService {
    /// Primary provider
    primary: Option<Arc<dyn EmbeddingModel>>,

    /// Fallback provider (optional, inherits model/dimension from primary)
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

        // Create primary provider
        let primary: Option<Arc<dyn EmbeddingModel>> = match HttpEmbedding::new(&config.primary) {
            Ok(embedding) => Some(Arc::new(embedding)),
            Err(e) => {
                warn!("Failed to create primary embedding: {}", e);
                None
            }
        };

        // Create fallback provider (if configured)
        let fallback: Option<Arc<dyn EmbeddingModel>> = 
            if let Some(fallback_config) = config.build_fallback_provider_config() {
                if config.has_fallback() {
                    match HttpEmbedding::new(&fallback_config) {
                        Ok(embedding) => Some(Arc::new(embedding)),
                        Err(e) => {
                            warn!("Failed to create fallback embedding: {}", e);
                            None
                        }
                    }
                } else {
                    None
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
    /// Priority: Primary → Fallback → Error (caller should fallback to BM25)
    pub async fn embed(&self, texts: &[String]) -> EmbeddingResult<Vec<Vec<f32>>> {
        if !self.enabled {
            return Err(EmbeddingError::Disabled);
        }

        if texts.is_empty() {
            return Ok(Vec::new());
        }

        // Try primary first
        if let Some(primary) = &self.primary {
            debug!("Trying primary embedding for {} texts", texts.len());

            match primary.embed(texts).await {
                Ok(vectors) => {
                    debug!("Primary embedding successful");
                    return Ok(vectors);
                }
                Err(e) => {
                    warn!("Primary embedding failed: {}, trying fallback", e);
                }
            }
        }

        // Try fallback
        if let Some(fallback) = &self.fallback {
            debug!("Trying fallback embedding for {} texts", texts.len());

            match fallback.embed(texts).await {
                Ok(vectors) => {
                    debug!("Fallback embedding successful");
                    return Ok(vectors);
                }
                Err(e) => {
                    warn!("Fallback embedding failed: {}", e);
                }
            }
        }

        // All providers failed, caller should fallback to BM25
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

    /// Get fallback model name (same as primary, inherited)
    pub fn fallback_model_name(&self) -> Option<&str> {
        self.fallback.as_ref().map(|f| f.model_name())
    }

    /// Check if primary provider is available
    pub async fn primary_available(&self) -> bool {
        if let Some(primary) = &self.primary {
            primary.is_available().await
        } else {
            false
        }
    }

    /// Check if fallback provider is available
    pub async fn fallback_available(&self) -> bool {
        if let Some(fallback) = &self.fallback {
            fallback.is_available().await
        } else {
            false
        }
    }
}