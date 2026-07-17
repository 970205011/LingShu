# lingshu-types

## 模块职责

**共享类型层** - 为整个 Lingshu 项目提供零业务逻辑的基础类型，包括消息、工具 schema、角色、错误和配置形状，确保所有 crate 使用同一套语言，避免循环依赖。

### 核心功能

- 消息类型：`Message`、`Role`（system / user / assistant / tool）
- 工具类型：`ToolSchema`、`ToolCall`、`ToolResult`、`ToolError`
- 配置类型：`ModelConfig`、`AppConfig`、`Platform`
- 错误类型：`LingshuError`（顶层、兼容 anyhow 的错误枚举）
- 所有类型均实现 `Serialize` / `Deserialize`，保证 JSON 往返一致性

## 接口定义 (IDS)

所有对外类型通过 `src/` 顶层模块暴露，消费者直接 `use`：

```rust
use lingshu_types::*;

// 消息
pub struct Message;
pub enum Role { System, User, Assistant, Tool }

// 工具
pub struct ToolSchema;
pub struct ToolCall;
pub struct ToolResult;
pub struct ToolError;

// 配置
pub struct ModelConfig;
pub struct AppConfig;
pub enum Platform;

// 错误
pub enum LingshuError;
```

## 接口关系

| 上游模块 | 接口方式 | 说明 |
|---------|---------|------|
| 所有其他 crate | 直接 `use lingshu_types::*` | 共享基础类型 |

| 下游模块 | 接口方式 | 说明 |
|---------|---------|------|
| 无 | 类型 crate 不依赖业务 crate | 避免循环依赖 |

## 验收指标

### 功能指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| JSON 序列化/反序列化成功率 | 100% | 所有类型 round-trip 测试 |
| 跨 crate 类型一致性 | 100% | 编译期保证 |
| 类型导出完整率 | 100% | 消费者所需类型均在 `lib.rs` 可见 |

### 质量指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 单元测试覆盖率 | ≥80% | `cargo tarpaulin` |
| 编译警告 | 零 | `cargo clippy` |
| 文档覆盖率 | 100% | `cargo doc` |
| 未使用依赖 | 零 | `cargo udeps` |

## 目录结构

```
lingshu-types/
├── src/
│   ├── lib.rs          # 公共入口，统一导出所有类型
│   ├── message.rs      # Message、Role
│   ├── tool.rs         # ToolSchema、ToolCall、ToolResult、ToolError
│   ├── config.rs       # ModelConfig、AppConfig、Platform
│   └── error.rs        # LingshuError
├── tests/              # 验收测试
└── README.md           # 任务书
```

## 依赖约束

- **仅依赖序列化/时间/UUID/正则等基础库**，不依赖任何业务 crate
- 禁止在此 crate 中编写业务逻辑
- 所有类型必须可 `Serialize` / `Deserialize`
- 不直接依赖 lingshu-core、lingshu-tools、lingshu-cli 等
