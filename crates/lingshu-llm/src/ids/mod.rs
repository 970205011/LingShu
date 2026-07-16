//! # IDS (Interface Definition Schema)
//!
//! This module defines the **public interface** for the lingshu-llm crate.
//! All external consumers should only use types and functions exported from here.
//!
//! ## Organization
//!
//! IDS modules are organized by **business domain**, not by implementation technology.
//! - `client.rs` - LLM client interface
//! - `config.rs` - Configuration interface
//! - `model.rs` - Model catalog and pricing interface
//! - `types.rs` - Shared types
//! - `traits.rs` - Core traits

pub use self::client::{create_provider, create_provider_for_model, create_provider_from_env};
pub use self::config::LlmConfig;
pub use self::imagegen::{GeneratedImage, ImageGenData, ImageGenResponse};
pub use self::internal::{CachePromptConfig, LlmError, ModelDiscovery, apply_cache_control};
pub use self::model::{
    CatalogData, CostResult, CostSource, CostStatus, ExpensiveModelWarning, INPUT_COST_WARNING_THRESHOLD,
    ModelCatalog, ModelCard, ModelCapabilities, ModelEntry, ModelPricing, ModelTier,
    ModelsConfig, OUTPUT_COST_WARNING_THRESHOLD, PricingEntry, PricingPair, ProviderEntry,
    ResolvedModelSpec, CanonicalUsage, estimate_cost, expensive_model_warning, get_pricing, is_expensive_pricing,
};
pub use self::types::{
    CacheControl, ChatMessage, CompletionOptions, FunctionCall, ImageData, LLMResponse, MessageRole,
    StreamChunk, StreamUsage, ToolCall, ToolChoice, ToolDefinition, Usage,
    tool_call_from_types, tool_call_to_types,
};
pub use self::traits::LLMProvider;

pub mod client;
pub mod config;
pub mod imagegen;
pub mod internal;
pub mod model;
pub mod types;
pub mod traits;