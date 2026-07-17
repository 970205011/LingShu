use lingshu_embedding::*;

#[test]
fn config_default() {
    let config = EmbeddingConfig::default();
    assert!(!config.enabled);
    assert_eq!(config.primary.dimension, 1024);
}

#[test]
fn provider_config_is_local() {
    let provider = EmbeddingProviderConfig {
        endpoint: "http://localhost:11434/api/embeddings".to_string(),
        model: "test".to_string(),
        api_key: None,
        dimension: 1024,
        api_style: "ollama".to_string(),
    };
    assert!(provider.is_local());
}

#[test]
fn provider_config_is_ollama_style() {
    let provider = EmbeddingProviderConfig {
        endpoint: "http://localhost:11434/api/embeddings".to_string(),
        model: "test".to_string(),
        api_key: None,
        dimension: 1024,
        api_style: "ollama".to_string(),
    };
    assert!(provider.is_ollama_style());
}

#[test]
fn config_is_configured() {
    let mut config = EmbeddingConfig::default();
    assert!(!config.is_configured());

    config.enabled = true;
    assert!(config.is_configured());
}

#[test]
fn config_has_fallback() {
    let mut config = EmbeddingConfig::default();
    assert!(!config.has_fallback());

    config.fallback = Some(FallbackConfig {
        enabled: true,
        endpoint: "http://localhost:11434/api/embeddings".to_string(),
        api_key: None,
    });
    assert!(config.has_fallback());
}

#[test]
fn embedding_error_display() {
    let err = EmbeddingError::CloudApi("test error".to_string());
    assert!(err.to_string().contains("test error"));

    let err = EmbeddingError::Disabled;
    assert!(err.to_string().contains("disabled"));
}

#[test]
fn embedding_result_alias() {
    let result: EmbeddingResult<Vec<f32>> = Ok(vec![1.0, 2.0, 3.0]);
    assert_eq!(result.unwrap().len(), 3);
}

#[test]
fn config_resolve_api_key() {
    assert_eq!(EmbeddingConfig::resolve_api_key("direct-key"), Some("direct-key".to_string()));
    
    unsafe { std::env::set_var("TEST_EMBEDDING_KEY", "env-value") };
    assert_eq!(EmbeddingConfig::resolve_api_key("${TEST_EMBEDDING_KEY}"), Some("env-value".to_string()));
    assert_eq!(EmbeddingConfig::resolve_api_key("$TEST_EMBEDDING_KEY"), Some("env-value".to_string()));
}

#[test]
fn build_fallback_provider_config() {
    let mut config = EmbeddingConfig::default();
    config.fallback = Some(FallbackConfig {
        enabled: true,
        endpoint: "http://localhost:11434/api/embeddings".to_string(),
        api_key: None,
    });
    
    let fallback = config.build_fallback_provider_config().unwrap();
    assert_eq!(fallback.endpoint, "http://localhost:11434/api/embeddings");
    assert_eq!(fallback.model, config.primary.model);
    assert_eq!(fallback.dimension, config.primary.dimension);
}