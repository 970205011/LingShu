//! Shared vision-model inventory and parsing helpers for the CLI.
//!
//! WHY a dedicated module: the TUI selector, `/vision_model` command, and
//! setup wizard must agree on what counts as a selectable vision backend and
//! how provider aliases are normalized. Centralizing this keeps the UX and
//! persisted config consistent.

use std::collections::BTreeSet;

use lingshu_llm::ids::model::ModelCatalog;
use lingshu_tools::{
    VisionSupportLevel, model_supports_vision, parse_provider_model_spec, vision_support_level,
};
use lingshu_llm::ids::model::display_provider_name;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisionModelOption {
    pub selection_spec: String,
    pub provider: String,
    pub model: String,
    pub detail: String,
    pub support_level: VisionSupportLevel,
}

pub fn display_provider(provider: &str) -> String {
    display_provider_name(provider)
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
    parse_provider_model_spec(spec)
}

pub fn current_model_supports_vision(model_spec: &str) -> bool {
    let Some((provider, model)) = parse_selection_spec(model_spec) else {
        return false;
    };

    model_supports_vision(None, &provider, &model)
}

pub fn available_vision_model_options() -> Vec<VisionModelOption> {
    available_vision_model_options_with_dynamic(&[])
}

fn vision_support_detail(level: VisionSupportLevel, provider_detail: &str) -> String {
    let prefix = match level {
        VisionSupportLevel::Declared => "Vision-ready",
        VisionSupportLevel::Likely => "Likely multimodal",
        VisionSupportLevel::Unknown => "Unverified for vision",
    };
    format!("{prefix} - {provider_detail}")
}

pub fn available_vision_model_options_with_dynamic(
    dynamic: &[(String, Vec<String>)],
) -> Vec<VisionModelOption> {
    let mut options = Vec::new();
    let mut seen = BTreeSet::new();

    for (provider, model) in ModelCatalog::flat_catalog()
        .into_iter()
        .map(|(_display, provider, model)| (provider, model))
    {
        let display_provider = display_provider(&provider);
        let selection_spec = format!("{display_provider}/{model}");
        if !seen.insert(selection_spec.clone()) {
            continue;
        }
        let support_level = vision_support_level(None, &provider, &model);
        options.push(VisionModelOption {
            selection_spec,
            provider: display_provider,
            model,
            detail: vision_support_detail(support_level, &ModelCatalog::provider_label(&provider)),
            support_level,
        });
    }

    for (provider, models) in dynamic {
        for model in models {
            let display_provider = display_provider(provider);
            let selection_spec = format!("{display_provider}/{model}");
            if !seen.insert(selection_spec.clone()) {
                continue;
            }
            let support_level = vision_support_level(None, provider, model);
            options.push(VisionModelOption {
                selection_spec,
                provider: display_provider,
                model: model.clone(),
                detail: vision_support_detail(
                    support_level,
                    &ModelCatalog::provider_label(provider),
                ),
                support_level,
            });
        }
    }

    options.sort_by(|left, right| {
        right
            .support_level
            .cmp(&left.support_level)
            .then_with(|| left.selection_spec.cmp(&right.selection_spec))
    });
    options
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_aliases_round_trip() {
        // google alias was removed from vertexai to avoid conflicts with gemini
        assert_eq!(canonical_provider("vertex"), "vertexai");
        assert_eq!(canonical_provider("claude"), "anthropic");
    }

    #[test]
    fn parse_selection_spec_normalizes_aliases() {
        let (provider, model) =
            parse_selection_spec("claude/gpt-5.4").expect("selection spec should parse");
        assert_eq!(provider, "anthropic");
        assert_eq!(model, "gpt-5.4");
    }

    #[test]
    fn vision_options_include_auto_candidates() {
        let options = available_vision_model_options();
        assert!(!options.is_empty());
        // selection_spec uses display_provider_name (label), e.g. "OpenAI/gpt-4o"
        assert!(
            options
                .iter()
                .any(|option| option.selection_spec.eq_ignore_ascii_case("openai/gpt-4o"))
        );
        assert!(
            options
                .iter()
                .any(|option| option.selection_spec.eq_ignore_ascii_case("openai/gpt-3.5-turbo"))
        );
    }

    #[test]
    fn openai_is_treated_as_vision_capable_in_cli_policy() {
        assert!(current_model_supports_vision("openai/gpt-4o"));
    }
}
