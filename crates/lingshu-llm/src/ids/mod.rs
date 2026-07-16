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
pub use self::model::{
    ModelCatalog, ModelCard, ModelEntry, ModelCapabilities, ModelPricing, ModelsConfig,
    ResolvedModelSpec, estimate_cost, get_pricing, expensive_model_warning,
};
pub use self::testutils::{FallbackConfig, MockProvider, OpenAiProvider};
pub use self::types::{
    ChatMessage, CompletionOptions, FunctionCall, ImageData, LLMResponse, MessageRole,
    StreamChunk, ToolCall, ToolChoice, ToolDefinition, Usage,
};
pub use self::traits::LLMProvider;

pub mod client;
pub mod config;
pub mod imagegen;
pub mod model;
pub mod testutils;
pub mod types;
pub mod traits;