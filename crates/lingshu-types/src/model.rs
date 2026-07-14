pub fn normalize_provider_name(provider: &str) -> String {
    match provider.trim().to_ascii_lowercase().as_str() {
        "claude" | "claude-pro" | "claude_pro" => "anthropic".to_string(),
        "chatgpt-pro" | "chatgpt_pro" | "openai-codex" | "codex" => "openai-codex".to_string(),
        "super-grok" | "super_grok" => "xai".to_string(),
        "copilot" | "vscode" => "vscode-copilot".to_string(),
        "google" => "gemini".to_string(),
        "grok" => "xai".to_string(),
        "nvidia-nim" | "nim" => "nvidia".to_string(),
        "open-router" => "openrouter".to_string(),
        "lm-studio" | "lm_studio" => "lmstudio".to_string(),
        "vertex" | "vertex-ai" => "vertexai".to_string(),
        "azure-openai" | "azure_openai" | "azureopenai" => "azure".to_string(),
        "aws-bedrock" | "aws_bedrock" | "aws bedrock" => "bedrock".to_string(),
        "openai-compatible" | "openai_compatible" => "openai-compatible".to_string(),
        other => other.to_string(),
    }
}

pub fn normalize_model_name(provider: &str, model: &str) -> String {
    let trimmed = model.trim();
    match normalize_provider_name(provider).as_str() {
        "vertexai" => trimmed
            .strip_prefix("vertexai:")
            .unwrap_or(trimmed)
            .to_string(),
        _ => trimmed.to_string(),
    }
}