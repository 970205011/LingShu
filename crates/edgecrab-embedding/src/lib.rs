//! # EdgeCrab Embedding Service
//!
//! Text embedding module for vector search support.
//!
//! ## Architecture
//!
//! - **Cloud API** (priority): SiliconFlow, OpenAI, custom providers
//! - **Local fallback**: External embedding service (Ollama, LocalAI)
//! - **BM25 fallback**: When embedding disabled or failed
//!
//! ## Usage
//!
//! ```rust,ignore
//! use edgecrab_embedding::{EmbeddingService, EmbeddingConfig};
//!
//! let config = EmbeddingConfig::default();
//! let service = EmbeddingService::new(&config)?;
//!
//! // Embed text
//! let vectors = service.embed(&["hello world", "test text"]).await?;
//! ```

mod error;
mod config;
mod model;
mod cloud;
mod local;
mod service;

pub use error::{EmbeddingError, EmbeddingResult};
pub use config::{EmbeddingConfig, CloudEmbeddingConfig, LocalEmbeddingConfig};
pub use model::EmbeddingModel;
pub use service::EmbeddingService;