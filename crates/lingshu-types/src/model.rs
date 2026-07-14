pub fn normalize_provider_name(provider: &str) -> String {
    match provider.trim().to_ascii_lowercase().as_str() {
        "nvidia-nim" | "nim" => "nvidia".to_string(),
        "open-router" => "openrouter".to_string(),
        "lm-studio" | "lm_studio" => "lmstudio".to_string(),
        "openai-compatible" | "openai_compatible" => "openai-compatible".to_string(),
        other => other.to_string(),
    }
}

pub fn normalize_model_name(provider: &str, model: &str) -> String {
    let trimmed = model.trim();
    match normalize_provider_name(provider).as_str() {
        _ => trimmed.to_string(),
    }
}
