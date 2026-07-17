# lingshu-core

## 模块职责

**智能体编排引擎** - 将 LLM 调用与工具执行组合成目标导向的对话循环，负责模型路由、上下文压缩、系统提示组装和会话管理。

### 核心功能

- `Agent` 与 `AgentBuilder`：构建可热插拔模型、支持流式输出、绑定会话的智能体
- `conversation::execute_loop`：ReAct 工具调用循环（最多 90 轮迭代）
- `prompt_builder`：从身份、记忆、技能、AGENTS.md 等约 12 个来源组装系统提示
- `compression`：上下文压缩，包括结构性回退与基于 LLM 的摘要
- `model_catalog`：管理多提供商模型目录（用户可通过 YAML 覆盖默认配置）
- `model_router`：提供商工厂与智能路由
- `pricing`：按提供商计算 token 成本
- `sub_agent_runner`：子代理委托运行器

## 架构演进

### 当前状态

单智能体 ReAct 循环，所有实现直接暴露在 `src/` 顶层，接口通过 `src/ids/` 定义。

### 目标架构

采用真门面模式（True Facade Pattern），与其他 crates 保持一致：

```text
lingshu-core/
├── src/
│   ├── lib.rs              # 公共入口，仅导出 ids
│   ├── ids/                # 公共接口定义（稳定）
│   │   ├── agent.rs        # 旧接口（逐步淘汰）
│   │   ├── conversation.rs # 旧接口（逐步淘汰）
│   │   ├── orchestrator.rs # 新：编排器抽象
│   │   ├── capability.rs   # 新：能力注册与调用
│   │   ├── event.rs        # 新：统一事件模型
│   │   ├── task.rs         # 新：任务契约
│   │   └── memory_gateway.rs # 新：记忆读写边界
│   └── app/                # 内部实现（可替换）
│       ├── agent/          # Agent 实现
│       ├── conversation/   # ReAct 循环实现
│       └── orchestrator/   # 编排器实现
└── tests/                  # 验收测试
```

### 演进路线

1. **阶段一**：在 `src/ids/` 新增编排层接口（orchestrator / capability / event / task / memory_gateway）
2. **阶段二**：在 `src/app/` 新增 `ReActOrchestrator` 实现，包装现有 `execute_loop`
3. **阶段三**：实现 `BrainExecutorOrchestrator`（大小脑架构）验证新抽象
4. **阶段四**：将旧实现逐步迁移到 `src/app/`
5. **阶段五**：淘汰旧 `ids/` 接口

## 接口定义 (IDS)

### 新接口（编排层）

```rust
// 统一事件模型
pub enum Event {
    UserMessage { text: String },
    MemoryRecalled { snippets: Vec<String> },
    ToolCompleted { task_id: String, result: TaskResult },
    CronTriggered { job_id: String },
    SubAgentFinished { agent_id: String, result: TaskResult },
}

// 能力抽象
#[async_trait]
pub trait Capability: Send + Sync + 'static {
    fn name(&self) -> &str;
    fn supported_tasks(&self) -> Vec<TaskKind>;
    async fn invoke(&self, task: Task) -> Result<TaskResult, CapabilityError>;
}

// 编排器抽象
#[async_trait]
pub trait Orchestrator: Send + Sync + 'static {
    fn name(&self) -> &str;
    async fn handle_event(
        &self,
        event: Event,
        session: &mut SessionState,
        registry: &CapabilityRegistry,
    ) -> Result<OrchestratorOutcome, OrchestratorError>;
}

// 任务契约
pub struct Task {
    pub task_id: String,
    pub kind: TaskKind,
    pub goal: String,
    pub expected_output: String,
    pub tools: Vec<String>,
    pub termination: Termination,
    pub context: TaskContext,
}

pub struct TaskResult {
    pub summary: String,
    pub detail: Option<String>,
    pub traces: Vec<TaskTrace>,
    pub success: bool,
}
```

### 旧接口（逐步淘汰）

```rust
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

```text
lingshu-core/
├── src/
│   ├── lib.rs              # 公共入口，仅导出 ids
│   ├── ids/                # 公共接口定义
│   │   ├── mod.rs          # IDS 总入口
│   │   ├── agent.rs        # 旧：Agent / AgentBuilder
│   │   ├── conversation.rs # 旧：ExecuteLoopDelegateCtx
│   │   ├── config.rs       # 旧：配置接口
│   │   ├── model_router.rs # 旧：模型路由接口
│   │   ├── prompt_builder.rs # 旧：提示词构建接口
│   │   ├── context_engine.rs # 旧：上下文引擎接口
│   │   ├── goal_judge.rs   # 旧：目标判断接口
│   │   ├── orchestrator.rs # 新：编排器抽象
│   │   ├── capability.rs   # 新：能力注册与调用
│   │   ├── event.rs        # 新：统一事件模型
│   │   ├── task.rs         # 新：任务契约
│   │   └── memory_gateway.rs # 新：记忆读写边界
│   ├── app/                # 内部实现（逐步迁移）
│   │   └── orchestrator/   # 编排器实现
│   │       ├── mod.rs
│   │       ├── react.rs    # ReActOrchestrator
│   │       └── brain_executor.rs # BrainExecutorOrchestrator
│   ├── agent.rs            # 旧实现（待迁移）
│   ├── conversation.rs     # 旧实现（待迁移）
│   ├── prompt_builder.rs   # 旧实现（待迁移）
│   ├── compression.rs      # 旧实现（待迁移）
│   ├── model_catalog.rs    # 旧实现（待迁移）
│   ├── model_router.rs     # 旧实现（待迁移）
│   ├── pricing.rs          # 旧实现（待迁移）
│   └── sub_agent_runner.rs # 旧实现（待迁移）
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
- 新功能必须通过 `src/ids/` 定义接口，实现放在 `src/app/`。
- 旧接口标记为逐步淘汰，不新增功能。

## 演进计划

### 阶段一：定义新 IDS（1-2 周）

| 任务 | 描述 |
|------|------|
| ids/event.rs | 定义统一事件模型 |
| ids/capability.rs | 定义能力抽象与注册表 |
| ids/orchestrator.rs | 定义编排器抽象 |
| ids/task.rs | 定义任务契约与结果 |
| ids/memory_gateway.rs | 定义记忆读写边界 |

### 阶段二：实现 ReActOrchestrator（1-2 周）

| 任务 | 描述 |
|------|------|
| app/orchestrator/react.rs | 包装现有 `execute_loop` |
| 更新 lib.rs | 导出新 IDS |
| 测试 | 验证 ReActOrchestrator 与现有功能等价 |

### 阶段三：实现 BrainExecutorOrchestrator（2-3 周）

| 任务 | 描述 |
|------|------|
| app/orchestrator/brain_executor.rs | 大小脑架构实现 |
| 测试 | 验证大小脑模式与 ReAct 模式切换 |

### 阶段四：旧实现迁移（持续进行）

| 任务 | 描述 |
|------|------|
| app/agent/ | 迁移 Agent 实现 |
| app/conversation/ | 迁移 ReAct 循环实现 |
| app/compression/ | 迁移压缩实现 |
| app/prompt_builder/ | 迁移提示词构建实现 |

### 阶段五：淘汰旧 IDS（持续进行）

| 任务 | 描述 |
|------|------|
| 删除 ids/agent.rs | 当上层模块迁移完成后 |
| 删除 ids/conversation.rs | 当上层模块迁移完成后 |
| 更新依赖方 | lingshu-cli / lingshu-acp / lingshu-sdk 迁移到新 IDS |