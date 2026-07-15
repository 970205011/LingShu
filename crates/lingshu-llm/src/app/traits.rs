use async_trait::async_trait;
use futures::Stream;
use tokio::sync::mpsc::UnboundedSender;

use crate::app::types::{ChatMessage, CompletionOptions, LLMResponse, StreamChunk, ToolChoice, ToolDefinition};

/// LLM 提供商抽象。
#[async_trait]
pub trait LLMProvider: Send + Sync {
    /// 提供商名称。
    fn name(&self) -> &str;

    /// 当前模型名称。
    fn model(&self) -> &str;

    /// 最大上下文长度。
    fn max_context_length(&self) -> usize {
        128_000
    }

    /// 默认最大输出 token 数。
    fn default_max_output_tokens(&self) -> Option<usize> {
        None
    }

    /// 是否支持流式工具调用。
    fn supports_tool_streaming(&self) -> bool {
        false
    }

    /// 是否支持函数调用。
    fn supports_function_calling(&self) -> bool {
        true
    }

    /// 是否支持流式响应。
    fn supports_streaming(&self) -> bool {
        true
    }

    /// 是否支持 JSON 模式。
    fn supports_json_mode(&self) -> bool {
        false
    }

    /// 简单文本补全。
    async fn complete(&self, prompt: &str) -> crate::Result<LLMResponse> {
        self.chat(&[ChatMessage::user(prompt)], None).await
    }

    /// 带选项的文本补全。
    async fn complete_with_options(
        &self,
        prompt: &str,
        options: &CompletionOptions,
    ) -> crate::Result<LLMResponse> {
        self.chat_with_options(&[ChatMessage::user(prompt)], None, None, Some(options)).await
    }

    /// 对话补全。
    async fn chat(
        &self,
        messages: &[ChatMessage],
        options: Option<&CompletionOptions>,
    ) -> crate::Result<LLMResponse>;

    /// 带工具的对话补全。
    async fn chat_with_tools(
        &self,
        _messages: &[ChatMessage],
        _tools: &[ToolDefinition],
        _tool_choice: Option<ToolChoice>,
        _options: Option<&CompletionOptions>,
    ) -> crate::Result<LLMResponse> {
        Err(crate::error::LlmError::NotSupported("tool calling not supported".to_string()))
    }

    /// 带选项的对话补全。
    async fn chat_with_options(
        &self,
        messages: &[ChatMessage],
        tools: Option<&[ToolDefinition]>,
        tool_choice: Option<ToolChoice>,
        options: Option<&CompletionOptions>,
    ) -> crate::Result<LLMResponse> {
        match tools {
            Some(tools) => self.chat_with_tools(messages, tools, tool_choice, options).await,
            None => self.chat(messages, options).await,
        }
    }

    /// 流式对话补全。
    async fn chat_streaming(
        &self,
        _messages: &[ChatMessage],
        _tools: Option<&[ToolDefinition]>,
        _tool_choice: Option<ToolChoice>,
        _options: Option<&CompletionOptions>,
        _tx: UnboundedSender<StreamChunk>,
    ) -> crate::Result<()> {
        Err(crate::error::LlmError::NotSupported("streaming not supported".to_string()))
    }

    /// 流式对话补全（返回 Stream）。
    async fn chat_with_tools_stream(
        &self,
        _messages: &[ChatMessage],
        _tools: &[ToolDefinition],
        _tool_choice: Option<ToolChoice>,
        _options: Option<&CompletionOptions>,
    ) -> crate::Result<std::pin::Pin<Box<dyn Stream<Item = crate::Result<StreamChunk>> + Send>>> {
        Err(crate::error::LlmError::NotSupported("streaming not supported".to_string()))
    }
}

