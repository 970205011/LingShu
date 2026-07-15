//! # Embedding Error IDS
//!
//! Error types for embedding service.
//!
//! This module defines the **business contract** for embedding errors.
//! Implementation details live in `app/`.

use thiserror::Error;

pub type EmbeddingResult<T> = Result<T, EmbeddingError>;

#[derive(Debug, Error)]
pub enum EmbeddingError {
    #[error("embedding service is disabled")]
    Disabled,

    #[error("no embedding providers configured")]
    NoProviders,

    #[error("cloud API error: {0}")]
    CloudApi(String),

    #[error("local service error: {0}")]
    LocalService(String),

    #[error("network error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("configuration error: {0}")]
    Config(String),

    #[error("dimension mismatch: expected {expected}, got {actual}")]
    DimensionMismatch { expected: usize, actual: usize },

    #[error("invalid API key")]
    InvalidApiKey,
}