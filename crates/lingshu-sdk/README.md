# lingshu-sdk

## 模块职责

**Rust SDK 封装层** - 为 Rust 应用程序提供直接访问 Lingshu 智能体运行时的强类型构建 API，无需通过 CLI 或外部桥接，支持自定义工具、记忆、会话和批量/流式/分支工作流。

### 核心功能

- `SdkAgent`：封装 `chat`、`run`、`stream`、`batch`、`fork` 等工作流
- `SdkConfig`：支持 profile 感知的配置加载
- `SdkSession` / `MemoryManager`：会话与记忆持久化
- `SdkToolRegistry`：自定义工具注册
- 提供完整可运行示例，覆盖入门、业务、E2E 验证等场景

## 接口定义 (IDS)

所有对外接口通过 `src/` 顶层模块暴露：

```rust
use lingshu_sdk::*;

// 智能体
pub struct SdkAgent;
impl SdkAgent {
    pub fn builder() -> SdkAgentBuilder;
    pub async fn chat(&self, prompt: &str) -> Result<String>;
    pub async fn stream(&self, prompt: &str) -> Result<impl Stream<Item = String>>;
    pub async fn batch(&self, prompts: &[String]) -> Result<Vec<String>>;
    pub fn fork(&self) -> Self;
}

// 构建器
pub struct SdkAgentBuilder;
impl SdkAgentBuilder {
    pub fn config(self, config: SdkConfig) -> Self;
    pub fn tools(self, registry: SdkToolRegistry) -> Self;
    pub fn memory(self, manager: MemoryManager) -> Self;
    pub fn session(self, session: SdkSession) -> Self;
    pub fn build(self) -> Result<SdkAgent>;
}

// 配置、会话、记忆、工具注册表
pub struct SdkConfig;
pub struct SdkSession;
pub struct MemoryManager;
pub struct SdkToolRegistry;
```

## 接口关系

| 上游模块 | 接口方式 | 说明 |
|---------|---------|------|
| 外部 Rust 应用 | `SdkAgent` / `SdkConfig` / `SdkToolRegistry` | SDK 消费者 |

| 下游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-core | `Agent` / `AgentBuilder` | 底层智能体运行时 |
| lingshu-llm | `ids::LlmClient` / `ids::ModelCatalog` | 模型与价格 |
| lingshu-tools | `ToolRegistry` / `ToolHandler` | 自定义工具 |
| lingshu-state | `ids::SessionDb` / `ids::KanbanDb` | 会话与记忆持久化 |
| lingshu-types | 类型依赖 | 共享数据结构 |

## 验收指标

### 功能指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| SDK 工作流成功率 | ≥99% | `chat`、`run`、`stream`、`batch`、`fork` 测试 |
| 示例运行通过率 | 100% | 所有 `examples/` 可编译并通过 |
| 本地 Ollama 验证通过率 | 100% | `make e2e` |
| 自定义工具注册成功率 | 100% | 工具注册/执行测试 |

### 质量指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 单元测试覆盖率 | ≥80% | `cargo tarpaulin` |
| 编译警告 | 零 | `cargo clippy` |
| 文档覆盖率 | 100% | `cargo doc` |
| 未使用依赖 | 零 | `cargo udeps` |

## 目录结构

```
lingshu-sdk/
├── src/
│   ├── lib.rs              # 公共入口
│   ├── agent.rs            # SdkAgent、SdkAgentBuilder
│   ├── config.rs           # SdkConfig
│   ├── session.rs          # SdkSession
│   ├── memory.rs           # MemoryManager
│   ├── tools.rs            # SdkToolRegistry
│   └── error.rs            # SDK 错误类型
├── examples/               # 可运行示例
│   ├── README.md
│   ├── basic_usage.rs
│   ├── full_conversation.rs
│   ├── business_case_showcase.rs
│   ├── session_aware_support.rs
│   ├── cost_aware_review.rs
│   ├── multi_agent.rs
│   ├── memory_usage.rs
│   ├── session_management.rs
│   ├── batch_processing.rs
│   ├── config_profiles.rs
│   ├── model_catalog.rs
│   ├── parallel_research.rs
│   ├── safe_sql_agent.rs
│   └── e2e_smoke.rs
├── tests/                  # 验收测试
├── Makefile
└── README.md               # 任务书
```

## 依赖约束

- 不直接依赖 lingshu-cli
- 通过 lingshu-core 获得智能体运行时能力
- 通过 lingshu-llm 获取模型目录和价格信息
- 通过 lingshu-tools 提供/扩展工具能力
- 通过 lingshu-state 持久化会话和记忆
- 通过 lingshu-types 共享基础类型

## 快速开始

```bash
# 运行基础示例
cargo run --example basic_usage -p lingshu-sdk

# 运行业务示例
cargo run --example business_case_showcase -p lingshu-sdk

# 本地 Ollama E2E 验证
cd crates/lingshu-sdk
make e2e
```
