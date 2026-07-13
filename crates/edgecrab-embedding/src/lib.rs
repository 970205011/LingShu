//! # EdgeCrab Embedding Service
//!
//! Text embedding module for vector search support.
//!
//! ## Architecture
//!
//! - **Primary service**: Cloud API or local service (user configured)
//! - **Fallback service**: Backup provider (inherits model/dimension from primary)
//! - **BM25 fallback**: When embedding disabled or all providers failed
//!
//! ## Configuration
//!
//! ```yaml
//! embedding:
//!   enabled: true
//!   primary:
//!     endpoint: "https://api.siliconflow.cn/v1/embeddings"
//!     model: "BAAI/bge-reranker-v2-m3"
//!     api_key: "${SILICONFLOW_API_KEY}"
//!     dimension: 1024
//!     api_style: "openai"
//!   fallback:
//!     enabled: true
//!     endpoint: "http://localhost:11434/api/embeddings"
//!     api_key: null  # local doesn't need
//! ```
//!
//! **Note**: Fallback inherits `model`, `dimension`, and `api_style` from primary
//! to ensure vector consistency.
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
mod http;
mod service;

pub use error::{EmbeddingError, EmbeddingResult};
pub use config::{EmbeddingConfig, EmbeddingProviderConfig, FallbackConfig};
pub use model::EmbeddingModel;
pub use service::EmbeddingService;