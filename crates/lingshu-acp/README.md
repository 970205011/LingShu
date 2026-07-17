# lingshu-acp

## 模块职责

**ACP 协议服务器** - 将 Lingshu 智能体包装为符合 Agent Communication Protocol (ACP) 的服务器进程，使编辑器/IDE 能够通过 JSON-RPC 2.0 stdio 协议直接嵌入 Lingshu 能力。

### 核心功能

- ACP 服务器进程：`lingshu acp` 启动 stdio 服务
- JSON-RPC 2.0 通信：通过 stdin/stdout 与 IDE 交互
- ACP 方法实现：
  - `agent/run`：启动一次对话回合（流式返回 token）
  - `agent/list`：返回智能体元数据（名称、描述、能力）
- 与 VS Code 等编辑器集成：通过 ACP 配置直接接入智能体侧边栏
- 复用 lingshu-core 的完整能力：工具调用、持久记忆、多提供商 LLM 路由

## 接口定义 (IDS)

所有对外接口通过 `src/` 顶层模块暴露，消费者应仅使用这些接口：

```rust
use lingshu_acp::*;

// ACP 服务器
pub struct AcpServer;
impl AcpServer {
    pub fn new(agent: Agent) -> Self;
    pub async fn run_stdio(self) -> Result<()>;
}
```

## 接口关系

| 上游模块 | 接口方式 | 说明 |
|---------|---------|------|
| 外部 IDE/编辑器 | JSON-RPC 2.0 over stdio | ACP 客户端调用 |

| 下游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-core | `Agent` / `AgentBuilder` | 智能体运行时、对话循环、工具调用 |

## 验收指标

### 功能指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| ACP 协议合规性 | 100% | `agent/run`、`agent/list` 按协议返回 |
| 流式 token 到达率 | ≥99.9% | 模拟 IDE 调用并检查 `agent/run/token` 通知 |
| 启动到可通信时间 | <100ms | 测量 `lingshu acp` 首次响应延迟 |
| 多编辑器兼容 | 覆盖 VS Code | 使用 VS Code ACP 扩展手动验证 |

### 质量指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 单元测试覆盖率 | ≥80% | `cargo tarpaulin` |
| 编译警告 | 零 | `cargo clippy` |
| 文档覆盖率 | 100% | `cargo doc` |
| 未使用依赖 | 零 | `cargo udeps` |

## 目录结构

```
lingshu-acp/
├── src/
│   ├── lib.rs            # 公共入口
│   ├── server.rs         # ACP 服务器实现
│   ├── methods.rs        # agent/run、agent/list 方法处理
│   ├── transport.rs      # stdio JSON-RPC 传输层
│   └── types.rs          # ACP 协议相关类型
├── tests/                # 验收测试
└── README.md             # 任务书
```

## 依赖约束

- 不直接依赖 lingshu-cli
- 通过 lingshu-core 获得智能体运行时能力
- 通过 lingshu-types 共享消息、工具、错误等基础类型
- 不引入 GUI 或浏览器相关依赖

## 快速接入

### 启动 ACP 服务器

```bash
lingshu acp
```

### VS Code 配置示例

```json
// .vscode/settings.json
{
  "acp.agents": [
    {
      "id": "lingshu",
      "name": "Lingshu",
      "command": "lingshu",
      "args": ["acp"]
    }
  ]
}
```
