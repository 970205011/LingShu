//! 图像生成类型（兼容性占位）。

use serde::{Deserialize, Serialize};

/// 图像数据。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ImageGenData {
    Bytes(Vec<u8>),
    Url(String),
}

/// 单张生成图像。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedImage {
    pub data: ImageGenData,
    pub width: u32,
    pub height: u32,
    pub mime_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
}

/// 图像生成响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageGenResponse {
    pub images: Vec<GeneratedImage>,
    pub provider: String,
    pub model: String,
    pub latency_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enhanced_prompt: Option<String>,
}
