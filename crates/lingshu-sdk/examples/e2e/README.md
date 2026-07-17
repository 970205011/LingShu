# lingshu-sdk examples / e2e

## 模块职责

**E2E 验证路径** - 为需要证据而非示例的用户提供本地 Ollama 端到端验证，确认 SDK 的公共 API 在真实模型上按预期工作。

### 核心功能

- 使用 `e2e_smoke.rs` 在本地 Ollama 上运行端到端测试
- 覆盖 `chat`、`full_conversation`、`stream`、`model hot-swap`、`session export`、`session DB access`、`memory`、`tool registration`、`compression`、`reset` 等关键行为
- 输出覆盖率摘要与通过/失败状态

## 接口定义 (IDS)

示例直接调用 `lingshu_sdk` 公共 API，无额外对外接口。

```rust
use lingshu_sdk::*;

// E2E 示例入口
// examples/e2e_smoke.rs
```

## 接口关系

| 上游模块 | 接口方式 | 说明 |
|---------|---------|------|
| 验证者/CI | 运行 `cargo run --example e2e_smoke -p lingshu-sdk` | 触发验证 |

| 下游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-sdk | `SdkAgent` / `SdkSession` / `MemoryManager` / `SdkToolRegistry` | 验证对象 |

## 验收指标

### 功能指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| E2E 通过率 | 100% | `cargo run --example e2e_smoke -p lingshu-sdk` |
| 覆盖公共 API 数量 | ≥10 | 检查 e2e_smoke.rs 中调用点 |
| 本地模型可运行 | 是 | Ollama 本地模型 |

### 质量指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 无外部付费 API 依赖 | 是 | 仅使用本地 Ollama |
| 输出可读性 | 100% | 输出包含 `E2E smoke test PASSED` |

## 目录结构

```
lingshu-sdk/examples/e2e/
├── README.md          # 本任务书
└── e2e_smoke.rs       # E2E 冒烟测试代码
```

## 依赖约束

- 仅依赖 `lingshu-sdk` 公共 API
- 不直接依赖 lingshu-core、lingshu-cli 等内部 crate
- 本地必须启动 Ollama 并拉取 `gemma4:latest` 或对应模型

## 如何运行

```bash
cargo run --example e2e_smoke -p lingshu-sdk
```

## 成功标志

运行结束后应看到：

```
E2E smoke test PASSED
Rust SDK coverage target PASSED
```

如果通过，说明 Rust SDK 公共表面已按预期端到端工作。

## 主要验证文件

- [../e2e_smoke.rs](../e2e_smoke.rs)
