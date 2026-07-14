use lingshu_llm::*;
use serde_json::json;

#[test]
fn mock_provider_basic() {
    let provider = provider::mock::MockProvider::new();
    assert_eq!(provider.name(), "mock");
    assert_eq!(provider.model(), "mock-model");
    assert!(provider.supports_streaming());
    assert!(provider.supports_function_calling());
}

#[test]
fn mock_provider_with_model() {
    let provider = provider::mock::MockProvider::new().with_model("gpt-4o-mini");
    assert_eq!(provider.model(), "gpt-4o-mini");
}

#[test]
fn mock_provider_chat() {
    let provider = provider::mock::MockProvider::new();
    let messages = vec![ChatMessage::user("Hello")];
    let response = tokio_test::block_on(provider.chat(&messages, None)).unwrap();
    assert!(!response.content.is_empty());
}

#[test]
fn llm_config_default() {
    let config = LlmConfig::default();
    assert_eq!(config.provider, "openai");
    assert_eq!(config.model, "gpt-4o-mini");
    assert_eq!(config.timeout_seconds, 60);
    assert_eq!(config.max_retries, 3);
}

#[test]
fn llm_config_resolve_api_key() {
    let config = LlmConfig::default();
    unsafe { std::env::set_var("OPENAI_API_KEY", "test-key") };
    assert_eq!(config.resolve_api_key(), Some("test-key".to_string()));
}

#[test]
fn llm_config_resolve_base_url() {
    let config = LlmConfig::default();
    assert_eq!(config.resolve_base_url(), "https://api.openai.com/v1");

    let config = LlmConfig {
        base_url: Some("https://custom.api.com".to_string()),
        ..Default::default()
    };
    assert_eq!(config.resolve_base_url(), "https://custom.api.com/v1");
}

#[test]
fn fallback_config_resolve_api_key() {
    let fallback = FallbackConfig {
        model: "gpt-4".to_string(),
        base_url: None,
        api_key_env: None,
        api_key: Some("fallback-key".to_string()),
    };
    assert_eq!(fallback.resolve_api_key(), Some("fallback-key".to_string()));
}

#[test]
fn chat_message_constructors() {
    let user_msg = ChatMessage::user("Hello");
    assert_eq!(user_msg.role, MessageRole::User);

    let assistant_msg = ChatMessage::assistant("Hi there");
    assert_eq!(assistant_msg.role, MessageRole::Assistant);

    let system_msg = ChatMessage::system("You are helpful");
    assert_eq!(system_msg.role, MessageRole::System);
}

#[test]
fn tool_definition_function() {
    let tool = ToolDefinition::function(
        "read_file",
        "Read a file",
        json!({
            "type": "object",
            "properties": { "path": { "type": "string" } },
            "required": ["path"]
        })
    );
    assert_eq!(tool.tool_type, "function");
    assert_eq!(tool.function.name, "read_file");
    assert_eq!(tool.function.description, "Read a file");
}

#[test]
fn completion_options_default() {
    let opts = CompletionOptions::default();
    assert_eq!(opts.temperature, None);
}

#[test]
fn message_role_default() {
    assert_eq!(MessageRole::default(), MessageRole::System);
}

#[test]
fn function_call_parsed_arguments() {
    let fc = FunctionCall {
        name: "read_file".to_string(),
        arguments: Some(r#"{"path":"test.txt"}"#.to_string()),
    };
    let args = fc.parsed_arguments().unwrap();
    assert_eq!(args["path"], "test.txt");
}