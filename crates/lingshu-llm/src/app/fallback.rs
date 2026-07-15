use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use futures::Stream;
use tokio::sync::mpsc::UnboundedSender;
use tokio::time::sleep;
use tracing::{debug, warn};

use crate::app::config::LlmConfig;
use crate::app::error::LlmError;
use crate::provider::openai::OpenAiProvider;
use crate::app::traits::LLMProvider;
use crate::app::types::{ChatMessage, CompletionOptions, LLMResponse, StreamChunk, ToolChoice, ToolDefinition};

/// 带 fallback 的 provider。
pub struct FallbackProvider {
    primary: Arc<dyn LLMProvider>,
    fallbacks: Vec<Arc<dyn LLMProvider>>,
    primary_model: String,
    fallback_models: Vec<String>,
}

impl FallbackProvider {
    pub fn new(config: LlmConfig) -> crate::Result<Self> {
        let primary = Arc::new(OpenAiProvider::new(config.clone())?);
        let primary_model = config.model.clone();
        let mut fallbacks = vec![];
        let mut fallback_models = vec![];

        for fb in &config.fallback {
            let fb_config = LlmConfig {
                provider: "openai".to_string(),
                model: fb.model.clone(),
                base_url: fb.base_url.clone(),
                api_key_env: fb.api_key_env.clone(),
                api_key: fb.api_key.clone(),
                timeout_seconds: config.timeout_seconds,
                max_retries: config.max_retries,
                ..Default::default()
            };
            fallbacks.push(Arc::new(OpenAiProvider::new(fb_config)?) as Arc<dyn LLMProvider>);
            fallback_models.push(fb.model.clone());
        }

        Ok(Self {
            primary,
            fallbacks,
            primary_model,
            fallback_models,
        })
    }

    fn providers(&self) -> Vec<Arc<dyn LLMProvider>> {
        let mut all = vec![self.primary.clone()];
        all.extend(self.fallbacks.iter().cloned());
        all
    }

    async fn try_providers<T, Fut>(
        &self,
        operation: impl Fn(Arc<dyn LLMProvider>) -> Fut,
    ) -> crate::Result<T>
    where
        Fut: std::future::Future<Output = crate::Result<T>>,
    {
        let providers = self.providers();
        let mut last_error = None;

        for (idx, provider) in providers.into_iter().enumerate() {
            match operation(provider).await {
                Ok(result) => {
                    if idx > 0 {
                        debug!("fallback model succeeded after {} retries", idx);
                    }
                    return Ok(result);
                }
                Err(e) => {
                    warn!(provider = %self.provider_name(idx), error = %e, "provider failed");
                    last_error = Some(e);
                }
            }
            sleep(Duration::from_millis(200)).await;
        }

        Err(last_error.unwrap_or_else(|| LlmError::ProviderError("all providers failed".to_string())))
    }

    fn provider_name(&self, idx: usize) -> &str {
        if idx == 0 {
            &self.primary_model
        } else {
            self.fallback_models.get(idx - 1).map(|s| s.as_str()).unwrap_or("unknown")
        }
    }
}

#[async_trait]
impl LLMProvider for FallbackProvider {
    fn name(&self) -> &str {
        "fallback"
    }

    fn model(&self) -> &str {
        &self.primary_model
    }

    fn max_context_length(&self) -> usize {
        self.primary.max_context_length()
    }

    fn default_max_output_tokens(&self) -> Option<usize> {
        self.primary.default_max_output_tokens()
    }

    fn supports_function_calling(&self) -> bool {
        self.primary.supports_function_calling()
    }

    async fn complete(&self, prompt: &str) -> crate::Result<LLMResponse> {
        self.try_providers(|p| async move { p.complete(prompt).await }).await
    }

    async fn complete_with_options(
        &self,
        prompt: &str,
        options: &CompletionOptions,
    ) -> crate::Result<LLMResponse> {
        self.try_providers(|p| {
            let prompt = prompt.to_string();
            async move { p.complete_with_options(&prompt, options).await }
        })
        .await
    }

    async fn chat(
        &self,
        messages: &[ChatMessage],
        options: Option<&CompletionOptions>,
    ) -> crate::Result<LLMResponse> {
        let messages = messages.to_vec();
        self.try_providers(|p| {
            let messages = messages.clone();
            async move { p.chat(&messages, options).await }
        })
        .await
    }

    async fn chat_with_tools(
        &self,
        messages: &[ChatMessage],
        tools: &[ToolDefinition],
        tool_choice: Option<ToolChoice>,
        options: Option<&CompletionOptions>,
    ) -> crate::Result<LLMResponse> {
        let messages = messages.to_vec();
        let tools = tools.to_vec();
        let tool_choice = tool_choice.clone();
        self.try_providers(|p| {
            let messages = messages.clone();
            let tools = tools.clone();
            let tool_choice = tool_choice.clone();
            async move { p.chat_with_tools(&messages, &tools, tool_choice, options).await }
        })
        .await
    }

    async fn chat_streaming(
        &self,
        messages: &[ChatMessage],
        tools: Option<&[ToolDefinition]>,
        tool_choice: Option<ToolChoice>,
        options: Option<&CompletionOptions>,
        tx: UnboundedSender<StreamChunk>,
    ) -> crate::Result<()> {
        let messages = messages.to_vec();
        let tools = tools.map(|t| t.to_vec());
        let tool_choice = tool_choice.clone();
        self.try_providers(|p| {
            let messages = messages.clone();
            let tools = tools.clone();
            let tool_choice = tool_choice.clone();
            let tx = tx.clone();
            async move { p.chat_streaming(&messages, tools.as_deref(), tool_choice, options, tx).await }
        })
        .await
    }

    async fn chat_with_tools_stream(
        &self,
        messages: &[ChatMessage],
        tools: &[ToolDefinition],
        tool_choice: Option<ToolChoice>,
        options: Option<&CompletionOptions>,
    ) -> crate::Result<std::pin::Pin<Box<dyn Stream<Item = crate::Result<StreamChunk>> + Send>>> {
        let messages = messages.to_vec();
        let tools = tools.to_vec();

        match self.primary.chat_with_tools_stream(&messages, &tools, tool_choice.clone(), options).await {
            Ok(stream) => Ok(stream),
            Err(e) => {
                warn!(provider = %self.primary_model, error = %e, "primary provider failed");
                for (idx, fallback) in self.fallbacks.iter().enumerate() {
                    sleep(Duration::from_millis(200)).await;
                    match fallback.chat_with_tools_stream(&messages, &tools, tool_choice.clone(), options).await {
                        Ok(stream) => {
                            debug!("fallback model succeeded after {} retries", idx + 1);
                            return Ok(stream);
                        }
                        Err(e) => {
                            warn!(provider = %self.fallback_models[idx], error = %e, "fallback provider failed");
                        }
                    }
                }
                Err(e)
            }
        }
    }
}

/// 从配置创建 provider，如果配置了 fallback 则使用 FallbackProvider。
pub fn create_provider_with_fallback(config: LlmConfig) -> crate::Result<Arc<dyn LLMProvider>> {
    if config.fallback.is_empty() {
        Ok(Arc::new(OpenAiProvider::new(config)?))
    } else {
        Ok(Arc::new(FallbackProvider::new(config)?))
    }
}
