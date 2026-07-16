pub fn normalize_provider_name(provider: &str) -> String {
    match provider.trim().to_ascii_lowercase().as_str() {
        "nvidia-nim" | "nim" => "nvidia".to_string(),
        "open-router" => "openrouter".to_string(),
        "lm-studio" | "lm_studio" => "lmstudio".to_string(),
        "openai-compatible" | "openai_compatible" => "openai-compatible".to_string(),
        "copilot" | "vscode-copilot" => "vscode-copilot".to_string(),
        "google" | "vertex-ai" | "vertexai" => "vertexai".to_string(),
        "grok" | "super-grok" | "xai" => "xai".to_string(),
        "aws-bedrock" | "bedrock" => "bedrock".to_string(),
        "claude" | "claude-pro" | "anthropic" => "anthropic".to_string(),
        "chatgpt-pro" | "openai-codex" => "openai-codex".to_string(),
        "gemini" => "vertexai".to_string(),
        other => other.to_string(),
    }
}

pub fn normalize_model_name(_provider: &str, model: &str) -> String {
    model.trim().to_string()
}

pub fn display_provider_name(provider: &str) -> String {
    match provider.trim().to_ascii_lowercase().as_str() {
        "vscode-copilot" => "copilot".to_string(),
        "gemini" | "vertexai" => "google".to_string(),
        other => other.to_string(),
    }
}
