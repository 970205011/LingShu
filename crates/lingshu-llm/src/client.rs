use std::sync::Arc;

use crate::config::LlmConfig;
use crate::error::LlmError;
use crate::model_catalog::ModelCatalog;
use crate::provider::openai::OpenAiProvider;
use crate::traits::LLMProvider;

/// 从配置创建 LLM provider。
pub fn create_provider(mut config: LlmConfig) -> crate::Result<Arc<dyn LLMProvider>> {
    let provider_name = config.provider.as_str();

    if let Some(provider_config) = ModelCatalog::provider_config(provider_name) {
        if config.api_key_env.is_none() {
            config.api_key_env = provider_config.api_key_env;
        }
        if config.base_url.is_none() {
            config.base_url = provider_config.base_url;
        }
        Ok(Arc::new(OpenAiProvider::new(config)?))
    } else if provider_name == "openai-compatible" || config.base_url.is_some() {
        Ok(Arc::new(OpenAiProvider::new(config)?))
    } else {
        Err(LlmError::ProviderError(format!("unknown provider: {provider_name}")))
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
