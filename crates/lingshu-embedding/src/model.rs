//! Embedding model trait definition

use async_trait::async_trait;

use crate::EmbeddingResult;

/// Embedding model interface
#[async_trait]
pub trait EmbeddingModel: Send + Sync {
    /// Embed a batch of texts into vectors
    ///
    /// # Arguments
    /// * `texts` - Texts to embed
    ///
    /// # Returns
    /// * `Vec<Vec<f32>>` - Vector for each input text
    async fn embed(&self, texts: &[String]) -> EmbeddingResult<Vec<Vec<f32>>>;

    /// Get the dimension of embedding vectors
    fn dimension(&self) -> usize;

    /// Get model name
    fn model_name(&self) -> &str;

    /// Check if the model is available
    async fn is_available(&self) -> bool {
        true
    }
}