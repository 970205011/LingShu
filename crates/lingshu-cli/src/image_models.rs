use lingshu_llm::ids::model::ModelCatalog;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageModelOption {
    pub selection_spec: String,
    pub provider: String,
    pub model: String,
    pub detail: String,
}

pub fn canonical_provider(provider: &str) -> String {
    let catalog = ModelCatalog::get();
    for (canonical, provider_entry) in catalog.providers.iter() {
        if canonical.eq_ignore_ascii_case(provider) || 
           provider_entry.auth.aliases.iter().any(|alias| alias.eq_ignore_ascii_case(provider)) {
            return canonical.clone();
        }
    }
    provider.to_ascii_lowercase()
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
    let catalog = ModelCatalog::get();
    let mut options = Vec::new();

    for (canonical, provider) in catalog.providers.iter() {
        for model in &provider.models {
            options.push(ImageModelOption {
                selection_spec: format!("{canonical}/{}", model.model),
                provider: canonical.clone(),
                model: model.model.clone(),
                detail: format!("{} {}", provider.label, model.model),
            });
        }
    }

    options.sort_by(|left, right| {
        image_model_rank(&left.selection_spec)
            .cmp(&image_model_rank(&right.selection_spec))
            .then_with(|| left.selection_spec.cmp(&right.selection_spec))
    });
    options
}

fn image_model_rank(selection_spec: &str) -> usize {
    match selection_spec.to_ascii_lowercase().as_str() {
        "openai/gpt-4o" | "openai/gpt-4o-mini" => 0,
        _ => 10,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_selection_spec_normalizes_aliases() {
        let (provider, model) =
            parse_selection_spec("openai/gpt-4o-mini").expect("selection spec");
        assert_eq!(provider, "openai");
        assert_eq!(model, "gpt-4o-mini");
    }

    #[test]
    fn inventory_includes_default_models() {
        let options = available_image_model_options();
        // catalog.yaml ships openai/gpt-4o-mini as a default model
        assert!(
            options
                .iter()
                .any(|option| option.selection_spec.eq_ignore_ascii_case("openai/gpt-4o-mini"))
        );
    }
}
