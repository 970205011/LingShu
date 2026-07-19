# Lingshu 编排架构方案（Orchestration Plan）

> 状态：草案，待评审
> 分支：docs/orchestration-plan
> 目标读者：core / cli / gateway 维护者

---

## 1. 背景与问题

当前系统的执行内核是 `lingshu-core` 的 ReAct 循环（`crates/lingshu-core/src/conversation.rs` 的 `execute_loop`）。CORE 能力（llm / tools / state / security / skills）已通过各 crate 的 `ids/` 门面暴露，拆分本身已经做得不错。

**真正的问题是：编排决策分散在四个互不统属的地方。**

| 决策 | 现在谁在做 | 位置 |
|---|---|---|
| 用不用 skill | 模型自由裁量（提示词里列名单，让模型自己判断"像不像"） | `core/src/prompt_builder.rs` + `tools/src/tools/skills.rs` 的 `skill_view` |
| 回合算不算结束 | `CompletionPolicy` | `core/src/completion_assessor.rs` |
| 要不要继续跑（goal 续跑） | goals loop，需上层显式调用 `goal_evaluate_after_turn` | `core/src/goals/loop_manager.rs` |
| 任务派发给 worker | kanban dispatcher 独立后台循环，spawn_fn 在 gateway 接线 | `core/src/kanban/dispatcher.rs` + `gateway/src/run.rs` |

直接后果：

1. **skill "有时用有时不用"很玄学**：没有确定性路由，结果随模型、toolset、平台过滤而波动。
2. **kanban / todo 像补丁**：todo 是 `lingshu-tools` 里的会话内工具；kanban 是"工具 + SQLite + 独立调度器"三合一，从侧面挂进 conversation loop，没有正主。
3. **`execute_loop` 持续膨胀**：会话、工具、压缩、目标、skill、审批、gateway 事件全在一个循环里。
4. **架构不可切换**：想走"确定性 Skill 直达"还是"ReAct 探索"，目前由模型心情决定，不由系统决定。

## 2. 设计原则

1. **先立协议，再谈拆 crate**。复杂度在 conversation loop 里，不在 crate 边界上。逻辑模块化跑稳之前，不新增 crate。
2. **ReAct 是默认与兜底**。任何新模式失败、低置信度、超时，统一降级回 ReAct。
3. **编排层只做决策，不做执行细节**：决定"这轮怎么跑、什么时候停、失败后去哪"，不替模型安排每一步。
4. **一切依赖走 ids 窄接口**，执行器不认具体实现。
5. **每一步零行为变化可验证**：默认 ModeResolver = 当前行为，逐阶段切换。

## 3. 目标架构（粗方向）

```text
CLI / Gateway / IDE
        │
        ▼
   Orchestrator
        │
        ├─ 回合前：ModeResolver.resolve(ctx) → TurnPlan
        ├─ 执行：  ExecutorRegistry 按 mode 分发
        │           ├── ReactExecutor      （包装现有 Agent/execute_loop，默认）
        │           ├── SkillExecutor      （确定性命中，直达执行）
        │           ├── WorkflowExecutor   （DAG/固定流程）
        │           └── KanbanWorkerExecutor（fork_isolated worker）
        │
        └─ 回合后：PostTurnPolicy.decide(ctx) → PostTurnAction
                    （统一 completion_assessor / goals 续跑 / kanban 交接 / 降级）
        │
        ▼
   CoreIds（窄接口门面）
   llm / tools / sessions / skills / kanban / goals / context_engine / steering
```

关键认知：**todo 是状态，goals 是策略，kanban 是队列，workflow 是流程——它们都是"能力"，只有 Orchestrator 是"决策者"。**

## 4. 核心协议（要新增的 ids 类型）

```rust
pub enum ExecutionMode {
    React,                           // 默认：边做边想
    Skill { slug: String },          // 确定性命中
    Workflow { id: String },
    KanbanWorker { task_id: String },
}

pub struct TurnPlan {
    pub mode: ExecutionMode,
    pub enabled_toolsets: Vec<String>,
    pub preloaded_skills: Vec<String>,
    pub model_override: Option<String>,
    pub max_iterations: Option<u32>,
    pub route_reason: String,        // 必须记录，供排查与评估
}

pub enum PostTurnAction {
    Done,
    Continue { prompt: String },         // goal 续跑走这里
    SpawnWorker(KanbanSpawnRequest),     // kanban 派发的唯一入口
    FallbackToReact { reason: String },  // 任何模式失败的降级
}

pub trait ModeResolver: Send + Sync {
    fn resolve(&self, ctx: &TurnContext) -> TurnPlan;
}

pub trait PostTurnPolicy: Send + Sync {
    fn decide(&self, ctx: &CompletionContext) -> PostTurnAction;
}

#[async_trait]
pub trait ModeExecutor: Send + Sync {
    async fn run(&self, plan: TurnPlan, core: CoreIds) -> Result<RunOutcome>;
}
```

**插入点**（已确认，无需改循环本体）：

- 回合前：`conversation.rs` 会话初始化段（约 834–1034 行），ModeResolver 在 toolset 过滤与 skill 摘要组装之前介入，输出投影到现有 `AgentConfig` 字段。
- 回合后：`CompletionPolicy` trait 已存在，Orchestrator 实现/包装它即可。
- 派生执行单元：`KanbanSpawnFn` 回调 + `Agent::fork_isolated` 是现成接口。
- 运行中干预：`steering.rs` 的 `steering_channel` 作为控制面通道。

**不对外暴露**：`LoopAction`、`build_tool_context`、prompt 缓存内部、`AgentConfig` 全量字段（200+，当前最大泄漏面，Orchestrator 只消费窄 `ModeConfig` 视图）、kanban workers 的全局 registry 本体。

## 5. Skill 路由修复（专项目标：消灭玄学选择）

现状：提示词写着"觉得匹配就 skill_view 加载，不匹配就不用"，纯模型自由裁量。

目标链路：

```text
用户输入
  ├─ 1. 显式调用：/skill-slug、CLI 参数      → 直接 SkillExecutor（链路已存在）
  ├─ 2. 确定性匹配：manifest 的 triggers / file_patterns / 平台 / 关键词
  │      置信度 ≥ 阈值                        → SkillExecutor
  ├─ 3. 小模型分类（可选）：top-k + confidence
  │      ≥ 阈值 → SkillExecutor；否则仅作候选
  └─ 4. 都不命中                              → ReactExecutor
                                                 （skill_view 只暴露 shortlist，而非全量名单）
```

配套改动：

- skill manifest 增加触发字段：`triggers`、`intents`、`file_patterns`（现有 frontmatter 只有 platforms/requires，不足以做确定性匹配）。
- 新增 **shadow 模式**：只记录"路由器本来想选什么"，实际仍走 ReAct；观测命中率/误判率达标后才真正接管。
- 收敛重复实现：`render_skill_bundle` 在 lingshu-skills 与 lingshu-tools 各有一份近似实现，统一到 lingshu-skills。

## 6. 各子系统归位

| 系统 | 定位 | 去向 |
|---|---|---|
| todo | 会话内草稿纸，抗压缩回注 | 保持为工具，永远不升级成架构 |
| goals | 单会话"要不要继续"的策略 | 并入 PostTurnPolicy，上层不再需要手动调 `goal_evaluate_after_turn` |
| kanban | 跨会话、多 agent 持久任务队列 + 调度 | 调度器保留；spawn_fn 接线从 gateway 移入 Orchestrator；worker 成为一种 ExecutionMode |
| workflow/DAG | 固定流程执行 | 一种 ModeExecutor，节点内部可调 skill / tool / ReAct |
| skills | 可复用任务包 | 双通道：回合前确定性路由（新）+ 回合内 skill_view（保留但收敛 shortlist） |

## 7. 分阶段实施计划

### 阶段 0：收窄公共面（纯防御，零行为变化）

- [ ] `AgentConfig` 不再整体 pub 导出，新增窄的 `ModeConfig` 视图供编排层使用
- [ ] 确认 conversation 内部类型（`LoopAction` 等）保持 `pub(crate)`
- [ ] 编译通过，cli / gateway 无需改动

### 阶段 1：立协议（零行为变化）

- [ ] 定义 `ExecutionMode / TurnPlan / PostTurnAction / ModeResolver / PostTurnPolicy / ModeExecutor / CoreIds`，经 `core/src/ids/` 导出
- [ ] 默认 ModeResolver 实现 = 当前行为（全量 toolset、模型自由选 skill）
- [ ] 默认 PostTurnPolicy 实现 = 包装现有 `DefaultCompletionPolicy`
- [ ] `execute_loop` 初始化段接入 ModeResolver 调用点（投影到 AgentConfig 字段）
- [ ] `TurnPlan.route_reason` 与 `PostTurnAction` 落日志（统一 request_id / mode / reason）

### 阶段 2：skill 确定性路由

- [ ] skill manifest 增加 `triggers / intents / file_patterns` 字段与解析
- [ ] 实现确定性匹配器 + 置信度阈值（配置化）
- [ ] shadow 模式上线，观测并记录路由决策
- [ ] 达标后接管：命中走 SkillExecutor；ReactExecutor 内 skill_view 只暴露 shortlist
- [ ] 收敛 `render_skill_bundle` 双实现到 lingshu-skills
- [ ] 验收：同一输入在同一配置下路由结果可复现

### 阶段 3：回合后决策统一

- [ ] goals 续跑（`evaluate_goal_after_turn` → `next_continuation_prompt`）移入 PostTurnPolicy
- [ ] shadow judge、kanban 交接信号并入同一张决策表
- [ ] CLI / gateway 移除手动 goal 续跑调用，改由编排层驱动
- [ ] 验收：goal 续跑行为与现状一致（回归测试）

### 阶段 4：kanban 归编排

- [ ] `spawn_fn` 接线从 gateway 移入 Orchestrator；kanban worker 注册为 `KanbanWorkerExecutor`
- [ ] gateway 退回纯传输层（只转发消息与事件）
- [ ] todo 不动，仅确认其定位文档化
- [ ] 验收：kanban watcher / reaper / worker 生命周期与现状一致

### 阶段 5：物理拆分（可选，只有满足判据才做）

判据（三者同时满足）：某模块有稳定 ids trait + 独立测试 + 超过一个消费方。

可能的终点形态：

- `lingshu-orchestrator`：ModeResolver / PostTurnPolicy / ExecutorRegistry
- `lingshu-agent`：ReAct 运行时（现 Agent / execute_loop）
- `lingshu-work`：goals + kanban
- `lingshu-core` 退化为 contracts + facade

拆不出来就永远不拆，逻辑模块化已够用。

## 8. 新能力（补丁）准入规则

任何新子系统进入前必须回答五个问题，否则不许碰 `conversation.rs`：

1. 你是**能力**还是**决策**？能力注册进 CoreIds；决策进 ModeResolver / PostTurnPolicy。
2. 状态作用域：会话内（todo 型）还是持久化（kanban 型）？
3. 需要独立调度器吗？需要则由 Orchestrator 挂载，不许自己起后台循环。
4. ids 暴露什么窄接口？
5. 失败了降级成什么？（默认答案必须是 ReAct）

## 9. 风险与缓解

| 风险 | 缓解 |
|---|---|
| 路由错误导致体验退化 | shadow 模式先行；阈值配置化；永远保留 FallbackToReact |
| 多一层间接调用，调试跨层 | `route_reason` / `PostTurnAction` 强制落日志，统一 request_id |
| `AgentConfig` 收窄引发编译错误潮 | 阶段 0 单独做，一次性还完 |
| 行为漂移 | 每阶段默认实现 = 现状； golden task 回归测试 |
| 过早拆 crate / 做热加载 | 阶段 5 有明确判据，不满足不做 |

## 10. 明确不做（Non-goals）

- 不做运行时热加载脚本化编排（用户自定义 Python/JS 架构）
- 不把对话主流程 DAG 化；DAG 只是一种 ModeExecutor
- 不在回合中途切换模式；模式按轮次/请求生效
- 不重构 tool 执行层与安全审批层（它们保持在 CoreIds 之后，对所有模式统一生效）
