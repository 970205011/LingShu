use async_openai::Client as OpenAiClient;
use async_openai::config::OpenAIConfig;
use async_openai::types::*;
use async_trait::async_trait;
use futures::{Stream, StreamExt};
use tokio::sync::mpsc::UnboundedSender;
use tracing::{debug, trace};

use crate::config::LlmConfig;
use crate::error::LlmError;
use crate::traits::LLMProvider;
use crate::types::*;

/// 通用 OpenAI 兼容提供商。
pub struct OpenAiProvider {
    name: String,
    client: OpenAiClient<OpenAIConfig>,
    config: LlmConfig,
}

impl OpenAiProvider {
    pub fn new(config: LlmConfig) -> crate::Result<Self> {
        let base_url = config.resolve_base_url();
        let api_key = config.resolve_api_key().unwrap_or_default();

        let openai_config = OpenAIConfig::new()
            .with_api_base(base_url.clone())
            .with_api_key(api_key);

        let client = OpenAiClient::with_config(openai_config);

        Ok(Self {
            name: config.provider.clone(),
            client,
            config,
        })
    }

    fn build_request(
        &self,
        messages: &[ChatMessage],
        tools: Option<&[ToolDefinition]>,
        tool_choice: Option<ToolChoice>,
        options: Option<&CompletionOptions>,
    ) -> crate::Result<CreateChatCompletionRequest> {
        let openai_messages: Vec<ChatCompletionRequestMessage> =
            messages.iter().map(|m| m.into()).collect();

        let mut args = CreateChatCompletionRequestArgs::default();
        args.model(self.config.model.clone());
        args.messages(openai_messages);

        if let Some(opts) = options {
            if let Some(t) = opts.temperature {
                args.temperature(t);
            }
            if let Some(max) = opts.max_tokens {
                args.max_tokens(max);
            }
            if let Some(top_p) = opts.top_p {
                args.top_p(top_p);
            }
        }

        if let Some(tool_defs) = tools {
            let openai_tools: Vec<ChatCompletionTool> =
                tool_defs.iter().map(|t| t.into()).collect();
            args.tools(openai_tools);

            match tool_choice.unwrap_or(ToolChoice::Auto) {
                ToolChoice::None => args.tool_choice(ChatCompletionToolChoiceOption::None),
                ToolChoice::Auto => args.tool_choice(ChatCompletionToolChoiceOption::Auto),
                ToolChoice::Required => args.tool_choice(ChatCompletionToolChoiceOption::Required),
                ToolChoice::Function { function } => {
                    args.tool_choice(ChatCompletionToolChoiceOption::Named(
                        ChatCompletionNamedToolChoice {
                            r#type: ChatCompletionToolType::Function,
                            function: async_openai::types::FunctionName {
                                name: function.name,
                            },
                        },
                    ))
                }
            };
        }

        Ok(args.build()?)
    }

    fn build_stream_request(
        &self,
        messages: &[ChatMessage],
        tools: Option<&[ToolDefinition]>,
        tool_choice: Option<ToolChoice>,
        options: Option<&CompletionOptions>,
    ) -> crate::Result<CreateChatCompletionRequest> {
        let mut req = self.build_request(messages, tools, tool_choice, options)?;
        req.stream = Some(true);
        Ok(req)
    }
}

#[async_trait]
impl LLMProvider for OpenAiProvider {
    fn name(&self) -> &str {
        &self.name
    }

    fn model(&self) -> &str {
        &self.config.model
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
        messages: &[ChatMessage],
        options: Option<&CompletionOptions>,
    ) -> crate::Result<LLMResponse> {
        let request = self.build_request(messages, None, None, options)?;
        trace!(model = %self.config.model, "sending chat request");

        let response = self
            .client
            .chat()
            .create(request)
            .await
            .map_err(LlmError::from)?;

        let choice = response
            .choices
            .into_iter()
            .next()
            .ok_or_else(|| LlmError::ApiError("no choices returned".to_string()))?;

        let tool_calls = match choice.message.tool_calls {
            Some(calls) => tool_calls_from_openai(&calls),
            None => vec![],
        };

        let content = choice.message.content.unwrap_or_default();

        let mut llm_response = LLMResponse::new(content, self.config.model.clone());
        llm_response.tool_calls = tool_calls;
        llm_response.finish_reason = choice.finish_reason.map(|f| serde_json::to_string(&f).unwrap_or_default().trim_matches('"').to_string());
        llm_response.usage = usage_from_openai(response.usage.as_ref());

        Ok(llm_response)
    }

    async fn chat_with_tools(
        &self,
        messages: &[ChatMessage],
        tools: &[ToolDefinition],
        tool_choice: Option<ToolChoice>,
        options: Option<&CompletionOptions>,
    ) -> crate::Result<LLMResponse> {
        let request = self.build_request(messages, Some(tools), tool_choice, options)?;
        trace!(model = %self.config.model, "sending chat_with_tools request");

        let response = self
            .client
            .chat()
            .create(request)
            .await
            .map_err(LlmError::from)?;

        let choice = response
            .choices
            .into_iter()
            .next()
            .ok_or_else(|| LlmError::ApiError("no choices returned".to_string()))?;

        let tool_calls = match choice.message.tool_calls {
            Some(calls) => tool_calls_from_openai(&calls),
            None => vec![],
        };

        let content = choice.message.content.unwrap_or_default();

        let mut llm_response = LLMResponse::new(content, self.config.model.clone());
        llm_response.tool_calls = tool_calls;
        llm_response.finish_reason = choice.finish_reason.map(|f| serde_json::to_string(&f).unwrap_or_default().trim_matches('"').to_string());
        llm_response.usage = usage_from_openai(response.usage.as_ref());

        Ok(llm_response)
    }

    async fn chat_streaming(
        &self,
        messages: &[ChatMessage],
        tools: Option<&[ToolDefinition]>,
        tool_choice: Option<ToolChoice>,
        options: Option<&CompletionOptions>,
        tx: UnboundedSender<StreamChunk>,
    ) -> crate::Result<()> {
        let request = self.build_stream_request(messages, tools, tool_choice, options)?;
        trace!(model = %self.config.model, "starting streaming chat");

        let mut stream = self
            .client
            .chat()
            .create_stream(request)
            .await
            .map_err(LlmError::from)?;

        let mut accumulated_content = String::new();
        let mut tool_call_accumulators: Vec<ToolCallDelta> = vec![];
        let mut final_usage: Option<StreamUsage> = None;
        let mut finish_reason: Option<String> = None;

        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(LlmError::from)?;
            if let Some(choice) = chunk.choices.into_iter().next() {
                let delta = choice.delta;

                if let Some(content) = delta.content {
                    accumulated_content.push_str(&content);
                    tx.send(StreamChunk::Content(content))
                        .map_err(|e| LlmError::StreamError(e.to_string()))?;
                }

                if let Some(tool_calls) = delta.tool_calls {
                    for (index, tc_delta) in tool_calls.into_iter().enumerate() {
                        if tc_delta.function.is_none() {
                            continue;
                        }
                        let func = tc_delta.function.unwrap();

                        if tool_call_accumulators.len() <= index {
                            tool_call_accumulators.push(crate::types::ToolCallDelta {
                                id: tc_delta.id.clone().unwrap_or_default(),
                                index,
                                function_name: func.name.clone(),
                                function_arguments: func.arguments.clone(),
                            });
                        } else {
                            let acc = &mut tool_call_accumulators[index];
                            if let Some(name) = &func.name {
                                acc.function_name = Some(name.clone());
                            }
                            if let Some(args) = &func.arguments {
                                acc.function_arguments
                                    .get_or_insert_with(String::new)
                                    .push_str(args);
                            }
                            if acc.id.is_empty()
                                && let Some(id) = &tc_delta.id
                            {
                                acc.id = id.clone();
                            }
                        }

                        tx.send(StreamChunk::ToolCallDelta {
                            index,
                            id: tc_delta.id.clone(),
                            function_name: func.name.clone(),
                            function_arguments: func.arguments.clone(),
                            thought_signature: None,
                        })
                        .map_err(|e| LlmError::StreamError(e.to_string()))?;
                    }
                }

                if let Some(reason) = choice.finish_reason {
                    finish_reason = Some(serde_json::to_string(&reason).unwrap_or_default().trim_matches('"').to_string());
                }
            }

            if let Some(usage) = chunk.usage.as_ref() {
                final_usage = stream_usage_from_openai(Some(usage));
                if let Some(u) = final_usage.clone() {
                    tx.send(StreamChunk::Usage(u))
                        .map_err(|e| LlmError::StreamError(e.to_string()))?;
                }
            }
        }

        tx.send(StreamChunk::Finished {
            reason: finish_reason,
            usage: final_usage,
            ttft_ms: None,
        })
        .map_err(|e| LlmError::StreamError(e.to_string()))?;

        debug!(content_len = accumulated_content.len(), "streaming completed");
        Ok(())
    }

    async fn chat_with_tools_stream(
        &self,
        messages: &[ChatMessage],
        tools: &[ToolDefinition],
        tool_choice: Option<ToolChoice>,
        options: Option<&CompletionOptions>,
    ) -> crate::Result<std::pin::Pin<Box<dyn Stream<Item = crate::Result<StreamChunk>> + Send>>> {
        let request = self.build_stream_request(messages, Some(tools), tool_choice, options)?;
        trace!(model = %self.config.model, "starting streaming chat");

        let stream = self
            .client
            .chat()
            .create_stream(request)
            .await
            .map_err(LlmError::from)?;

        let stream = stream.map(|chunk| {
            let chunk = chunk.map_err(LlmError::from)?;
            if let Some(choice) = chunk.choices.into_iter().next() {
                let delta = choice.delta;

                if let Some(content) = delta.content {
                    return Ok(StreamChunk::Content(content));
                }

                if let Some(tool_calls) = delta.tool_calls {
                    for (index, tc_delta) in tool_calls.into_iter().enumerate() {
                        if tc_delta.function.is_none() {
                            continue;
                        }
                        let func = tc_delta.function.unwrap();
                        return Ok(StreamChunk::ToolCallDelta {
                            index,
                            id: tc_delta.id.clone(),
                            function_name: func.name.clone(),
                            function_arguments: func.arguments.clone(),
                            thought_signature: None,
                        });
                    }
                }

                if let Some(reason) = choice.finish_reason {
                    let reason_str = serde_json::to_string(&reason).unwrap_or_default().trim_matches('"').to_string();
                    if let Some(usage) = chunk.usage.as_ref() {
                        let stream_usage = stream_usage_from_openai(Some(usage));
                        return Ok(StreamChunk::Finished {
                            reason: Some(reason_str),
                            usage: stream_usage,
                            ttft_ms: None,
                        });
                    }
                    return Ok(StreamChunk::Finished {
                        reason: Some(reason_str),
                        usage: None,
                        ttft_ms: None,
                    });
                }
            }

            if let Some(usage) = chunk.usage.as_ref()
                && let Some(stream_usage) = stream_usage_from_openai(Some(usage))
            {
                return Ok(StreamChunk::Usage(stream_usage));
            }

            Err(LlmError::StreamError("empty chunk".to_string()))
        });

        Ok(Box::pin(stream))
    }
}

impl std::fmt::Debug for OpenAiProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenAiProvider")
            .field("name", &self.name)
            .field("model", &self.config.model)
            .field("base_url", &self.config.resolve_base_url())
            .finish()
    }
}
