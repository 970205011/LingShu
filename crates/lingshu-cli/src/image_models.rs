#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageModelOption {
    pub selection_spec: String,
    pub provider: String,
    pub model: String,
    pub detail: String,
}

pub fn canonical_provider(provider: &str) -> String {
    match provider.trim().to_ascii_lowercase().as_str() {
        "google" | "gemini" => "gemini".to_string(),
        "vertex" | "vertexai" | "vertex-gemini" => "vertexai".to_string(),
        "imagen" | "vertex-imagen" => "imagen".to_string(),
        "fal" | "fal-ai" => "fal".to_string(),
        "openai" => "openai".to_string(),
        other => other.to_string(),
    }
}

pub fn parse_selection_spec(spec: &str) -> Option<(String, String)> {
    let (provider, model) = spec.trim().split_once('/')?;
    let provider = canonical_provider(provider);
    let model = model.trim();
    if provider.is_empty() || model.is_empty() {
        return None;
    }
    Some((provider, model.to_string()))
}

pub fn default_selection_spec() -> String {
    "gemini/gemini-2.5-flash-image".to_string()
}

pub fn available_image_model_options() -> Vec<ImageModelOption> {
    let mut options = vec![ImageModelOption {
        selection_spec: "openai/dall-e-3".into(),
        provider: "openai".into(),
        model: "dall-e-3".into(),
        detail: "OpenAI DALL-E image generation".into(),
    }];

    options.sort_by(|left, right| {
        image_model_rank(&left.selection_spec)
            .cmp(&image_model_rank(&right.selection_spec))
            .then_with(|| left.selection_spec.cmp(&right.selection_spec))
    });
    options
}

fn image_model_rank(selection_spec: &str) -> usize {
    match selection_spec {
        "openai/dall-e-3" => 0,
        _ => 10,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_selection_spec_normalizes_aliases() {
        let (provider, model) =
            parse_selection_spec("openai/dall-e-3").expect("selection spec");
        assert_eq!(provider, "openai");
        assert_eq!(model, "dall-e-3");
    }

    #[test]
    fn inventory_includes_default_models() {
        let options = available_image_model_options();
        assert!(
            options
                .iter()
                .any(|option| option.selection_spec == "openai/dall-e-3")
        );
    }
}
