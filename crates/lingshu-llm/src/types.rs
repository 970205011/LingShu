//! LLM 类型定义。

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// 角色。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MessageRole {
    #[default]
    System,
    User,
    Assistant,
    Tool,
}

/// 模型类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModelType {
    Llm,
    Embedding,
    Multimodal,
    ImageGeneration,
}

/// 图片数据。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ImageData {
    pub base64: String,
    pub mime_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl ImageData {
    pub fn new(base64: impl Into<String>, mime_type: impl Into<String>) -> Self {
        Self {
            base64: base64.into(),
            mime_type: mime_type.into(),
            url: None,
            detail: None,
        }
    }

    pub fn from_url(url: impl Into<String>) -> Self {
        Self {
            base64: String::new(),
            mime_type: "image/*".to_string(),
            url: Some(url.into()),
            detail: None,
        }
    }

    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

/// 单条聊天消息。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: MessageRole,
    #[serde(default)]
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub tool_calls: Vec<ToolCall>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<ImageData>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<CacheControl>,
}

impl ChatMessage {
    pub fn system(text: impl Into<String>) -> Self {
        Self {
            role: MessageRole::System,
            content: text.into(),
            ..Default::default()
        }
    }

    pub fn user(text: impl Into<String>) -> Self {
        Self {
            role: MessageRole::User,
            content: text.into(),
            ..Default::default()
        }
    }

    pub fn user_with_images(text: impl Into<String>, images: Vec<ImageData>) -> Self {
        Self {
            role: MessageRole::User,
            content: text.into(),
            images: Some(images),
            ..Default::default()
        }
    }

    pub fn assistant(text: impl Into<String>) -> Self {
        Self {
            role: MessageRole::Assistant,
            content: text.into(),
            ..Default::default()
        }
    }

    pub fn assistant_with_tools(text: impl Into<String>, tool_calls: Vec<ToolCall>) -> Self {
        Self {
            role: MessageRole::Assistant,
            content: text.into(),
            tool_calls,
            ..Default::default()
        }
    }

    pub fn tool_result(tool_call_id: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            role: MessageRole::Tool,
            content: text.into(),
            tool_call_id: Some(tool_call_id.into()),
            ..Default::default()
        }
    }
}

/// 工具调用。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub call_type: Option<String>,
    pub function: FunctionCall,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thought_signature: Option<String>,
}

/// 函数调用。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FunctionCall {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<String>,
}

impl FunctionCall {
    pub fn parsed_arguments(&self) -> Option<Value> {
        self.arguments.as_ref().and_then(|s| serde_json::from_str(s).ok())
    }
}

#[derive(Debug, Clone)]
pub struct ToolCallDelta {
    pub id: String,
    pub index: usize,
    pub function_name: Option<String>,
    pub function_arguments: Option<String>,
}

/// 工具定义。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    #[serde(rename = "type")]
    pub tool_type: String,
    pub function: FunctionDefinition,
}

impl ToolDefinition {
    pub fn function(name: impl Into<String>, description: impl Into<String>, parameters: Value) -> Self {
        Self {
            tool_type: "function".to_string(),
            function: FunctionDefinition {
                name: name.into(),
                description: description.into(),
                parameters,
            },
        }
    }
}

/// 函数定义。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionDefinition {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

/// 工具选择。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolChoice {
    None,
    Auto,
    Required,
    #[serde(rename = "function")]
    Function { function: FunctionName },
}

impl ToolChoice {
    pub fn auto() -> Self {
        Self::Auto
    }

    pub fn none() -> Self {
        Self::None
    }

    pub fn required() -> Self {
        Self::Required
    }

    pub fn named(name: impl Into<String>) -> Self {
        Self::Function {
            function: FunctionName { name: name.into() },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionName {
    pub name: String,
}

/// 完成选项。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CompletionOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty", default)]
    pub extra: BTreeMap<String, Value>,
}

/// LLM 响应。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LLMResponse {
    pub content: String,
    pub reasoning: Option<String>,
    pub model: String,
    pub tool_calls: Vec<ToolCall>,
    pub usage: Option<Usage>,
    pub finish_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_hit_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_write_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking_content: Option<String>,
}

impl LLMResponse {
    pub fn new(content: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            model: model.into(),
            ..Default::default()
        }
    }

    pub fn has_tool_calls(&self) -> bool {
        !self.tool_calls.is_empty()
    }

    pub fn with_cache_hit_tokens(mut self, tokens: u32) -> Self {
        self.cache_hit_tokens = Some(tokens);
        self
    }

    pub fn with_cache_write_tokens(mut self, tokens: u32) -> Self {
        self.cache_write_tokens = Some(tokens);
        self
    }

    pub fn with_thinking_tokens(mut self, tokens: u32) -> Self {
        self.thinking_tokens = Some(tokens);
        self
    }

    pub fn with_thinking_content(mut self, content: impl Into<String>) -> Self {
        self.thinking_content = Some(content.into());
        self
    }

    pub fn with_usage(mut self, prompt_tokens: u32, completion_tokens: u32) -> Self {
        self.usage = Some(Usage {
            prompt_tokens,
            completion_tokens,
            total_tokens: prompt_tokens + completion_tokens,
            ..Default::default()
        });
        self
    }

    /// 便捷访问 prompt token 数。
    pub fn prompt_tokens(&self) -> u32 {
        self.usage.as_ref().map(|u| u.prompt_tokens).unwrap_or(0)
    }

    /// 便捷访问 completion token 数。
    pub fn completion_tokens(&self) -> u32 {
        self.usage.as_ref().map(|u| u.completion_tokens).unwrap_or(0)
    }

    /// 便捷访问总 token 数。
    pub fn total_tokens(&self) -> u32 {
        self.usage.as_ref().map(|u| u.total_tokens).unwrap_or(0)
    }
}

/// 用量统计。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Usage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cached_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_hit_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_write_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking_tokens: Option<u32>,
}

/// 流式事件。
#[derive(Debug, Clone)]
pub enum StreamChunk {
    Content(String),
    ThinkingContent {
        text: String,
        tokens_used: Option<usize>,
        #[allow(dead_code)]
        model: Option<String>,
    },
    ToolCallDelta {
        index: usize,
        id: Option<String>,
        function_name: Option<String>,
        function_arguments: Option<String>,
        thought_signature: Option<String>,
    },
    PrefillProgress {
        progress: f32,
        #[allow(dead_code)]
        model: Option<String>,
    },
    Usage(StreamUsage),
    Finished {
        reason: Option<String>,
        usage: Option<StreamUsage>,
        ttft_ms: Option<u64>,
    },
}

/// 流式用量。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StreamUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cached_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_hit_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_write_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking_tokens: Option<u32>,
}

impl StreamUsage {
    pub fn new(prompt_tokens: u32, completion_tokens: u32) -> Self {
        Self {
            prompt_tokens,
            completion_tokens,
            total_tokens: prompt_tokens + completion_tokens,
            ..Default::default()
        }
    }

    pub fn with_cache_write_tokens(mut self, tokens: u32) -> Self {
        self.cache_write_tokens = Some(tokens);
        self
    }

    pub fn with_cache_hit_tokens(mut self, tokens: u32) -> Self {
        self.cache_hit_tokens = Some(tokens);
        self
    }

    pub fn with_thinking_tokens(mut self, tokens: u32) -> Self {
        self.thinking_tokens = Some(tokens);
        self
    }
}

/// 缓存控制。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CacheControl {
    Ephemeral,
    #[serde(untagged)]
    EphemeralTtl { ttl: String },
}

impl CacheControl {
    pub fn ephemeral() -> Self {
        Self::Ephemeral
    }

    pub fn ephemeral_ttl(ttl: impl Into<String>) -> Self {
        Self::EphemeralTtl { ttl: ttl.into() }
    }
}

/// 缓存配置。
#[derive(Debug, Clone, Default)]
pub struct CachePromptConfig {
    pub enabled: bool,
    pub ttl: Option<String>,
    pub cache_ttl: Option<String>,
    pub cache_system_prompt: bool,
}

/// 将缓存控制应用到消息列表。
///
/// 标准 OpenAI 兼容节点不支持 Anthropic 风格的 cache_control 扩展，
/// 因此此实现为空操作。支持缓存的 provider 应自行实现。
pub fn apply_cache_control(messages: &mut [ChatMessage], config: Option<&CachePromptConfig>) {
    if let Some(cfg) = config {
        for msg in messages.iter_mut() {
            if msg.role == MessageRole::System && cfg.cache_system_prompt {
                msg.cache_control = Some(CacheControl::ephemeral());
            }
        }
    }
}

/// 将内部 ToolDefinition 转换为 async-openai 的工具定义。
impl From<&ToolDefinition> for async_openai::types::ChatCompletionTool {
    fn from(tool: &ToolDefinition) -> Self {
        async_openai::types::ChatCompletionTool {
            r#type: async_openai::types::ChatCompletionToolType::Function,
            function: async_openai::types::FunctionObject {
                name: tool.function.name.clone(),
                description: Some(tool.function.description.clone()),
                parameters: Some(tool.function.parameters.clone()),
                strict: None,
            },
        }
    }
}

/// 将内部 ChatMessage 转换为 async-openai 的请求消息。
impl From<&ChatMessage> for async_openai::types::ChatCompletionRequestMessage {
    #[allow(deprecated)]
    fn from(msg: &ChatMessage) -> Self {
        use async_openai::types::*;
        use crate::types::MessageRole;
        match msg.role {
            MessageRole::System => ChatCompletionRequestMessage::System(
                ChatCompletionRequestSystemMessage {
                    content: ChatCompletionRequestSystemMessageContent::Text(
                        msg.content.clone(),
                    ),
                    name: msg.name.clone(),
                },
            ),
            MessageRole::User => ChatCompletionRequestMessage::User(
                ChatCompletionRequestUserMessage {
                    content: ChatCompletionRequestUserMessageContent::Text(
                        msg.content.clone(),
                    ),
                    name: msg.name.clone(),
                },
            ),
            MessageRole::Assistant => {
                let mut tool_calls_out = vec![];
                for tc in &msg.tool_calls {
                    tool_calls_out.push(ChatCompletionMessageToolCall {
                        id: tc.id.clone(),
                        r#type: ChatCompletionToolType::Function,
                        function: async_openai::types::FunctionCall {
                            name: tc.function.name.clone(),
                            arguments: tc.function.arguments.clone().unwrap_or_default(),
                        },
                    });
                }
                ChatCompletionRequestMessage::Assistant(
                    ChatCompletionRequestAssistantMessage {
                        content: Some(ChatCompletionRequestAssistantMessageContent::Text(
                            msg.content.clone(),
                        )),
                        name: msg.name.clone(),
                        tool_calls: Some(tool_calls_out),
                        refusal: None,
                        audio: None,
                        function_call: None,
                    },
                )
            }
            MessageRole::Tool => ChatCompletionRequestMessage::Tool(
                ChatCompletionRequestToolMessage {
                    content: ChatCompletionRequestToolMessageContent::Text(
                        msg.content.clone(),
                    ),
                    tool_call_id: msg.tool_call_id.clone().unwrap_or_default(),
                },
            ),
        }
    }
}

/// 从 async-openai 响应当中提取工具调用。
pub fn tool_calls_from_openai(calls: &[async_openai::types::ChatCompletionMessageToolCall]) -> Vec<ToolCall> {
    calls
        .iter()
        .map(|c| ToolCall {
            id: c.id.clone(),
            call_type: Some("function".to_string()),
            function: FunctionCall {
                name: c.function.name.clone(),
                arguments: Some(c.function.arguments.clone()),
            },
            thought_signature: None,
        })
        .collect()
}

/// 从 async-openai 用量转换为内部 Usage。
pub fn usage_from_openai(usage: Option<&async_openai::types::CompletionUsage>) -> Option<Usage> {
    usage.map(|u| Usage {
        prompt_tokens: u.prompt_tokens,
        completion_tokens: u.completion_tokens,
        total_tokens: u.total_tokens,
        cached_tokens: u.prompt_tokens_details.as_ref().and_then(|d| d.cached_tokens),
        cost_usd: None,
        cache_hit_tokens: u.prompt_tokens_details.as_ref().and_then(|d| d.cached_tokens),
        cache_write_tokens: None,
        thinking_tokens: None,
    })
}

/// 从 async-openai 流式用量转换为内部 StreamUsage。
pub fn stream_usage_from_openai(usage: Option<&async_openai::types::CompletionUsage>) -> Option<StreamUsage> {
    usage.map(|u| StreamUsage {
        prompt_tokens: u.prompt_tokens,
        completion_tokens: u.completion_tokens,
        total_tokens: u.total_tokens,
        cached_tokens: u.prompt_tokens_details.as_ref().and_then(|d| d.cached_tokens),
        cost_usd: None,
        cache_hit_tokens: u.prompt_tokens_details.as_ref().and_then(|d| d.cached_tokens),
        cache_write_tokens: None,
        thinking_tokens: None,
    })
}

impl From<async_openai::error::OpenAIError> for crate::error::LlmError {
    fn from(err: async_openai::error::OpenAIError) -> Self {
        crate::error::LlmError::from_async_openai(err)
    }
}

pub type Result<T> = std::result::Result<T, crate::error::LlmError>;

#[derive(Debug, Clone, Deserialize)]
pub struct CopilotModel {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_picker_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supported_endpoints: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<CopilotModelCapabilities>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CopilotModelCapabilities {
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub model_type: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CopilotModelsResponse {
    pub data: Vec<CopilotModel>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OllamaModelsResponse {
    pub models: Vec<OllamaModel>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OllamaModel {
    pub name: String,
}

pub fn tool_call_from_types(tc: &lingshu_types::ToolCall) -> ToolCall {
    ToolCall {
        id: tc.id.clone(),
        call_type: Some(tc.r#type.clone()),
        function: FunctionCall {
            name: tc.function.name.clone(),
            arguments: Some(tc.function.arguments.clone()),
        },
        thought_signature: tc.thought_signature.clone(),
    }
}

pub fn tool_call_to_types(tc: &ToolCall) -> lingshu_types::ToolCall {
    lingshu_types::ToolCall {
        id: tc.id.clone(),
        r#type: tc.call_type.clone().unwrap_or_else(|| "function".to_string()),
        function: lingshu_types::FunctionCall {
            name: tc.function.name.clone(),
            arguments: tc.function.arguments.clone().unwrap_or_default(),
        },
        thought_signature: tc.thought_signature.clone(),
    }
}
