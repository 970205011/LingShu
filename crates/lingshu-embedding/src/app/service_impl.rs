//! Embedding service implementation

use std::sync::Arc;

use tracing::{debug, warn};

use crate::app::http_embedding::HttpEmbedding;
use crate::ids::config::EmbeddingConfig;
use crate::ids::error::{EmbeddingError, EmbeddingResult};
use crate::ids::model::EmbeddingModel;
use crate::ids::service::EmbeddingService;

impl EmbeddingService {
    pub fn new(config: &EmbeddingConfig) -> EmbeddingResult<Self> {
        if !config.enabled {
            return Ok(Self {
                primary: None,
                fallback: None,
                enabled: false,
            });
        }

        let primary: Option<Arc<dyn EmbeddingModel>> = match HttpEmbedding::new(&config.primary) {
            Ok(embedding) => Some(Arc::new(embedding)),
            Err(e) => {
                warn!("Failed to create primary embedding: {}", e);
                None
            }
        };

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

        if primary.is_none() && fallback.is_none() {
            return Err(EmbeddingError::NoProviders);
        }

        Ok(Self {
            primary,
            fallback,
            enabled: true,
        })
    }

    pub async fn embed(&self, texts: &[String]) -> EmbeddingResult<Vec<Vec<f32>>> {
        if !self.enabled {
            return Err(EmbeddingError::Disabled);
        }

        if texts.is_empty() {
            return Ok(Vec::new());
        }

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

        Err(EmbeddingError::NoProviders)
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn dimension(&self) -> Option<usize> {
        self.primary.as_ref().map(|p| p.dimension())
            .or_else(|| self.fallback.as_ref().map(|f| f.dimension()))
    }

    pub fn primary_model_name(&self) -> Option<&str> {
        self.primary.as_ref().map(|p| p.model_name())
    }

    pub fn fallback_model_name(&self) -> Option<&str> {
        self.fallback.as_ref().map(|f| f.model_name())
    }

    pub async fn primary_available(&self) -> bool {
        if let Some(primary) = &self.primary {
            primary.is_available().await
        } else {
            false
        }
    }

    pub async fn fallback_available(&self) -> bool {
        if let Some(fallback) = &self.fallback {
            fallback.is_available().await
        } else {
            false
        }
    }
}