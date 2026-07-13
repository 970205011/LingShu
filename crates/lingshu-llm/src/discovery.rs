use std::time::Duration;

use reqwest::Client;
use serde::Deserialize;

use crate::error::LlmError;

/// 单个模型信息。
#[derive(Debug, Clone, Deserialize)]
pub struct DiscoveredModel {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pricing: Option<ModelPricing>,
}

/// 模型价格信息。
#[derive(Debug, Clone, Deserialize)]
pub struct ModelPricing {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completion: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<f64>,
}

/// 模型发现服务。
pub struct ModelDiscovery {
    base_url: String,
    api_key: Option<String>,
}

impl ModelDiscovery {
    pub fn new(base_url: impl Into<String>, api_key: Option<String>) -> Self {
        Self {
            base_url: base_url.into(),
            api_key,
        }
    }

    /// 获取模型列表。
    pub async fn list_models(&self) -> crate::Result<Vec<DiscoveredModel>> {
        let mut base = self.base_url.trim_end_matches('/').to_string();
        if !base.ends_with("/v1") {
            base = format!("{base}/v1");
        }

        let client = Client::builder()
            .timeout(Duration::from_secs(4))
            .build()
            .map_err(LlmError::from)?;

        let mut request = client.get(format!("{base}/models"));
        if let Some(api_key) = &self.api_key {
            if !api_key.trim().is_empty() {
                request = request.bearer_auth(api_key);
            }
        }

        let payload = request
            .send()
            .await
            .map_err(LlmError::from)?
            .error_for_status()
            .map_err(|e| LlmError::NetworkError(e.to_string()))?
            .text()
            .await
            .map_err(LlmError::from)?;

        parse_models_payload(&payload)
    }
}

#[derive(Debug, Deserialize)]
struct OpenAIModelsResponse {
    data: Vec<OpenAIModelObject>,
}

#[derive(Debug, Deserialize)]
struct OpenAIModelObject {
    id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pricing: Option<ModelPricing>,
}

fn parse_models_payload(payload: &str) -> crate::Result<Vec<DiscoveredModel>> {
    let response: OpenAIModelsResponse = serde_json::from_str(payload)
        .map_err(|e| LlmError::Serialization(format!("failed to parse models payload: {e}")))?;

    Ok(response
        .data
        .into_iter()
        .map(|m| DiscoveredModel {
            id: m.id,
            pricing: m.pricing,
        })
        .collect())
}

/// 便捷函数：从 payload 解析模型 ID 列表。
pub fn parse_model_ids(payload: &str) -> crate::Result<Vec<String>> {
    parse_models_payload(payload).map(|models| models.into_iter().map(|m| m.id).collect())
}
