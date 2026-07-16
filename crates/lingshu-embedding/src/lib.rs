#![allow(dead_code)]

//! # Lingshu Embedding Service
//!
//! Text embedding module for vector search support.
//!
//! ## Architecture
//!
//! ```text
//!   lingshu-embedding
//!   ├── src/
//!   │   ├── ids/           — Public interface definitions (IDS)
//!   │   │   ├── mod.rs     — IDS exports
//!   │   │   ├── model.rs   — EmbeddingModel trait
//!   │   │   ├── service.rs — EmbeddingService struct
//!   │   │   ├── config.rs  — Configuration types
//!   │   │   └── error.rs   — Error types
//!   │   ├── app/           — Internal implementation
//!   │   │   ├── mod.rs
//!   │   │   ├── http_embedding.rs — HTTP provider implementation
//!   │   │   └── service_impl.rs   — Service methods implementation
//!   │   └── lib.rs         — Minimal entry point (pub use only)
//!   ├── tests/             — Acceptance tests
//!   └── README.md          — Module charter
//! ```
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
//!     api_key: null
//! ```
//!
//! **Note**: Fallback inherits `model`, `dimension`, and `api_style` from primary.

pub mod ids;
pub(crate) mod app;

pub use ids::*;