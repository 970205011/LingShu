use async_trait::async_trait;
use futures::Stream;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc::UnboundedSender;

use crate::traits::LLMProvider;
use crate::types::*;

#[derive(Debug, Clone)]
pub struct MockResponse {
    pub content: String,
    pub tool_calls: Vec<ToolCall>,
}

pub struct MockProvider {
    name: String,
    model: String,
    responses: Arc<Mutex<Vec<MockResponse>>>,
}

impl MockProvider {
    pub fn new() -> Self {
        Self {
            name: "mock".to_string(),
            model: "mock-model".to_string(),
            responses: Arc::new(Mutex::new(vec![])),
        }
    }

    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model = model.into();
        self
    }

    pub fn add_response(&self, content: impl Into<String>) {
        self.responses.lock().unwrap().push(MockResponse {
            content: content.into(),
            tool_calls: vec![],
        });
    }
}

impl Default for MockProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl LLMProvider for MockProvider {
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
        let mut responses = self.responses.lock().unwrap();
        if let Some(response) = responses.pop() {
            Ok(LLMResponse::new(&response.content, &self.model))
        } else {
            Ok(LLMResponse::new(
                "This is a mock response from MockProvider.",
                &self.model,
            ))
        }
    }

    async fn chat_with_tools(
        &self,
        _messages: &[ChatMessage],
        _tools: &[ToolDefinition],
        _tool_choice: Option<ToolChoice>,
        _options: Option<&CompletionOptions>,
    ) -> crate::Result<LLMResponse> {
        let mut responses = self.responses.lock().unwrap();
        if let Some(response) = responses.pop() {
            let mut result = LLMResponse::new(&response.content, &self.model);
            result.tool_calls = response.tool_calls;
            Ok(result)
        } else {
            Ok(LLMResponse::new(
                "This is a mock response with tools.",
                &self.model,
            ))
        }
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
            ttft_ms: None,
        })
        .map_err(|e| crate::error::LlmError::StreamError(e.to_string()))?;
        Ok(())
    }

    async fn chat_with_tools_stream(
        &self,
        _messages: &[ChatMessage],
        _tools: &[ToolDefinition],
        _tool_choice: Option<ToolChoice>,
        _options: Option<&CompletionOptions>,
    ) -> crate::Result<std::pin::Pin<Box<dyn Stream<Item = crate::Result<StreamChunk>> + Send>>> {
        let chunks = vec![
            Ok(StreamChunk::Content("mock ".to_string())),
            Ok(StreamChunk::Content("streaming ".to_string())),
            Ok(StreamChunk::Content("response".to_string())),
            Ok(StreamChunk::Finished {
                reason: Some("stop".to_string()),
                usage: None,
                ttft_ms: None,
            }),
        ];
        Ok(Box::pin(futures::stream::iter(chunks)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_provider_basic() {
        let provider = MockProvider::new();
        assert_eq!(provider.name(), "mock");
        assert_eq!(provider.model(), "mock-model");
        assert!(provider.supports_streaming());
        assert!(provider.supports_function_calling());
    }

    #[test]
    fn mock_provider_with_model() {
        let provider = MockProvider::new().with_model("gpt-4o-mini");
        assert_eq!(provider.model(), "gpt-4o-mini");
    }

    #[test]
    fn mock_provider_chat() {
        let provider = MockProvider::new();
        let messages = vec![ChatMessage::user("Hello")];
        let response = tokio_test::block_on(provider.chat(&messages, None)).unwrap();
        assert!(!response.content.is_empty());
    }
}

impl std::fmt::Debug for MockProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MockProvider")
            .field("name", &self.name)
            .field("model", &self.model)
            .finish()
    }
}
