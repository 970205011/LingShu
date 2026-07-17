//! # Embedding Model IDS
//!
//! Core trait definition for embedding models.
//!
//! This module defines the **business contract** for all embedding providers.
//! Implementation details live in `app/`.

use async_trait::async_trait;

use crate::ids::error::EmbeddingResult;

#[async_trait]
pub trait EmbeddingModel: Send + Sync {
    async fn embed(&self, texts: &[String]) -> EmbeddingResult<Vec<Vec<f32>>>;

    fn dimension(&self) -> usize;

    fn model_name(&self) -> &str;

    async fn is_available(&self) -> bool {
        true
    }
}