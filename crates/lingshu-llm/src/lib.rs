//! # lingshu-llm
//!
//! 统一的 LLM 调用抽象层，底层基于 `async-openai`。
//!
//! ## Public API
//!
//! **Recommended**: Use the `ids` module for all external interactions:
//! ```rust
//! use lingshu_llm::ids::*;
//! ```
//!
//! ## Architecture
//!
//! ```text
//!   lingshu-llm
//!   ├── src/
//!   │   ├── ids/              — Public interface definitions (IDS)
//!   │   │   ├── client.rs     — LLM client contract
//!   │   │   ├── config.rs     — Configuration contract
//!   │   │   ├── model.rs      — Model catalog contract
//!   │   │   ├── types.rs      — Shared types contract
//!   │   │   └── traits.rs     — Core traits contract
//!   │   ├── client.rs         — Internal implementation
//!   │   ├── config.rs         — Internal implementation
//!   │   ├── discovery.rs      — Internal implementation
//!   │   ├── error.rs          — Internal implementation
//!   │   ├── fallback.rs       — Internal implementation
//!   │   ├── imagegen.rs       — Internal implementation
//!   │   ├── model_catalog.rs  — Internal implementation
//!   │   ├── model_cost_guard.rs — Internal implementation
//!   │   ├── pricing.rs        — Internal implementation
//!   │   ├── provider/         — Provider implementations
//!   │   ├── traits.rs         — Internal implementation
//!   │   ├── types.rs          — Internal implementation
//!   │   └── lib.rs            — Minimal entry point
//!   ├── tests/                — Acceptance tests
//!   └── README.md             — Module charter
//! ```

pub mod ids;

pub(crate) mod client;
pub(crate) mod config;
pub(crate) mod discovery;
pub(crate) mod error;
pub(crate) mod fallback;
pub(crate) mod imagegen;
pub(crate) mod model_catalog;
pub(crate) mod model_cost_guard;
pub(crate) mod pricing;
pub(crate) mod provider;
pub(crate) mod traits;
pub(crate) mod types;

pub(crate) use types::Result;

pub use ids::client::{create_provider, create_provider_for_model, create_provider_from_env};
pub use ids::config::LlmConfig;
pub use ids::imagegen::{GeneratedImage, ImageGenData, ImageGenResponse};
pub use ids::model::{
    ModelCatalog, ModelCard, ModelEntry, ModelCapabilities, ModelPricing, ModelsConfig,
    ResolvedModelSpec, estimate_cost, get_pricing, expensive_model_warning,
};
pub use ids::testutils::{FallbackConfig, MockProvider, OpenAiProvider};
pub use ids::types::{
    ChatMessage, CompletionOptions, FunctionCall, ImageData, LLMResponse, MessageRole,
    StreamChunk, ToolCall, ToolChoice, ToolDefinition, Usage,
};
pub use ids::traits::LLMProvider;
