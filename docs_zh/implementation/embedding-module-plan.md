# EdgeCrab 向量嵌入模块实施计划

> **目标**: 创建 `edgecrab-embedding` crate，实现文本向量嵌入功能
> **预计工期**: 2 周
> **最后更新**: 2025-07-11
> **依赖**: SurrealDB 已完成迁移（见 storage-refactor-plan.md）

---

## 一、背景与动机

### 1.1 为什么需要向量嵌入？

| 搜索方式 | 能力 | 局限性 |
|----------|------|--------|
| **BM25 关键词** | 精确匹配、快速 | 无法理解语义相似性 |
| **向量搜索** | 语义理解、模糊匹配 | 需要嵌入模型、计算开销 |
| **混合搜索** | 兼顾精确与语义 | 实现复杂度高 |

**核心价值**：
- 用户搜索 "如何部署服务" 可以匹配到 "服务器部署流程"
- 跨语言搜索支持（中英文混合）
- 更智能的会话检索

### 1.2 为什么云端优先？

| 方案 | 优点 | 缺点 |
|------|------|------|
| **云端 API** | 无需本地资源、模型更新及时 | 需要网络、有 API 成本 |
| **本地模型** | 离线可用、无 API 成本 | 模型文件大（2-4GB）、占用资源 |
| **混合方案** | 最佳容错性 | 实现复杂 |

**决策**：云端优先（硅基流动），本地作为降级选项

---

## 二、架构设计

### 2.1 模块结构

```
edgecrab-embedding/
├── Cargo.toml
├── src/
│   ├── lib.rs              # 公开接口
│   ├── config.rs           # EmbeddingConfig 配置结构
│   ├── cloud.rs            # 云端 API 调用（硅基流动等）
│   ├── local.rs            # 本地模型接口（调用外部服务）
│   ├── fallback.rs         # 降级策略
│   └── error.rs            # 错误类型
```

### 2.2 核心接口

```rust
/// 嵌入模型接口
pub trait EmbeddingModel: Send + Sync {
    /// 将文本转换为向量
    async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, EmbeddingError>;
    
    /// 获取向量维度
    fn dimension(&self) -> usize;
    
    /// 模型名称
    fn model_name(&self) -> &str;
}

/// 嵌入服务（带降级）
pub struct EmbeddingService {
    primary: Box<dyn EmbeddingModel>,    // 云端优先
    fallback: Option<Box<dyn EmbeddingModel>>, // 本地降级
    enabled: bool,
}

impl EmbeddingService {
    /// 创建服务实例
    pub fn new(config: &EmbeddingConfig) -> Result<Self, EmbeddingError>;
    
    /// 嵌入文本（自动降级）
    pub async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, EmbeddingError>;
    
    /// 检查是否启用
    pub fn is_enabled(&self) -> bool;
}
```

### 2.3 降级策略

```
调用流程：
1. 检查 embedding.enabled
   ├─ false → 返回 EmbeddingError::Disabled，调用方降级到 BM25
   └─ true → 继续

2. 尝试云端 API
   ├─ 成功 → 返回向量
   └─ 失败 → 检查 local.enabled

3. 尝试本地模型
   ├─ 成功 → 返回向量
   └─ 失败 → 返回错误，调用方降级到 BM25
```

---

## 三、云端 API 实现

### 3.1 硅基流动 API

**文档**: https://api-docs.siliconflow.cn/docs/api/rerank-post

**请求示例**:
```bash
curl -X POST https://api.siliconflow.cn/v1/embeddings \
  -H "Authorization: Bearer $SILICONFLOW_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "model": "BAAI/bge-reranker-v2-m3",
    "input": ["文本1", "文本2"],
    "encoding_format": "float"
  }'
```

**响应格式**:
```json
{
  "object": "list",
  "data": [
    {
      "object": "embedding",
      "index": 0,
      "embedding": [0.123, -0.456, ...]
    }
  ],
  "model": "BAAI/bge-reranker-v2-m3",
  "usage": {
    "prompt_tokens": 100,
    "total_tokens": 100
  }
}
```

### 3.2 实现代码

```rust
// cloud.rs

use reqwest::Client;
use serde::{Deserialize, Serialize};

pub struct CloudEmbedding {
    client: Client,
    api_key: String,
    endpoint: String,
    model: String,
    dimension: usize,
}

#[derive(Serialize)]
struct EmbeddingRequest {
    model: String,
    input: Vec<String>,
    #[serde(rename = "encoding_format")]
    encoding_format: String,
}

#[derive(Deserialize)]
struct EmbeddingResponse {
    data: Vec<EmbeddingData>,
}

#[derive(Deserialize)]
struct EmbeddingData {
    embedding: Vec<f32>,
}

impl CloudEmbedding {
    pub fn new(api_key: String, model: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            endpoint: "https://api.siliconflow.cn/v1/embeddings".to_string(),
            model,
            dimension: 1024, // bge-reranker-v2-m3 维度
        }
    }
}

#[async_trait]
impl EmbeddingModel for CloudEmbedding {
    async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, EmbeddingError> {
        let request = EmbeddingRequest {
            model: self.model.clone(),
            input: texts.to_vec(),
            encoding_format: "float".to_string(),
        };

        let response = self.client
            .post(&self.endpoint)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&request)
            .send()
            .await?
            .json::<EmbeddingResponse>()
            .await?;

        Ok(response.data.into_iter().map(|d| d.embedding).collect())
    }

    fn dimension(&self) -> usize { self.dimension }
    fn model_name(&self) -> &str { &self.model }
}
```

---

## 四、本地模型实现

### 4.1 设计原则

**关键决策**：本地模型不嵌入到 EdgeCrab 二进制中

**原因**：
- 模型文件大（2-4GB）
- 用户可选择不同模型
- 上游模型更新频繁
- 避免二进制膨胀

**实现方式**：
- 调用外部 HTTP 服务（如 Ollama、LocalAI）
- 或用户自定义的嵌入服务

### 4.2 外部服务接口

```rust
// local.rs

pub struct LocalEmbedding {
    client: Client,
    endpoint: String,  // 例如: http://localhost:11434/api/embeddings
    model: String,
    dimension: usize,
}

impl LocalEmbedding {
    pub fn new(endpoint: String, model: String, dimension: usize) -> Self {
        Self {
            client: Client::new(),
            endpoint,
            model,
            dimension,
        }
    }
}

#[async_trait]
impl EmbeddingModel for LocalEmbedding {
    async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, EmbeddingError> {
        // 调用外部服务
        // Ollama: POST /api/embeddings
        // LocalAI: POST /v1/embeddings
        // ...
    }
}
```

### 4.3 支持的外部服务

| 服务 | 端点 | 说明 |
|------|------|------|
| Ollama | `http://localhost:11434/api/embeddings` | 内置嵌入支持 |
| LocalAI | `http://localhost:8080/v1/embeddings` | OpenAI 兼容 |
| 自定义 | 用户配置 | 任意 OpenAI 兼容 API |

---

## 五、配置设计

### 5.1 配置结构

```yaml
# ~/.edgecrab/config.yaml
embedding:
  # 全局开关
  enabled: false  # 默认关闭
  
  # 云端配置（优先）
  cloud:
    enabled: true
    provider: "siliconflow"  # siliconflow | openai | custom
    model: "BAAI/bge-reranker-v2-m3"
    # API key 从 env 引用
    env_key: "SILICONFLOW_API_KEY"
    # 或直接配置（不推荐）
    # api_key: "sk-..."
    
  # 本地配置（降级）
  local:
    enabled: false
    endpoint: "http://localhost:11434/api/embeddings"
    model: "nomic-embed-text"
    dimension: 768
```

### 5.2 Rust 配置结构

```rust
// config.rs

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct EmbeddingConfig {
    pub enabled: bool,
    pub cloud: CloudEmbeddingConfig,
    pub local: LocalEmbeddingConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct CloudEmbeddingConfig {
    pub enabled: bool,
    pub provider: String,
    pub model: String,
    pub env_key: Option<String>,
    pub api_key: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct LocalEmbeddingConfig {
    pub enabled: bool,
    pub endpoint: String,
    pub model: String,
    pub dimension: usize,
}

impl Default for EmbeddingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            cloud: CloudEmbeddingConfig::default(),
            local: LocalEmbeddingConfig::default(),
        }
    }
}

impl Default for CloudEmbeddingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            provider: "siliconflow".to_string(),
            model: "BAAI/bge-reranker-v2-m3".to_string(),
            env_key: Some("SILICONFLOW_API_KEY".to_string()),
            api_key: None,
        }
    }
}

impl Default for LocalEmbeddingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            endpoint: "http://localhost:11434/api/embeddings".to_string(),
            model: "nomic-embed-text".to_string(),
            dimension: 768,
        }
    }
}
```

---

## 六、集成到 EdgeCrab

### 6.1 集成到 setup

在 `model` section 中增加 embedding 配置流程：

```rust
// setup.rs

fn configure_embedding(config: &mut AppConfig) {
    if !Confirm::new()
        .with_prompt("是否配置向量嵌入服务？")
        .default(false)
        .interact()
        .unwrap()
    {
        return;
    }

    // 云端配置
    let use_cloud = Confirm::new()
        .with_prompt("使用云端 API（硅基流动）？")
        .default(true)
        .interact()
        .unwrap();

    if use_cloud {
        let provider = Select::new()
            .with_prompt("选择云端提供商")
            .items(&["硅基流动", "OpenAI", "自定义"])
            .default(0)
            .interact()
            .unwrap();

        let model = Input::new()
            .with_prompt("模型名称")
            .default("BAAI/bge-reranker-v2-m3".to_string())
            .interact()
            .unwrap();

        let env_key = Input::new()
            .with_prompt("API Key 环境变量名")
            .default("SILICONFLOW_API_KEY".to_string())
            .interact()
            .unwrap();

        config.embedding.cloud.enabled = true;
        config.embedding.cloud.model = model;
        config.embedding.cloud.env_key = Some(env_key);
    }

    // 本地降级配置
    let use_local = Confirm::new()
        .with_prompt("是否配置本地模型作为降级？")
        .default(false)
        .interact()
        .unwrap();

    if use_local {
        let endpoint = Input::new()
            .with_prompt("嵌入服务端点")
            .default("http://localhost:11434/api/embeddings".to_string())
            .interact()
            .unwrap();

        config.embedding.local.enabled = true;
        config.embedding.local.endpoint = endpoint;
    }

    config.embedding.enabled = true;
}
```

### 6.2 集成到搜索

```rust
// session_db_surreal.rs

impl SessionDb {
    /// 混合搜索（BM25 + 向量）
    pub async fn search_hybrid(
        &self,
        query: &str,
        embedding_service: &EmbeddingService,
        limit: usize,
    ) -> Result<Vec<SearchResult>, AgentError> {
        // 1. BM25 搜索
        let bm25_results = self.search(query, limit).await?;

        // 2. 向量搜索（如果启用）
        let vector_results = if embedding_service.is_enabled() {
            let query_vec = embedding_service.embed(&[query.to_string()]).await?;
            self.search_by_vector(&query_vec[0], limit).await?
        } else {
            Vec::new()
        };

        // 3. 融合排序（RRF）
        Ok(Self::rrf_fusion(bm25_results, vector_results, limit))
    }

    /// 向量搜索
    pub async fn search_by_vector(
        &self,
        query: &[f32],
        limit: usize,
    ) -> Result<Vec<SearchResult>, AgentError> {
        // SurrealDB 向量搜索
        // ...
    }

    /// Reciprocal Rank Fusion 合并
    fn rrf_fusion(
        bm25: Vec<SearchResult>,
        vector: Vec<SearchResult>,
        limit: usize,
    ) -> Vec<SearchResult> {
        // RRF 算法实现
        // ...
    }
}
```

---

## 七、实施路线图

### Week 1: 基础实现

| Day | 任务 | 验证点 |
|-----|------|--------|
| 1-2 | 创建 crate 结构，实现 CloudEmbedding | 单元测试通过 |
| 3-4 | 实现 LocalEmbedding，降级策略 | 集成测试通过 |
| 5 | 配置结构，集成到 AppConfig | 编译通过 |

### Week 2: 集成与测试

| Day | 任务 | 验证点 |
|-----|------|--------|
| 1-2 | Setup 流程集成 | 交互测试通过 |
| 3-4 | SurrealDB 向量搜索集成 | E2E 测试通过 |
| 5 | 文档更新，性能测试 | 文档完整 |

---

## 八、测试计划

### 8.1 单元测试

- [ ] CloudEmbedding 嵌入测试
- [ ] LocalEmbedding 嵌入测试
- [ ] 降级策略测试
- [ ] 配置解析测试

### 8.2 集成测试

- [ ] 硅基流动 API 调用
- [ ] Ollama 本地嵌入调用
- [ ] 混合搜索测试

### 8.3 性能测试

- [ ] 单次嵌入延迟
- [ ] 批量嵌入吞吐量
- [ ] 向量搜索延迟

---

## 九、风险与缓解

| 风险 | 影响 | 缓解措施 |
|------|------|----------|
| 云端 API 不稳定 | 搜索降级 | 本地降级 + BM25 兜底 |
| 向量维度不匹配 | 搜索失败 | 配置校验 + 运行时检查 |
| 本地服务不可用 | 降级失效 | 清晰的错误提示 |

---

## 十、未来扩展

- [ ] 支持更多云端提供商（OpenAI、Cohere）
- [ ] 批量嵌入优化
- [ ] 向量缓存
- [ ] 嵌入增量更新
