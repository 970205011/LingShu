# EdgeCrab 向量嵌入模块实施计划

> **目标**: 创建 `edgecrab-embedding` crate，实现文本向量嵌入功能
> **预计工期**: 2 周
> **最后更新**: 2025-07-11
> **依赖**: SurrealDB 已完成迁移（见 storage-refactor-plan.md）
> **分支**: `feature/vector-search`
> **状态**: ✅ 基础实现完成，待测试

---

## 实施进度

### ✅ 已完成 (2025-07-11)

| 提交 | 功能 | 状态 |
|------|------|------|
| `a444f06` | 向量嵌入模块计划文档 | ✅ |
| `3125d80` | 创建 edgecrab-embedding crate | ✅ |
| `c446e3c` | 统一云端和本地为 HTTP API 模式 | ✅ |
| `ecd425b` | 添加 embedding 配置到 AppConfig | ✅ |
| `a7ff663` | fallback 继承 primary 的模型配置 | ✅ |
| `4f2b4d8` | 集成 embedding 配置到 setup 流程 | ✅ |

### 🚧 待完成

- [ ] 测试嵌入服务功能
- [ ] 向量搜索与 SurrealDB 集成
- [ ] 混合搜索实现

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

## 二、最终架构设计

### 2.1 模块结构（已实现）

```
edgecrab-embedding/
├── Cargo.toml
├── src/
│   ├── lib.rs              # 公开接口
│   ├── config.rs           # 配置结构（primary + fallback）
│   ├── model.rs            # EmbeddingModel trait
│   ├── http.rs             # HTTP API 调用（统一）
│   ├── service.rs          # 服务封装 + 自动降级
│   └── error.rs            # 错误类型
```

### 2.2 配置结构（已实现）

```yaml
# ~/.edgecrab/config.yaml
embedding:
  enabled: true
  
  # 主服务（用户配置）
  primary:
    endpoint: "https://api.siliconflow.cn/v1/embeddings"
    model: "BAAI/bge-reranker-v2-m3"
    api_key: "${SILICONFLOW_API_KEY}"  # 环境变量引用
    dimension: 1024
    api_style: "openai"
  
  # 降级服务（继承 primary 的模型配置）
  fallback:
    enabled: true
    endpoint: "http://localhost:11434/api/embeddings"
    api_key: null  # 本地不需要
```

**关键设计**：
- fallback 只需配置 `endpoint` 和 `api_key`
- `model`、`dimension`、`api_style` 继承自 primary
- 保证向量一致性，避免维度冲突

### 2.3 核心接口（已实现）

```rust
/// 嵌入模型接口
pub trait EmbeddingModel: Send + Sync {
    async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, EmbeddingError>;
    fn dimension(&self) -> usize;
    fn model_name(&self) -> &str;
}

/// 嵌入服务（带降级）
pub struct EmbeddingService {
    primary: Option<Arc<dyn EmbeddingModel>>,
    fallback: Option<Arc<dyn EmbeddingModel>>,
    enabled: bool,
}
```

### 2.4 降级策略

```
调用流程：
1. 检查 embedding.enabled
   ├─ false → 返回 EmbeddingError::Disabled，调用方降级到 BM25
   └─ true → 继续

2. 尝试 primary
   ├─ 成功 → 返回向量
   └─ 失败 → 检查 fallback.enabled

3. 尝试 fallback
   ├─ 成功 → 返回向量
   └─ 失败 → 返回错误，调用方降级到 BM25
```

---

## 三、HTTP API 实现（已实现）

### 3.1 OpenAI 风格（批次）

```rust
// 请求
{
    "model": "BAAI/bge-reranker-v2-m3",
    "input": ["文本1", "文本2"],
    "encoding_format": "float"
}

// 响应
{
    "data": [
        {"embedding": [0.123, -0.456, ...], "index": 0},
        {"embedding": [0.789, -0.123, ...], "index": 1}
    ]
}
```

### 3.2 Ollama 风格（单条）

```rust
// 请求
{
    "model": "nomic-embed-text",
    "prompt": "文本内容"
}

// 响应
{
    "embedding": [0.123, -0.456, ...]
}
```

### 3.3 自动检测 API 风格

```rust
// 通过 endpoint 或 api_style 配置自动选择
if config.is_ollama_style() {
    // Ollama: 单条请求
} else {
    // OpenAI: 批次请求
}
```

---

## 四、Setup 集成（已实现）

### 4.1 交互流程

```
$ edgecrab setup

Step 1 of 2: Model & Provider
...
Configure embedding service for vector search? (improves semantic search) [y/N] y

📝 Embedding Service Configuration
   This enables semantic search using vector embeddings.

Common endpoints:
  • SiliconFlow: https://api.siliconflow.cn/v1/embeddings
  • OpenAI:      https://api.openai.com/v1/embeddings
  • Ollama:      http://localhost:11434/api/embeddings

Embedding endpoint URL [https://api.siliconflow.cn/v1/embeddings]: 
Model name [BAAI/bge-reranker-v2-m3]: 
Vector dimension [1024]: 
API key (or env reference, optional for local) [$SILICONFLOW_API_KEY]: 

✓ Embedding service configured
```

### 4.2 配置文件生成

```yaml
embedding:
  enabled: true
  primary:
    endpoint: "https://api.siliconflow.cn/v1/embeddings"
    model: "BAAI/bge-reranker-v2-m3"
    api_key: "${SILICONFLOW_API_KEY}"
    dimension: 1024
```

---

## 五、依赖关系

```
edgecrab-embedding (新建)
    ├── edgecrab-types (workspace)
    ├── serde (workspace)
    ├── tokio (workspace)
    ├── reqwest (workspace)
    ├── async-trait (workspace)
    └── thiserror (workspace)

edgecrab-core
    └── edgecrab-embedding (新增依赖)

edgecrab-cli
    └── setup.rs (新增 configure_embedding)
```

---

## 六、测试计划

### 6.1 单元测试

- [ ] EmbeddingConfig 解析测试
- [ ] env 引用解析测试
- [ ] API 风格检测测试

### 6.2 集成测试

- [ ] 硅基流动 API 调用（需 API key）
- [ ] Ollama 本地调用（需 Ollama 运行）
- [ ] 自动降级测试

### 6.3 端到端测试

- [ ] Setup 配置生成
- [ ] 嵌入服务创建
- [ ] 向量搜索集成

---

## 七、已知问题

### 7.1 编译问题（待修复）

当前 `feature/vector-search` 分支编译失败，原因是 `refactor/surrealdb-storage` 分支的改动影响了其他模块：

- `edgecrab-tools`: SessionDb API 变更（async 方法调用问题）
- `edgecrab-migrate`: SessionDb::open 方法不存在

**解决方案**：
1. 切回 `refactor/surrealdb-storage` 分支
2. 修复 edgecrab-tools 和 edgecrab-migrate 的兼容性
3. 回到 `feature/vector-search` 测试

---

## 八、未来扩展

- [ ] 批量嵌入优化
- [ ] 向量缓存
- [ ] 嵌入增量更新
- [ ] 混合搜索（BM25 + 向量）
- [ ] SurrealDB 向量索引集成
