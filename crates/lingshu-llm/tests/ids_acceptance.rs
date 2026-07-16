use lingshu_llm::ids::*;

#[test]
fn client_functions_are_accessible() {
    let _ = create_provider(LlmConfig::default());
    let _ = create_provider_from_env();
}

#[test]
fn config_types_are_accessible() {
    let _config: LlmConfig;
}

#[test]
fn model_types_are_accessible() {
    let _catalog: ModelCatalog;
    let _spec: ResolvedModelSpec;
    let _pricing: ModelPricing;
}

#[test]
fn model_functions_are_accessible() {
    let _ = get_pricing("test");
}

#[test]
fn types_are_accessible() {
    let _message: ChatMessage;
    let _options: CompletionOptions;
    let _response: LLMResponse;
    let _usage: Usage;
}

#[test]
fn traits_are_accessible() {
    let _: Box<dyn LLMProvider>;
}