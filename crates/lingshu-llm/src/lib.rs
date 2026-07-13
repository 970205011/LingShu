//! # lingshu-llm
//!
//! 统一的 LLM 调用抽象层，底层基于 `async-openai`。
//!
//! 只暴露一个通用 `openai` 提供商，通过配置 `base_url + api_key + model`
//! 连接任意 OpenAI 兼容节点。

pub mod client;
pub mod config;
pub mod discovery;
pub mod error;
pub mod fallback;
pub mod imagegen;
pub mod model_catalog;
pub mod provider;
pub mod traits;
pub mod types;

pub use client::*;
pub use config::*;
pub use discovery::*;
pub use error::*;
pub use fallback::*;
pub use imagegen::*;
pub use model_catalog::*;
pub use provider::*;
pub use traits::*;
pub use types::*;

/// Convenience re-export of core async-openai types used by callers.
pub use async_openai::types::{
    ChatCompletionResponseStream, CreateChatCompletionRequest,
    CreateChatCompletionRequestArgs, CreateChatCompletionResponse,
};

/// 兼容性重导出：旧的 `edgequake_llm::MockProvider` 用法迁移到 `MockLlmProvider`。
pub use provider::mock::MockLlmProvider;
