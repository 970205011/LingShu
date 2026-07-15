# lingshu-llm

## 模块职责

**LLM 调用抽象层** - 提供统一的 LLM 调用接口，支持多提供商、模型发现、价格估算。

### 核心功能

- 统一 LLM 客户端接口
- 多提供商支持（OpenAI 兼容）
- 模型目录（数据驱动，YAML 配置）
- 价格估算和成本保护
- Fallback 机制（主备切换）
- 图片生成支持

## 接口定义 (IDS)

所有对外接口通过 `ids/` 目录定义，消费者应仅使用这些接口：

```rust
use lingshu_llm::ids::*;

// 客户端
pub struct LlmClient;
pub struct LlmCompletion;

// 配置
pub struct LlmConfig;

// 模型
pub struct ModelCatalog;
pub struct ModelSpec;
pub struct ModelPricing;
pub fn estimate_cost(usage: &Usage, model: &str) -> f64;
pub fn get_pricing(model: &str) -> Option<ModelPricing>;

// 类型
pub struct CompletionRequest;
pub struct CompletionResponse;
pub struct Usage;

// 特征
pub trait LlmProvider;
pub trait LlmStreamHandler;
```

## 接口关系

| 上游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-core | `ids::LlmClient`, `ids::ModelCatalog` | LLM 调用 |
| lingshu-cli | `ids::LlmConfig`, `ids::ModelCatalog` | 配置和模型管理 |
| lingshu-tools | `ids::LlmClient` | 工具中的 LLM 调用 |

| 下游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-types | 类型依赖 | 共享数据结构 |

## 验收指标

### 功能指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 模型解析正确率 | ≥99% | 测试各种模型格式 |
| 价格估算准确率 | ≥99% | 对比实际 API 费用 |
| 调用成功率 | ≥99.9% | 集成测试 |
| Fallback 切换时间 | <5s | 故障模拟测试 |

### 质量指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 单元测试覆盖率 | ≥80% | `cargo tarpaulin` |
| 编译警告 | 零 | `cargo clippy` |
| 文档覆盖率 | 100% | `cargo doc` |

## 目录结构

```
lingshu-llm/
├── src/
│   ├── ids/              # 公共接口定义 (IDS)
│   │   ├── client.rs     # LLM 客户端契约
│   │   ├── config.rs     # 配置契约
│   │   ├── model.rs      # 模型目录契约
│   │   ├── types.rs      # 共享类型契约
│   │   └── traits.rs     # 核心特征契约
│   ├── app/              # 内部实现
│   │   ├── client.rs
│   │   ├── config.rs
│   │   ├── discovery.rs
│   │   ├── error.rs
│   │   ├── fallback.rs
│   │   ├── imagegen.rs
│   │   ├── model_catalog.rs
│   │   ├── model_cost_guard.rs
│   │   ├── pricing.rs
│   │   ├── traits.rs
│   │   └── types.rs
│   ├── provider/         # 提供商实现
│   │   ├── mock.rs
│   │   └── openai.rs
│   └── lib.rs            # 极简入口
├── tests/                # 验收测试
└── README.md             # 任务书
```

## 依赖约束

- 不直接依赖 lingshu-cli
- 模型定义通过 YAML 配置，不硬编码在 Rust
- 支持任意 OpenAI 兼容 API
