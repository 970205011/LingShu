#![allow(dead_code)]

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

pub type Result<T> = std::result::Result<T, LlmError>;

pub use ids::client::{create_provider, create_provider_for_model, create_provider_from_env};
pub use ids::config::LlmConfig;
pub use ids::imagegen::{GeneratedImage, ImageGenData, ImageGenResponse};
pub use ids::internal::{CachePromptConfig, LlmError, MockProvider, ModelDiscovery, apply_cache_control};
pub use ids::model::{
    CatalogData, CostResult, CostSource, CostStatus, ExpensiveModelWarning, INPUT_COST_WARNING_THRESHOLD,
    ModelCatalog, ModelCard, ModelCapabilities, ModelEntry, ModelPricing, ModelTier,
    ModelsConfig, OUTPUT_COST_WARNING_THRESHOLD, PricingEntry, PricingPair, ProviderEntry,
    ResolvedModelSpec, CanonicalUsage, estimate_cost, expensive_model_warning, get_pricing, is_expensive_pricing,
};
pub use ids::types::{
    CacheControl, ChatMessage, CompletionOptions, FunctionCall, ImageData, LLMResponse, MessageRole,
    StreamChunk, StreamUsage, ToolCall, ToolChoice, ToolDefinition, Usage,
    tool_call_from_types, tool_call_to_types,
};
pub use ids::traits::LLMProvider;
