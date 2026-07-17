use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ImageGenData {
    Bytes(Vec<u8>),
    Url(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedImage {
    pub data: ImageGenData,
    pub width: u32,
    pub height: u32,
    pub mime_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageGenResponse {
    pub images: Vec<GeneratedImage>,
    pub provider: String,
    pub model: String,
    pub latency_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enhanced_prompt: Option<String>,
}

#[async_trait::async_trait]
pub trait ImageGenProvider: Send + Sync {
    async fn generate_image(
        &self,
        prompt: &str,
        options: ImageGenOptions,
    ) -> Result<ImageGenResponse, crate::error::LlmError>;
    fn name(&self) -> &str;
    fn model(&self) -> &str;
}

#[derive(Debug, Clone)]
pub struct ImageGenOptions {
    pub width: u32,
    pub height: u32,
    pub seed: Option<u64>,
    pub num_images: u32,
}