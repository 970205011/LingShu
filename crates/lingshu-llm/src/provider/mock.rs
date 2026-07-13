use async_trait::async_trait;
use tokio::sync::mpsc::UnboundedSender;

use crate::traits::LLMProvider;
use crate::types::*;

/// Mock LLM provider，用于测试。
pub struct MockLlmProvider {
    name: String,
    model: String,
}

impl MockLlmProvider {
    pub fn new() -> Self {
        Self {
            name: "mock".to_string(),
            model: "mock-model".to_string(),
        }
    }

    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model = model.into();
        self
    }
}

impl Default for MockLlmProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl LLMProvider for MockLlmProvider {
    fn name(&self) -> &str {
        &self.name
    }

    fn model(&self) -> &str {
        &self.model
    }

    fn max_context_length(&self) -> usize {
        128_000
    }

    fn default_max_output_tokens(&self) -> Option<usize> {
        Some(4096)
    }

    fn supports_function_calling(&self) -> bool {
        true
    }

    async fn chat(
        &self,
        _messages: &[ChatMessage],
        _options: Option<&CompletionOptions>,
    ) -> crate::Result<LLMResponse> {
        Ok(LLMResponse::new(
            "This is a mock response from MockLlmProvider.",
            &self.model,
        ))
    }

    async fn chat_with_tools(
        &self,
        _messages: &[ChatMessage],
        _tools: &[ToolDefinition],
        _tool_choice: Option<ToolChoice>,
        _options: Option<&CompletionOptions>,
    ) -> crate::Result<LLMResponse> {
        Ok(LLMResponse::new(
            "This is a mock response with tools.",
            &self.model,
        ))
    }

    async fn chat_streaming(
        &self,
        _messages: &[ChatMessage],
        _tools: Option<&[ToolDefinition]>,
        _tool_choice: Option<ToolChoice>,
        _options: Option<&CompletionOptions>,
        tx: UnboundedSender<StreamChunk>,
    ) -> crate::Result<()> {
        tx.send(StreamChunk::Content("mock ".to_string()))
            .map_err(|e| crate::error::LlmError::StreamError(e.to_string()))?;
        tx.send(StreamChunk::Content("streaming ".to_string()))
            .map_err(|e| crate::error::LlmError::StreamError(e.to_string()))?;
        tx.send(StreamChunk::Content("response".to_string()))
            .map_err(|e| crate::error::LlmError::StreamError(e.to_string()))?;
        tx.send(StreamChunk::Finished {
            reason: Some("stop".to_string()),
            usage: None,
        })
        .map_err(|e| crate::error::LlmError::StreamError(e.to_string()))?;
        Ok(())
    }
}

impl std::fmt::Debug for MockLlmProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MockLlmProvider")
            .field("name", &self.name)
            .field("model", &self.model)
            .finish()
    }
}
