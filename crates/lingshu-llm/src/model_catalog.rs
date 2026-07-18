use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};

use lingshu_types::{normalize_model_name, normalize_provider_name};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedModelSpec {
    pub display: String,
    pub catalog_provider: String,
    pub runtime_provider: String,
    pub model_name: String,
    pub context_window: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedModelSpec {
    catalog_provider: String,
    runtime_provider: String,
    model_name: String,
    display: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ModelTier {
    Fast,
    #[default]
    Standard,
    Reasoning,
}

impl std::fmt::Display for ModelTier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModelTier::Fast => write!(f, "Fast"),
            ModelTier::Standard => write!(f, "Standard"),
            ModelTier::Reasoning => write!(f, "Reasoning"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelEntry {
    pub model: String,
    #[serde(default = "default_context")]
    pub context: u64,
    #[serde(default)]
    pub tier: ModelTier,
    #[serde(default)]
    pub pricing: Option<PricingPair>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricingPair {
    pub input: f64,
    pub output: f64,
    #[serde(default)]
    pub cache_read: f64,
    #[serde(default)]
    pub cache_write: f64,
}

fn default_context() -> u64 {
    128_000
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderEntry {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub default_model: Option<String>,
    #[serde(default)]
    pub api_key_env: Option<String>,
    #[serde(default)]
    pub base_url: Option<String>,
    pub models: Vec<ModelEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CatalogData {
    pub providers: BTreeMap<String, ProviderEntry>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModelCapabilities {
    #[serde(default)]
    pub supports_vision: bool,
    #[serde(default)]
    pub supports_tool_calling: bool,
    #[serde(default)]
    pub supports_streaming: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelCard {
    pub model: String,
    pub provider: String,
    #[serde(default)]
    pub capabilities: ModelCapabilities,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_window: Option<usize>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModelsConfig {
    #[serde(default)]
    pub models: std::collections::HashMap<String, Vec<ModelCard>>,
}

impl ModelsConfig {
    pub fn load() -> anyhow::Result<Self> {
        Ok(Self::default())
    }

    pub fn get_model(&self, provider: &str, model: &str) -> Option<&ModelCard> {
        self.models
            .get(provider)
            .and_then(|models| models.iter().find(|m| m.model == model))
    }

    pub fn find_provider_and_model(&self, model: &str) -> Option<(String, &ModelCard)> {
        for (provider, models) in &self.models {
            if let Some(card) = models.iter().find(|m| m.model == model) {
                return Some((provider.clone(), card));
            }
        }
        None
    }
}

const EMBEDDED_CATALOG_YAML: &str = include_str!("catalog.yaml");

static CATALOG: OnceLock<RwLock<CatalogData>> = OnceLock::new();

pub struct ModelCatalog;

impl ModelCatalog {
    pub fn get() -> std::sync::RwLockReadGuard<'static, CatalogData> {
        let lock = CATALOG.get_or_init(|| {
            let data = Self::load_merged();
            RwLock::new(data)
        });
        lock.read().unwrap_or_else(|e| e.into_inner())
    }

    pub fn reload() {
        if let Some(lock) = CATALOG.get() {
            let data = Self::load_merged();
            if let Ok(mut guard) = lock.write() {
                *guard = data;
            }
        }
    }

    fn load_merged() -> CatalogData {
        // ============================================================
        // 方案选择记录：方案 E — 同步初始化 + 后台异步刷新
        // ============================================================
        //
        // 选择理由（2026-07-17）：
        //
        // 1. 最小改动原则：不需要修改调用链，保持同步接口
        //    - ModelCatalog::get() 被大量同步代码调用
        //    - 改为 async 会影响多个 crate（lingshu-cli, lingshu-core, lingshu-tools 等）
        //
        // 2. 性能最优：首次加载只读取本地文件，极快（<1ms）
        //    - 避免网络延迟阻塞程序启动
        //    - 避免创建额外线程的开销
        //
        // 3. 非阻塞设计：网络请求在后台异步执行
        //    - 解决 "Cannot drop a runtime" panic 问题
        //    - 不占用 Tokio worker 线程
        //    - 用户交互时不会感知到网络延迟
        //
        // 4. 渐进更新：后台更新后，后续调用自动获取最新数据
        //    - 使用 RwLock 保证并发安全
        //    - 缓存机制已存在（24小时过期）
        //
        // 5. 无需新依赖：使用标准库 std::thread 即可实现
        //    - 避免引入 async_once_cell 等新库
        //    - 保持依赖简洁
        //
        // 权衡取舍：
        //   - 首次调用可能获取的是过期缓存（最多24小时）
        //   - 但对于模型目录来说，24小时过期完全可以接受
        //   - 后台刷新会自动更新缓存，后续调用获取最新数据
        //
        // 替代方案对比：
        //   - 方案 A (spawn_blocking): 需要修改调用链为 async
        //   - 方案 B (async reqwest): 影响范围大，需要修改 Cargo.toml
        //   - 方案 C (启动时预加载): 不能完全解决问题
        //   - 方案 D (async_once_cell): 需要引入新依赖
        //   - 方案 E (当前): 最优平衡，最小改动 + 最佳性能
        // ============================================================

        let mut catalog: CatalogData =
            serde_yml::from_str(EMBEDDED_CATALOG_YAML).unwrap_or_else(|e| {
                tracing::error!(error = %e, "failed to parse embedded model catalog");
                CatalogData::default()
            });

        // 第一步：读取本地缓存（同步操作，极快）
        // 缓存机制：最多24小时过期，过期后重新下载
        let cache_path = user_catalog_cache_path();
        if let Ok(content) = std::fs::read_to_string(&cache_path)
            && let Ok(cached_data) = serde_yml::from_str(&content)
        {
            merge_catalogs(&mut catalog, &cached_data);
            tracing::debug!(path = %cache_path.display(), "loaded cached remote model catalog");
        }

        // 第二步：加载用户配置
        let user_path = user_catalog_path();
        if user_path.exists() {
            match std::fs::read_to_string(&user_path) {
                Ok(content) => match serde_yml::from_str::<CatalogData>(&content) {
                    Ok(user_data) => {
                        merge_catalogs(&mut catalog, &user_data);
                        tracing::debug!(path = %user_path.display(), "merged user model catalog");
                    }
                    Err(e) => {
                        tracing::warn!(
                            path = %user_path.display(),
                            error = %e,
                            "failed to parse user model catalog, using defaults"
                        );
                    }
                },
                Err(e) => {
                    tracing::debug!(path = %user_path.display(), error = %e, "no user model catalog");
                }
            }
        }

        // 第三步：后台异步刷新远程目录（不阻塞）
        // 检查缓存是否需要刷新（超过24小时或不存在）
        let should_fetch = if let Ok(meta) = std::fs::metadata(&cache_path) {
            if let Ok(mtime) = meta.modified() {
                if let Ok(age) = SystemTime::now().duration_since(mtime) {
                    age > Duration::from_hours(24)
                } else {
                    true
                }
            } else {
                true
            }
        } else {
            true
        };

        if should_fetch {
            std::thread::spawn(|| {
                match Self::fetch_remote_catalog() {
                    Ok(remote_data) => {
                        tracing::debug!("fetched remote model catalog, updating cache");
                        // 更新全局缓存
                        if let Some(lock) = CATALOG.get()
                            && let Ok(mut guard) = lock.write()
                        {
                            let mut data = (*guard).clone();
                            merge_catalogs(&mut data, &remote_data);
                            *guard = data;
                        }
                    }
                    Err(e) => {
                        tracing::warn!(error = %e, "failed to fetch remote model catalog, keeping cached data");
                    }
                }
            });
        }

        catalog
    }

    fn fetch_remote_catalog() -> anyhow::Result<CatalogData> {
        let cache_path = user_catalog_cache_path();
        let should_fetch = if let Ok(_cached) = std::fs::read_to_string(&cache_path) {
            if let Ok(meta) = std::fs::metadata(&cache_path) {
                if let Ok(mtime) = meta.modified() {
                    let age = SystemTime::now().duration_since(mtime)?;
                    age > Duration::from_hours(24)
                } else {
                    true
                }
            } else {
                true
            }
        } else {
            true
        };

        if !should_fetch
            && let Ok(content) = std::fs::read_to_string(&cache_path)
            && let Ok(data) = serde_yml::from_str(&content)
        {
            return Ok(data);
        }

        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(5))
            .build()?;

        let response = client
            .get("https://openrouter.ai/api/v1/models")
            .send()?
            .error_for_status()?;

        let data: serde_json::Value = response.json()?;
        let catalog = Self::parse_openrouter_response(&data);

        if let Some(parent) = cache_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let yaml_content = serde_yml::to_string(&catalog)?;
        let _ = std::fs::write(&cache_path, yaml_content);

        Ok(catalog)
    }

    fn parse_openrouter_response(data: &serde_json::Value) -> CatalogData {
        let mut providers: BTreeMap<String, ProviderEntry> = BTreeMap::new();

        if let Some(models) = data.get("data").and_then(serde_json::Value::as_array) {
            for model in models {
                let Some(id) = model.get("id").and_then(serde_json::Value::as_str) else {
                    continue;
                };
                let Some((provider_name, model_name)) = id.split_once('/') else {
                    continue;
                };

                let context_length = model
                    .get("context_length")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(128_000);

                let pricing = model.get("pricing").and_then(|p| {
                    let input = p.get("prompt").and_then(serde_json::Value::as_str)?;
                let output = p.get("completion").and_then(serde_json::Value::as_str)?;
                let input_val = input.parse::<f64>().ok()?;
                let output_val = output.parse::<f64>().ok()?;
                    Some(PricingPair {
                        input: input_val * 1_000_000.0,
                        output: output_val * 1_000_000.0,
                        cache_read: 0.0,
                        cache_write: 0.0,
                    })
                });

                let tier = if context_length >= 1_000_000 {
                    ModelTier::Reasoning
                } else if context_length >= 200_000 {
                    ModelTier::Standard
                } else {
                    ModelTier::Fast
                };

                let provider_entry = providers.entry(provider_name.to_string()).or_insert_with(|| {
                    ProviderEntry {
                        label: provider_name.to_string(),
                        default_model: None,
                        api_key_env: None,
                        base_url: None,
                        models: Vec::new(),
                    }
                });

                if provider_entry.default_model.is_none() {
                    provider_entry.default_model = Some(model_name.to_string());
                }

                provider_entry.models.push(ModelEntry {
                    model: model_name.to_string(),
                    context: context_length,
                    tier,
                    pricing,
                });
            }
        }

        CatalogData { providers }
    }

    pub fn catalog_provider_id(raw: &str) -> String {
        match raw.trim().to_ascii_lowercase().as_str() {
            "claude" => "anthropic".to_string(),
            "gemini" => "google".to_string(),
            "copilot" | "vscode-copilot" | "vscode" => "copilot".to_string(),
            "grok" => "xai".to_string(),
            "lm-studio" | "lm_studio" => "lmstudio".to_string(),
            "open-router" | "open_router" => "openrouter".to_string(),
            "nvidia-nim" | "nim" => "nvidia".to_string(),
            "vertex" | "vertex-ai" | "vertex_ai" => "vertexai".to_string(),
            "azure-openai" | "azure_openai" | "azureopenai" => "azure".to_string(),
            "aws-bedrock" | "aws_bedrock" | "aws bedrock" => "bedrock".to_string(),
            other => other.to_string(),
        }
    }

    fn parse_model_spec(spec: &str) -> Option<ParsedModelSpec> {
        let trimmed = spec.trim();
        if trimmed.is_empty() {
            return None;
        }
        let (provider_raw, model_tail) = trimmed.split_once('/')?;
        if model_tail.trim().is_empty() {
            return None;
        }
        let model_name = normalize_model_name(provider_raw, model_tail);
        let catalog_provider = Self::catalog_provider_id(provider_raw);
        let runtime_provider = normalize_provider_name(provider_raw);
        if catalog_provider.is_empty() || model_name.is_empty() {
            return None;
        }
        Some(ParsedModelSpec {
            display: format!("{catalog_provider}/{model_name}"),
            catalog_provider,
            runtime_provider,
            model_name,
        })
    }

    fn resolved_from_parsed(parsed: ParsedModelSpec, context_window: u64) -> ResolvedModelSpec {
        ResolvedModelSpec {
            display: parsed.display,
            catalog_provider: parsed.catalog_provider,
            runtime_provider: parsed.runtime_provider,
            model_name: parsed.model_name,
            context_window,
        }
    }

    pub fn default_context_for_provider(provider: &str) -> Option<u64> {
        let cat = Self::get();
        let entry = cat.providers.get(provider)?;
        if let Some(ref default_model) = entry.default_model
            && let Some(ctx) = Self::context_window(provider, default_model)
        {
            return Some(ctx);
        }
        entry.models.first().map(|m| m.context)
    }

    fn context_window_for_parsed(parsed: &ParsedModelSpec) -> u64 {
        Self::context_window(&parsed.catalog_provider, &parsed.model_name)
            .or_else(|| Self::default_context_for_provider(&parsed.catalog_provider))
            .unwrap_or_else(default_context)
    }

    pub fn resolve_spec(spec: &str) -> Option<ResolvedModelSpec> {
        let parsed = Self::parse_model_spec(spec)?;
        let context_window = Self::context_window(&parsed.catalog_provider, &parsed.model_name)?;
        Some(Self::resolved_from_parsed(parsed, context_window))
    }

    pub fn resolve_spec_lenient(spec: &str) -> Option<ResolvedModelSpec> {
        let parsed = Self::parse_model_spec(spec)?;
        let context_window = Self::context_window_for_parsed(&parsed);
        Some(Self::resolved_from_parsed(parsed, context_window))
    }

    pub fn equivalent_model_specs(a: &str, b: &str) -> bool {
        match (Self::resolve_spec_lenient(a), Self::resolve_spec_lenient(b)) {
            (Some(left), Some(right)) => {
                left.runtime_provider == right.runtime_provider
                    && left.model_name == right.model_name
            }
            _ => a.trim().eq_ignore_ascii_case(b.trim()),
        }
    }

    pub fn context_window_for_spec(spec: &str) -> Option<u64> {
        Self::resolve_spec_lenient(spec).map(|resolved| resolved.context_window)
    }

    pub fn provider_ids() -> Vec<String> {
        let cat = Self::get();
        cat.providers.keys().cloned().collect()
    }

    pub fn models_for_provider(provider: &str) -> Vec<(String, String)> {
        let cat = Self::get();
        cat.providers
            .get(provider)
            .map(|p| {
                p.models
                    .iter()
                    .map(|m| {
                        let display = format!("{provider}/{}", m.model);
                        (display, m.model.clone())
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn flat_catalog() -> Vec<(String, String, String)> {
        let cat = Self::get();
        let mut result = Vec::new();
        for (pid, entry) in &cat.providers {
            for m in &entry.models {
                let display = format!("{pid}/{}", m.model);
                result.push((display, pid.clone(), m.model.clone()));
            }
        }
        result
    }

    pub fn grouped_catalog() -> Vec<(String, Vec<String>)> {
        let cat = Self::get();
        cat.providers
            .iter()
            .map(|(pid, entry)| {
                let models: Vec<String> = entry.models.iter().map(|m| m.model.clone()).collect();
                (pid.clone(), models)
            })
            .collect()
    }

    pub fn default_model_for(provider: &str) -> Option<String> {
        let cat = Self::get();
        let entry = cat.providers.get(provider)?;
        if let Some(ref dm) = entry.default_model {
            Some(format!("{provider}/{dm}"))
        } else {
            entry
                .models
                .first()
                .map(|m| format!("{provider}/{}", m.model))
        }
    }

    pub fn context_window(provider: &str, model: &str) -> Option<u64> {
        let cat = Self::get();
        cat.providers.get(provider).and_then(|p| {
            p.models
                .iter()
                .find(|m| m.model == model)
                .map(|m| m.context)
        })
    }

    pub fn pricing_for(provider: &str, model: &str) -> Option<PricingPair> {
        let cat = Self::get();
        cat.providers.get(provider).and_then(|p| {
            p.models
                .iter()
                .find(|m| m.model == model)
                .and_then(|m| m.pricing.clone())
        })
    }

    pub fn provider_label(provider: &str) -> String {
        let cat = Self::get();
        cat.providers
            .get(provider)
            .map(|p| {
                if p.label.is_empty() {
                    provider.to_string()
                } else {
                    p.label.clone()
                }
            })
            .unwrap_or_else(|| provider.to_string())
    }

    pub fn provider_api_key_env(provider: &str) -> Option<String> {
        let cat = Self::get();
        cat.providers
            .get(provider)
            .and_then(|p| p.api_key_env.clone())
            .filter(|s| !s.is_empty())
    }

    pub fn provider_base_url(provider: &str) -> Option<String> {
        let cat = Self::get();
        cat.providers
            .get(provider)
            .and_then(|p| p.base_url.clone())
            .filter(|s| !s.is_empty())
    }

}

pub struct ProviderConfig {
    pub api_key_env: Option<String>,
    pub base_url: Option<String>,
}

impl ModelCatalog {
    pub fn provider_config(provider: &str) -> Option<ProviderConfig> {
        let cat = Self::get();
        cat.providers.get(provider).map(|entry| ProviderConfig {
            api_key_env: entry.api_key_env.clone(),
            base_url: entry.base_url.clone(),
        })
    }
}

fn merge_catalogs(base: &mut CatalogData, user: &CatalogData) {
    for (pid, user_entry) in &user.providers {
        let base_entry = base
            .providers
            .entry(pid.clone())
            .or_insert_with(|| ProviderEntry {
                label: String::new(),
                default_model: None,
                api_key_env: None,
                base_url: None,
                models: Vec::new(),
            });

        if !user_entry.label.is_empty() {
            base_entry.label = user_entry.label.clone();
        }

        if user_entry.default_model.is_some() {
            base_entry.default_model = user_entry.default_model.clone();
        }

        if user_entry.api_key_env.is_some() {
            base_entry.api_key_env = user_entry.api_key_env.clone();
        }

        if user_entry.base_url.is_some() {
            base_entry.base_url = user_entry.base_url.clone();
        }

        for um in &user_entry.models {
            if let Some(bm) = base_entry.models.iter_mut().find(|m| m.model == um.model) {
                *bm = um.clone();
            } else {
                base_entry.models.push(um.clone());
            }
        }
    }
}

fn user_catalog_path() -> PathBuf {
    dirs::home_dir()
        .map(|h| h.join(".lingshu").join("models.yaml"))
        .unwrap_or_else(|| PathBuf::from(".lingshu/models.yaml"))
}

fn user_catalog_cache_path() -> PathBuf {
    dirs::home_dir()
        .map(|h| h.join(".lingshu").join("cache").join("remote_catalog.yaml"))
        .unwrap_or_else(|| PathBuf::from(".lingshu/cache/remote_catalog.yaml"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_catalog_parses() {
        let cat: CatalogData =
            serde_yml::from_str(EMBEDDED_CATALOG_YAML).expect("embedded catalog YAML must parse");
        assert!(!cat.providers.is_empty(), "catalog must have providers");
        assert!(cat.providers.contains_key("anthropic"), "missing anthropic");
        assert!(cat.providers.contains_key("bedrock"), "missing bedrock");
        assert!(cat.providers.contains_key("copilot"), "missing copilot");
        assert!(cat.providers.contains_key("openai"), "missing openai");
    }

    #[test]
    fn singleton_loads() {
        let cat = ModelCatalog::get();
        assert!(!cat.providers.is_empty());
    }

    #[test]
    fn flat_catalog_not_empty() {
        let flat = ModelCatalog::flat_catalog();
        assert!(!flat.is_empty());
    }

    #[test]
    fn resolve_spec_accepts_copilot_runtime_alias() {
        let resolved = ModelCatalog::resolve_spec("copilot/claude-haiku-4.5")
            .expect("copilot haiku should resolve");
        assert_eq!(resolved.catalog_provider, "copilot");
        assert_eq!(resolved.runtime_provider, "vscode-copilot");
        assert_eq!(resolved.display, "copilot/claude-haiku-4.5");
        assert_eq!(resolved.model_name, "claude-haiku-4.5");
        assert_eq!(resolved.context_window, 200_000);
    }

    #[test]
    fn resolve_spec_accepts_vscode_copilot_alias() {
        let resolved = ModelCatalog::resolve_spec("vscode-copilot/gpt-5-mini")
            .expect("vscode-copilot alias should resolve");
        assert_eq!(resolved.catalog_provider, "copilot");
        assert_eq!(resolved.runtime_provider, "vscode-copilot");
        assert_eq!(resolved.display, "copilot/gpt-5-mini");
    }

    #[test]
    fn resolve_spec_lenient_accepts_discovered_lmstudio_model() {
        assert!(ModelCatalog::resolve_spec("lmstudio/liquid/lfm2.5-1.2b").is_none());
        let resolved = ModelCatalog::resolve_spec_lenient("lmstudio/liquid/lfm2.5-1.2b")
            .expect("dynamic lmstudio model");
        assert_eq!(resolved.display, "lmstudio/liquid/lfm2.5-1.2b");
        assert_eq!(resolved.runtime_provider, "lmstudio");
        assert_eq!(
            resolved.context_window,
            ModelCatalog::default_context_for_provider("lmstudio").unwrap_or(default_context())
        );
    }

    #[test]
    fn resolve_spec_lenient_preserves_catalog_context_window() {
        let strict = ModelCatalog::resolve_spec("anthropic/claude-haiku-4.5").expect("catalog");
        let lenient =
            ModelCatalog::resolve_spec_lenient("anthropic/claude-haiku-4.5").expect("lenient");
        assert_eq!(strict.context_window, lenient.context_window);
    }

    #[test]
    fn resolve_spec_lenient_accepts_nested_openrouter_model_id() {
        let resolved = ModelCatalog::resolve_spec_lenient("openrouter/openai/gpt-5.4")
            .expect("nested model id");
        assert_eq!(resolved.model_name, "openai/gpt-5.4");
        assert_eq!(resolved.catalog_provider, "openrouter");
    }

    #[test]
    fn equivalent_model_specs_normalizes_provider_aliases() {
        assert!(ModelCatalog::equivalent_model_specs(
            "lmstudio/liquid/lfm2.5-1.2b",
            "lm-studio/liquid/lfm2.5-1.2b"
        ));
        assert!(ModelCatalog::equivalent_model_specs(
            "copilot/claude-haiku-4.5",
            "vscode-copilot/claude-haiku-4.5"
        ));
        assert!(!ModelCatalog::equivalent_model_specs(
            "lmstudio/liquid/lfm2.5-1.2b",
            "lmstudio/other-model"
        ));
    }

    #[test]
    fn catalog_provider_id_normalizes_aliases() {
        assert_eq!(
            ModelCatalog::catalog_provider_id("vscode-copilot"),
            "copilot"
        );
        assert_eq!(ModelCatalog::catalog_provider_id("gemini"), "google");
        assert_eq!(ModelCatalog::catalog_provider_id("claude"), "anthropic");
    }

    #[test]
    fn default_model_resolution() {
        let dm = ModelCatalog::default_model_for("copilot");
        assert!(dm.is_some(), "copilot should have a default model");
        let dm = dm.expect("checked");
        assert!(dm.starts_with("copilot/"));
    }

    #[test]
    fn merge_adds_new_provider() {
        let mut base = CatalogData::default();
        let mut user = CatalogData::default();
        user.providers.insert(
            "custom-test".into(),
            ProviderEntry {
                label: "Test".into(),
                default_model: Some("test-model".into()),
                api_key_env: None,
                base_url: None,
                models: vec![ModelEntry {
                    model: "test-model".into(),
                    context: 8000,
                    tier: ModelTier::Fast,
                    pricing: None,
                }],
            },
        );
        merge_catalogs(&mut base, &user);
        assert!(base.providers.contains_key("custom-test"));
    }

    #[test]
    fn merge_overrides_existing_model() {
        let mut base = CatalogData::default();
        base.providers.insert(
            "test".into(),
            ProviderEntry {
                label: "".into(),
                default_model: None,
                api_key_env: None,
                base_url: None,
                models: vec![ModelEntry {
                    model: "m1".into(),
                    context: 1000,
                    tier: ModelTier::Standard,
                    pricing: None,
                }],
            },
        );
        let mut user = CatalogData::default();
        user.providers.insert(
            "test".into(),
            ProviderEntry {
                label: "Override".into(),
                default_model: None,
                api_key_env: None,
                base_url: None,
                models: vec![ModelEntry {
                    model: "m1".into(),
                    context: 99999,
                    tier: ModelTier::Reasoning,
                    pricing: None,
                }],
            },
        );
        merge_catalogs(&mut base, &user);
        let entry = &base.providers["test"];
        assert_eq!(entry.label, "Override");
        assert_eq!(entry.models[0].context, 99999);
    }
}