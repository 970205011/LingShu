//! Error types for embedding service

use thiserror::Error;

/// Embedding operation errors
#[derive(Debug, Error)]
pub enum EmbeddingError {
    /// Embedding service disabled in config
    #[error("Embedding service is disabled")]
    Disabled,

    /// Cloud API request failed
    #[error("Cloud embedding API error: {0}")]
    CloudApi(String),

    /// Local embedding service failed
    #[error("Local embedding service error: {0}")]
    LocalService(String),

    /// Configuration error
    #[error("Configuration error: {0}")]
    Config(String),

    /// Invalid input
    #[error("Invalid input: {0}")]
    InvalidInput(String),

    /// Network error
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),

    /// JSON parsing error
    #[error("JSON parsing error: {0}")]
    Json(#[from] serde_json::Error),

    /// No embedding providers available
    #[error("No embedding providers available (both cloud and local failed)")]
    NoProviders,

    /// Vector dimension mismatch
    #[error("Vector dimension mismatch: expected {expected}, got {actual}")]
    DimensionMismatch {
        expected: usize,
        actual: usize,
    },
}

/// Result type for embedding operations
pub type EmbeddingResult<T> = Result<T, EmbeddingError>;