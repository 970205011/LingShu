# lingshu-sdk examples / business

## 模块职责

**业务场景演示路径** - 为产品演示、利益相关者走查和内部工具构思提供可直接展示的业务示例，覆盖客服、销售、运营和数据分析等场景。

### 核心功能

- 提供 `business_case_showcase.rs`：客服分流、高管摘要、销售准备
- 提供 `session_aware_support.rs`：上下文感知客户交互
- 提供 `cost_aware_review.rs`：在降低成本的同时保持质量
- 提供 `multi_agent.rs`：专家智能体协作
- 展示 SDK 在真实业务场景中的价值

## 接口定义 (IDS)

示例直接调用 `lingshu_sdk` 公共 API，无额外对外接口。

```rust
use lingshu_sdk::*;

// 业务示例入口
// examples/business_case_showcase.rs
// examples/session_aware_support.rs
// examples/cost_aware_review.rs
// examples/multi_agent.rs
```

## 接口关系

| 上游模块 | 接口方式 | 说明 |
|---------|---------|------|
| 产品/业务人员 | 运行示例进行演示 | 展示 SDK 业务价值 |

| 下游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-sdk | `SdkAgent` / `SdkConfig` / `SdkSession` / `MemoryManager` | 业务示例依赖的 SDK 接口 |

## 验收指标

### 功能指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 业务示例可运行率 | 100% | 每个示例都能编译并通过 |
| 演示价值清晰 | 是 | 示例输出可直接用于演示 |
| 覆盖主要业务场景 | ≥4 | 客服、销售、运营、数据分析 |

### 质量指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 示例输出可理解 | 是 | 非技术利益相关者可阅读 |
| 无外部付费 API 依赖 | 是 | 默认使用本地 Ollama |

## 目录结构

```
lingshu-sdk/examples/business/
├── README.md                    # 本任务书
├── ../business_case_showcase.rs # 综合业务场景
├── ../session_aware_support.rs  # 上下文感知客服
├── ../cost_aware_review.rs      # 成本敏感审阅
└── ../multi_agent.rs            # 多智能体协作
```

## 依赖约束

- 仅依赖 `lingshu-sdk` 公共 API
- 不直接依赖 lingshu-core、lingshu-cli 等内部 crate
- 本地必须启动 Ollama 并拉取对应模型

## 如何运行

```bash
cargo run --example business_case_showcase -p lingshu-sdk
```

这是展示业务价值最快的入口。

## 快速演示

运行上述命令后，示例会展示客服分流、高管摘要和销售准备等工作流，适合在会议或 POC 中直接演示。
