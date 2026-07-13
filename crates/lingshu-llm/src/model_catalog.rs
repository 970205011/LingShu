use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 模型能力。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModelCapabilities {
    #[serde(default)]
    pub supports_vision: bool,
    #[serde(default)]
    pub supports_tool_calling: bool,
    #[serde(default)]
    pub supports_streaming: bool,
}

/// 模型卡片。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelCard {
    pub model: String,
    pub provider: String,
    #[serde(default)]
    pub capabilities: ModelCapabilities,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_window: Option<usize>,
}

/// 模型目录配置。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModelsConfig {
    #[serde(default)]
    pub models: HashMap<String, Vec<ModelCard>>, // provider -> models
}

impl ModelsConfig {
    /// 加载内置模型目录。
    pub fn load() -> anyhow::Result<Self> {
        // 当前简化为空目录；未来可从配置文件或模型发现加载。
        Ok(Self::default())
    }

    /// 获取指定 provider 和 model 的模型卡片。
    pub fn get_model(&self, provider: &str, model: &str) -> Option<&ModelCard> {
        self.models
            .get(provider)
            .and_then(|models| models.iter().find(|m| m.model == model))
    }

    /// 通过模型名查找 provider 和模型卡片。
    pub fn find_provider_and_model(&self, model: &str) -> Option<(String, &ModelCard)> {
        for (provider, models) in &self.models {
            if let Some(card) = models.iter().find(|m| m.model == model) {
                return Some((provider.clone(), card));
            }
        }
        None
    }
}
