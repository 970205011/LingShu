use lingshu_llm::*;
use serde_json::json;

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
