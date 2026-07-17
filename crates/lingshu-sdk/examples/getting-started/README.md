# lingshu-sdk examples / getting-started

## 模块职责

**入门学习路径** - 为首次接触 Lingshu Rust SDK 的用户提供最快的首次成功体验，从最小示例到 richer 的响应元数据和记忆持久化。

### 核心功能

- 引导用户运行 `basic_usage.rs`：最小的可用智能体
- 引导用户运行 `full_conversation.rs`：包含响应元数据和成本信息
- 引导用户运行 `memory_usage.rs`：展示记忆读写
- 保持示例简短、可运行、可扩展

## 接口定义 (IDS)

示例直接调用 `lingshu_sdk` 公共 API，无额外对外接口。

```rust
use lingshu_sdk::*;

// 入门示例入口
// examples/basic_usage.rs
// examples/full_conversation.rs
// examples/memory_usage.rs
```

## 接口关系

| 上游模块 | 接口方式 | 说明 |
|---------|---------|------|
| 新用户 | 阅读本 README 并运行示例 | 学习 SDK |

| 下游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-sdk | `SdkAgent` / `SdkConfig` | 入门示例依赖的 SDK 接口 |

## 验收指标

### 功能指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 示例可运行率 | 100% | `cargo run --example basic_usage -p lingshu-sdk` 等 |
| 首次成功时间 | <5分钟 | 新用户从阅读到运行成功 |
| 覆盖基础工作流 | 100% | chat、stream、memory |

### 质量指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 示例代码可读性 | 高 | 单文件示例 < 200 行 |
| 无外部付费 API 依赖 | 是 | 默认使用本地 Ollama |

## 目录结构

```
lingshu-sdk/examples/getting-started/
├── README.md              # 本任务书
├── ../basic_usage.rs      # 最小示例
├── ../full_conversation.rs # 完整对话
└── ../memory_usage.rs     # 记忆读写
```

## 依赖约束

- 仅依赖 `lingshu-sdk` 公共 API
- 不直接依赖 lingshu-core、lingshu-cli 等内部 crate
- 本地必须启动 Ollama 并拉取 `gemma4:latest` 或对应模型

## 如何运行

```bash
ollama pull gemma4:latest

cargo run --example basic_usage -p lingshu-sdk

cargo run --example full_conversation -p lingshu-sdk
```

## 下一步

熟悉本路径后，可继续阅读 [../business/README.md](../business/README.md) 了解业务场景示例。
