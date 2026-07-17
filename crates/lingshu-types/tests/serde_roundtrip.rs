use lingshu_types::*;

#[test]
fn message_serde_roundtrip() {
    let msg = Message::user("hello world");
    let json = serde_json::to_string(&msg).unwrap();
    let deser: Message = serde_json::from_str(&json).unwrap();
    assert_eq!(msg, deser);
}

#[test]
fn role_serde_roundtrip() {
    for role in [Role::System, Role::User, Role::Assistant, Role::Tool] {
        let json = serde_json::to_string(&role).unwrap();
        let deser: Role = serde_json::from_str(&json).unwrap();
        assert_eq!(role, deser);
    }
}

#[test]
fn tool_call_serde_roundtrip() {
    let tc = ToolCall {
        id: "call_123".into(),
        r#type: "function".into(),
        function: FunctionCall {
            name: "read_file".into(),
            arguments: r#"{"path":"src/lib.rs"}"#.into(),
        },
        thought_signature: None,
    };
    let json = serde_json::to_string(&tc).unwrap();
    let deser: ToolCall = serde_json::from_str(&json).unwrap();
    assert_eq!(tc, deser);
}

#[test]
fn tool_schema_serde_roundtrip() {
    let schema = ToolSchema {
        name: "read_file".into(),
        description: "Read a file".into(),
        parameters: serde_json::json!({
            "type": "object",
            "properties": { "path": { "type": "string" } },
            "required": ["path"]
        }),
        strict: Some(true),
    };
    let json = serde_json::to_string(&schema).unwrap();
    let deser: ToolSchema = serde_json::from_str(&json).unwrap();
    assert_eq!(schema, deser);
}

#[test]
fn tool_error_response_serde_roundtrip() {
    let response = ToolErrorResponse {
        response_type: "tool_error".into(),
        category: "arguments".into(),
        code: "invalid_arguments".into(),
        code_num: 1002,
        error: "path is required".into(),
        retryable: false,
        suppress_retry: true,
        suppression_key: None,
        tool: Some("read_file".into()),
        suggested_tool: None,
        suggested_action: None,
        required_fields: Some(vec!["path".into()]),
        usage_hint: Some("path must be a non-empty string".into()),
        recovery_feedback: None,
    };
    let json = serde_json::to_string(&response).unwrap();
    let deser: ToolErrorResponse = serde_json::from_str(&json).unwrap();
    assert_eq!(response.code_num, deser.code_num);
    assert_eq!(response.category, deser.category);
}

#[test]
fn tool_error_record_serde_roundtrip() {
    let record = ToolErrorRecord {
        turn: 1,
        tool_name: "read_file".into(),
        arguments: r#"{"path":"nonexistent.txt"}"#.into(),
        error: "file not found".into(),
        tool_result: "Error: file not found".into(),
    };
    let json = serde_json::to_string(&record).unwrap();
    let deser: ToolErrorRecord = serde_json::from_str(&json).unwrap();
    assert_eq!(record.turn, deser.turn);
    assert_eq!(record.tool_name, deser.tool_name);
}

#[test]
fn model_normalization() {
    assert_eq!(normalize_model_name("openai", "gpt-4"), "gpt-4");
    assert_eq!(normalize_model_name("openai", "  gpt-4o-mini  "), "gpt-4o-mini");
}

#[test]
fn model_normalization_empty() {
    assert_eq!(normalize_model_name("openai", ""), "");
    assert_eq!(normalize_model_name("openai", "   "), "");
}

#[test]
fn model_normalization_preserves_case() {
    assert_eq!(normalize_model_name("openai", "GPT-4"), "GPT-4");
    assert_eq!(normalize_model_name("openai", "Claude-3-5-Sonnet"), "Claude-3-5-Sonnet");
}

#[test]
fn model_normalization_provider_ignored() {
    assert_eq!(normalize_model_name("anthropic", "claude-3"), "claude-3");
    assert_eq!(normalize_model_name("deepseek", "deepseek-chat"), "deepseek-chat");
}

#[test]
fn provider_normalization() {
    assert_eq!(normalize_provider_name("openai"), "openai");
    assert_eq!(normalize_provider_name("NVIDIA-NIM"), "nvidia");
    assert_eq!(normalize_provider_name("open-router"), "openrouter");
}

#[test]
fn provider_normalization_case_insensitive() {
    assert_eq!(normalize_provider_name("OpenAI"), "openai");
    assert_eq!(normalize_provider_name("OPENAI"), "openai");
    assert_eq!(normalize_provider_name("Open-Router"), "openrouter");
}

#[test]
fn provider_normalization_nim_variants() {
    assert_eq!(normalize_provider_name("nvidia-nim"), "nvidia");
    assert_eq!(normalize_provider_name("nim"), "nvidia");
    assert_eq!(normalize_provider_name("NVIDIA-NIM"), "nvidia");
}

#[test]
fn provider_normalization_lm_studio() {
    assert_eq!(normalize_provider_name("lm-studio"), "lmstudio");
    assert_eq!(normalize_provider_name("lm_studio"), "lmstudio");
    assert_eq!(normalize_provider_name("LM-Studio"), "lmstudio");
}

#[test]
fn provider_normalization_openai_compatible() {
    assert_eq!(normalize_provider_name("openai-compatible"), "openai-compatible");
    assert_eq!(normalize_provider_name("openai_compatible"), "openai-compatible");
}

#[test]
fn provider_normalization_unknown_provider() {
    assert_eq!(normalize_provider_name("unknown-provider"), "unknown-provider");
    assert_eq!(normalize_provider_name("custom"), "custom");
}

#[test]
fn provider_normalization_empty() {
    assert_eq!(normalize_provider_name(""), "");
    assert_eq!(normalize_provider_name("   "), "");
}

#[test]
fn provider_normalization_strip_whitespace() {
    assert_eq!(normalize_provider_name("  openai  "), "openai");
    assert_eq!(normalize_provider_name("  nvidia-nim  "), "nvidia");
}

#[test]
fn multimodal_content_serialization() {
    let content = Content::Parts(vec![
        ContentPart::Text { text: "hello".into() },
        ContentPart::ImageUrl {
            image_url: ImageUrl {
                url: "https://example.com/image.png".into(),
                detail: Some("high".into()),
            },
        },
    ]);
    let json = serde_json::to_string(&content).unwrap();
    let deser: Content = serde_json::from_str(&json).unwrap();
    assert_eq!(content, deser);
}

#[test]
fn message_builder_methods() {
    let user_msg = Message::user("test");
    assert_eq!(user_msg.role, Role::User);
    assert_eq!(user_msg.text_content(), "test");

    let assistant_msg = Message::assistant("thinking...");
    assert_eq!(assistant_msg.role, Role::Assistant);

    let system_msg = Message::system("you are a helpful assistant");
    assert_eq!(system_msg.role, Role::System);

    let tool_msg = Message::tool_result("call_1", "read_file", "content");
    assert_eq!(tool_msg.role, Role::Tool);
    assert_eq!(tool_msg.tool_call_id.as_deref(), Some("call_1"));
}

#[test]
fn message_text_content_extraction() {
    let msg = Message {
        role: Role::User,
        content: Some(Content::Parts(vec![
            ContentPart::Text { text: "line1".into() },
            ContentPart::ImageUrl {
                image_url: ImageUrl {
                    url: "image.png".into(),
                    detail: None,
                },
            },
            ContentPart::Text { text: "line2".into() },
        ])),
        tool_calls: None,
        tool_call_id: None,
        name: None,
        reasoning: None,
        finish_reason: None,
    };
    assert_eq!(msg.text_content(), "line1\nline2");
}