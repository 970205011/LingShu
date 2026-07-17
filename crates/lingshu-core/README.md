# lingshu-core

## 模块职责

**智能体编排引擎** - 将 LLM 调用与工具执行组合成目标导向的 ReAct 对话循环，负责模型路由、上下文压缩、系统提示组装和会话管理。

### 核心功能

- `Agent` 与 `AgentBuilder`：构建可热插拔模型、支持流式输出、绑定会话的智能体
- `conversation::execute_loop`：ReAct 工具调用循环（最多 90 轮迭代）
- `prompt_builder`：从身份、记忆、技能、AGENTS.md 等约 12 个来源组装系统提示
- `compression`：上下文压缩，包括结构性回退与基于 LLM 的摘要
- `model_catalog`：管理多提供商模型目录（用户可通过 YAML 覆盖默认配置）
- `model_router`：提供商工厂与智能路由
- `pricing`：按提供商计算 token 成本
- `sub_agent_runner`：子代理委托运行器

## 接口定义 (IDS)

所有对外接口通过 `src/` 顶层模块暴露，消费者应仅使用这些接口：

```rust
use lingshu_core::*;

// 智能体构建
pub struct AgentBuilder;
impl AgentBuilder {
    pub fn new(model: impl Into<String>) -> Self;
    pub fn tools(self, registry: ToolRegistry) -> Self;
    pub fn build(self) -> Result<Agent>;
}

pub struct Agent;
impl Agent {
    pub async fn chat(&self, prompt: &str) -> Result<String>;
    pub async fn chat_streaming(&self, prompt: &str, tx: UnboundedSender<StreamEvent>) -> Result<()>;
}

// 流式事件
pub enum StreamEvent {
    Token(String),
    ToolCall { name: String, args: Value },
    Done,
}

// 模型与价格
pub struct ModelCatalog;
pub struct ModelRouter;
```

## 接口关系

| 上游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-cli | `Agent` / `AgentBuilder` | TUI 中驱动对话 |
| lingshu-acp | `Agent` / `AgentBuilder` | ACP 服务器调用智能体 |
| lingshu-sdk | `Agent` / `AgentBuilder` | SDK 封装底层智能体 |

| 下游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-llm | `ids::LlmClient` / `ids::ModelCatalog` | 统一 LLM 调用与模型发现 |
| lingshu-tools | `ToolRegistry` / `ToolHandler` | 工具注册与执行 |
| lingshu-security | `ids::*` | 安全检查、批准策略 |
| lingshu-state | `ids::SessionDb` | 会话持久化 |
| lingshu-types | 类型依赖 | 共享数据结构 |

## 验收指标

### 功能指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 工具调用正确率 | ≥99% | 多步骤任务自动测试 |
| 对话循环终止率 | 100% | 单轮/多轮对话正常结束 |
| 上下文压缩有效率 | ≥90% | 长对话后不丢失关键信息 |
| 模型切换成功率 | 100% | 运行时切换模型不崩溃 |

### 质量指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 单元测试覆盖率 | ≥80% | `cargo tarpaulin` |
| 编译警告 | 零 | `cargo clippy` |
| 文档覆盖率 | 100% | `cargo doc` |
| 未使用依赖 | 零 | `cargo udeps` |

## 目录结构

```
lingshu-core/
├── src/
│   ├── lib.rs              # 公共入口
│   ├── agent.rs            # AgentBuilder + Agent
│   ├── conversation.rs     # ReAct 执行循环
│   ├── prompt_builder.rs   # 系统提示组装
│   ├── compression.rs      # 上下文压缩
│   ├── model_catalog.rs    # 模型目录
│   ├── model_router.rs     # 模型路由
│   ├── pricing.rs          # 成本计算
│   └── sub_agent_runner.rs # 子代理运行器
├── tests/                  # 验收测试
└── README.md               # 任务书
```

## 依赖约束

- 不直接依赖 lingshu-cli
- 通过 lingshu-llm 进行统一 LLM 调用，不直接引入各提供商 SDK
- 通过 lingshu-tools 获取工具注册表，不直接依赖具体工具实现
- 通过 lingshu-security 在工具调用前后执行安全检查
- 通过 lingshu-state 持久化会话
- 通过 lingshu-types 共享所有基础类型

## 关键实现规则

- 系统提示**每会话仅组装一次**并缓存；会话中**禁止重建或修改**，否则会破坏 Anthropic 的 prompt cache 并大幅增加成本。
- 唯一允许的会话中压缩操作是 `/compress`。
