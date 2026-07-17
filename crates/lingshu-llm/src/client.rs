use std::sync::Arc;

use crate::config::LlmConfig;
use crate::error::LlmError;
use crate::provider::openai::OpenAiProvider;
use crate::traits::LLMProvider;

/// 从配置创建 LLM provider。
pub fn create_provider(config: LlmConfig) -> crate::Result<Arc<dyn LLMProvider>> {
    match config.provider.as_str() {
        "openai" | "openai-compatible" | "openai_compatible" | "openrouter" => {
            Ok(Arc::new(OpenAiProvider::new(config)?))
        }
        other => Err(LlmError::ProviderError(format!("unknown provider: {other}"))),
    }
}

/// 从环境变量自动创建 LLM provider。
///
/// 尝试使用 `OPENAI_BASE_URL` + `OPENAI_API_KEY` + 默认模型。
pub fn create_provider_from_env() -> crate::Result<Arc<dyn LLMProvider>> {
    create_provider(LlmConfig::from_env())
}

/// 创建指定模型和 provider 的 provider。
pub fn create_provider_for_model(provider_name: &str, model_name: &str) -> crate::Result<Arc<dyn LLMProvider>> {
    let config = LlmConfig {
        provider: provider_name.to_string(),
        model: model_name.to_string(),
        ..Default::default()
    };
    create_provider(config)
}
