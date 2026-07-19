use std::sync::Arc;

use lingshu_llm::{LLMProvider, LlmConfig, create_provider};

/// Create a provider for an explicit provider/model target.
///
/// Only `openai-compatible` is supported now. The provider/model string is
/// ignored; callers should configure `base_url`, `api_key_env`, and `model`
/// via environment variables or `LlmConfig`.
pub fn create_provider_for_model(
    provider_name: &str,
    model_name: &str,
) -> Result<Arc<dyn LLMProvider>, String> {
    let mut config = LlmConfig::from_env();
    config.provider = provider_name.to_string();
    config.model = model_name.to_string();
    create_provider(config).map_err(|e| e.to_string())
}

/// Create a copilot provider is no longer supported; returns an error.
pub fn create_copilot_provider_for_model(
    _model_name: &str,
    _supports_vision: bool,
) -> Result<Arc<dyn LLMProvider>, String> {
    Err("GitHub Copilot provider has been removed. Use an openai-compatible endpoint instead.".into())
}
