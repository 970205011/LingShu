//! # Embedding Service IDS
//!
//! Embedding service with automatic fallback.
//!
//! This module defines the **business contract** for the embedding service.
//! Implementation details live in `app/`.

use std::sync::Arc;

use crate::ids::model::EmbeddingModel;

pub struct EmbeddingService {
    pub primary: Option<Arc<dyn EmbeddingModel>>,
    pub fallback: Option<Arc<dyn EmbeddingModel>>,
    pub enabled: bool,
}