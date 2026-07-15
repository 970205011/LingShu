# lingshu-sdk examples

## 模块职责

**SDK 示例集合** - 为 Lingshu Rust SDK 提供从入门到业务场景、再到 E2E 验证的可运行示例，帮助用户在几分钟内从“想试用 SDK”到达“拥有可工作的 Rust 智能体”。

### 核心功能

- 提供最小可用示例：`basic_usage.rs`
- 展示完整对话与成本信息：`full_conversation.rs`
- 展示业务场景：客服、销售、运营等：`business_case_showcase.rs`
- 展示记忆、会话、批量处理、多代理、成本敏感等高级模式
- 提供 E2E 冒烟测试：`e2e_smoke.rs`（本地 Ollama 验证）
- 按学习路径分组：入门、业务、E2E

## 接口定义 (IDS)

示例通过直接调用 `lingshu_sdk` 公共 API 实现，无额外对外接口。

```rust
use lingshu_sdk::*;

// 示例中使用的核心入口
SdkAgent::builder()
    .config(config)
    .tools(registry)
    .memory(manager)
    .session(session)
    .build()
```

## 接口关系

| 上游模块 | 接口方式 | 说明 |
|---------|---------|------|
| 学习者/开发者 | 阅读 + 运行示例 | 理解 SDK 用法 |

| 下游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-sdk | `SdkAgent` / `SdkConfig` / `SdkToolRegistry` | 所有示例依赖 SDK 公共接口 |
| lingshu-sdk/examples/getting-started | 文档 | 入门路径说明 |
| lingshu-sdk/examples/business | 文档 | 业务场景路径说明 |
| lingshu-sdk/examples/e2e | 文档 | E2E 验证路径说明 |

## 验收指标

### 功能指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 示例可编译率 | 100% | `cargo build --examples -p lingshu-sdk` |
| 示例运行成功率 | 100% | 在本地 Ollama 下运行 |
| 覆盖 SDK 主要工作流 | 100% | chat、stream、batch、fork、memory、session、tools |

### 质量指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 文档说明完整率 | 100% | 每个示例都有 README 或注释说明 |
| 编译警告 | 零 | `cargo clippy --examples -p lingshu-sdk` |

## 目录结构

```
lingshu-sdk/examples/
├── README.md                 # 本任务书
├── basic_usage.rs            # 最小可用示例
├── full_conversation.rs      # 完整对话与元数据
├── business_case_showcase.rs # 业务场景演示
├── session_aware_support.rs  # 上下文感知客服
├── cost_aware_review.rs      # 成本敏感审阅
├── multi_agent.rs            # 多智能体协作
├── memory_usage.rs           # 记忆读写
├── session_management.rs     # 会话管理
├── batch_processing.rs       # 批量处理
├── config_profiles.rs        # 配置 profile
├── model_catalog.rs          # 模型目录查询
├── parallel_research.rs      # 并行研究
├── safe_sql_agent.rs         # 安全 SQL 工具模式
├── e2e_smoke.rs              # E2E 冒烟验证
├── getting-started/          # 入门路径文档
├── business/                 # 业务路径文档
└── e2e/                      # E2E 验证路径文档
```

## 依赖约束

- 仅依赖 `lingshu-sdk` 公共 API
- 不直接依赖 lingshu-core、lingshu-cli 等内部 crate
- 示例应优先使用本地 Ollama，避免调用外部付费 API

## 快速开始

```bash
# 拉取本地模型
ollama pull gemma4:latest

# 运行最小示例
cargo run --example basic_usage -p lingshu-sdk

# 运行完整对话示例
cargo run --example full_conversation -p lingshu-sdk

# E2E 验证
cd crates/lingshu-sdk
make e2e
```

## 学习路径

1. 从 `getting-started/README.md` 开始
2. 阅读并运行 `basic_usage.rs`、`full_conversation.rs`
3. 探索 `memory_usage.rs` 或 `session_management.rs`
4. 查看 `business/README.md` 了解业务场景
5. 运行 `e2e_smoke.rs` 验证 SDK 完整性
