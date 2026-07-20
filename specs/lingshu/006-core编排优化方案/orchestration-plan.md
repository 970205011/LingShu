# Lingshu Core 编排架构最终方案

> 状态：定稿 v3（阶段0测量完成，阶段2降级执行）
> 位置：specs/lingshu/006-core编排优化方案/
> 读者：core / cli / gateway / skills 维护者
> 定位声明：**这是基础设施投资，不是用户体验改善项目。** 它给未来的 Plan / Workflow / 大小脑提供挂载点；主战场 ReAct 循环本身的质量问题不在本方案范围内。
> 阶段0测量结果：**12.25% 命中率**（11628条消息，171个skills），触发止损条件 → 阶段2降级为"只做manifest字段，不建路由器"

---

## 1. 问题定义

执行内核是 ReAct 循环（`crates/lingshu-core/src/conversation.rs` 的 `execute_loop`）。CORE 能力已通过各 crate 的 `ids/` 门面暴露，**拆分没问题，决策才是问题**。

编排决策当前分散在四个互不统属的地方：

| 决策 | 现在谁在做 | 位置 |
|---|---|---|
| 用不用 skill | 模型自由裁量 | `core/src/prompt_builder.rs` + `tools/src/tools/skills.rs` |
| 回合算不算结束 | `CompletionPolicy` | `core/src/completion_assessor.rs` |
| 要不要继续跑（goal 续跑） | goals loop，上层手动调用 | `core/src/goals/loop_manager.rs` |
| 任务派发给 worker | kanban dispatcher 独立循环，spawn_fn 在 gateway 接线 | `core/src/kanban/dispatcher.rs` + `gateway/src/run.rs` |

直接后果：skill 选择玄学、kanban/todo 像补丁、`execute_loop` 持续膨胀、架构不可切换。

## 2. 设计原则

1. **先测量，后路由**。没有命中率数据不建路由器，没有回放评测不改行为。
2. **先立协议，再谈拆 crate**。复杂度在 loop 里，不在 crate 边界上。
3. **ReAct 是默认与兜底**。任何模式失败、低置信度、超时，统一降级。
4. **编排层只做决策**：决定这轮怎么跑、什么时候停、失败后去哪；不替模型安排每一步。
5. **一切依赖走 ids 窄接口**，执行器不认具体实现。
6. **每个阶段零行为变化起步，检查点达标才推进**。

## 3. 最终架构

```text
CLI / Gateway / IDE
        │
        ▼
   Orchestrator（决策层，唯一）
        │
        ├─ 回合前  ModeResolver.resolve(ctx) → TurnPlan
        │
        ├─ 执行    ExecutorRegistry 按 mode 分发
        │           ├── ReactExecutor        包装现有 Agent/execute_loop（默认）
        │           ├── SkillExecutor        大小脑结构化执行（见 §5）
        │           ├── WorkflowExecutor     DAG/固定流程（后续）
        │           └── KanbanWorkerExecutor fork_isolated worker
        │
        ├─ 回合后  PostTurnPolicy.decide(ctx) → PostTurnAction
        │           【只管本回合】Done / Continue / FallbackToReact
        │           【kanban 周期调度不进这里，见 §4.4】
        │
        ▼
   CoreIds（窄接口门面）
   llm / tools(含 shortlist) / sessions / skills / kanban / goals / context_engine / steering
```

归位原则：**todo 是状态，goals 是策略，kanban 是队列，workflow 是流程，skill 是任务包——都是"能力"；只有 Orchestrator 是"决策者"。**

## 4. 核心协议与关键语义

### 4.1 类型定义

```rust
pub enum ExecutionMode {
    React,                           // 默认：边做边想
    Skill { slug: String },          // 确定性命中，大小脑执行
    Workflow { id: String },
    KanbanWorker { task_id: String },
}

pub struct TurnPlan {
    pub mode: ExecutionMode,
    pub enabled_toolsets: Vec<String>,
    pub preloaded_skills: Vec<String>,
    pub skill_shortlist: Vec<String>,   // React 模式下 skill_view 只暴露这些
    pub model_override: Option<String>,
    pub max_iterations: Option<u32>,
    pub route_reason: String,           // 强制记录
}

pub enum PostTurnAction {
    Done,
    Continue { prompt: String },          // goal 续跑
    FallbackToReact { reason: String, context: FallbackContext },
}

pub struct FallbackContext {
    pub summary: String,                  // 失败模式的结构化摘要（见 §4.3）
    pub blacklist: Vec<ExecutionMode>,    // 本会话禁止重试的模式
}
```

### 4.2 TurnPlan 的消费方式（修正：不做投影）

**否决原方案的"投影到 AgentConfig"**。`AgentConfig`（200+ 字段）不是为模式切换设计的，投影会产生隐式第二配置系统。

正确方向反过来：

- `execute_loop` 初始化段（约 834–1034 行）**直接消费 TurnPlan**——它本来就在这里算 toolset 过滤和 skill 摘要，改成从 TurnPlan 取。
- `AgentConfig` 只作为**默认 ModeResolver 的输入**（默认 TurnPlan 从 AgentConfig 派生，行为=现状）。
- 阶段 0 不全量收窄 AgentConfig，只立规矩：**新增代码不许再直接读 AgentConfig 做模式相关决策**。

### 4.3 Fallback 语义（原方案空白，必须定义）

模式执行失败后进入 ReAct 时：

1. **上下文继承 = 摘要继承**：注入的是结构化 `TaskResult` 摘要（做了什么、失败原因、已完成的子步骤），**不注入原始工具输出和错误堆栈**。摘要由执行器在失败路径上同步生成（模板化，不额外调 LLM）。
2. **模式级防循环**：每会话维护 `(mode, target)` 失败计数；同一模式对同一目标失败 ≥2 次 → 加入会话黑名单，本回合 PostTurnPolicy 不得再选它。工具级 `DuplicateToolCallDetector` 保持不变，两层防线。
3. **React 接管后 skill_view 黑名单**：导致失败的 skill 在本会话内从 shortlist 移除，防止模型在 ReAct 里又加载同一个 skill 形成循环。

### 4.4 PostTurnPolicy 的职责边界（修正：缩小统一范围）

**只管"本回合结束后怎么办"**：Done / Continue（goal 续跑、shadow judge 信号）/ FallbackToReact。

**kanban 周期调度不进来**——它和当前会话无关、由后台 tick 驱动，硬塞只会让接口变宽泛。kanban 只做一个改动：`spawn_fn` 的接线权从 gateway 移到 Orchestrator（阶段 4），调度循环本身不动。

### 4.5 模式切换时机

- 模式只在**回合边界**生效，回合中途不切换。
- 回合中的外部干预走现有 `steering_channel`，仅为建议性注入，不强制换模式。

## 5. Skill 模式 = 大小脑结构化执行

Skill 命中后不走 ReAct，走大小脑流水线。**关键约束：小脑不用 LLM 自由填参数**（避免双 LLM 成本和 schema 漂移）。

```text
用户输入 → 命中 Skill { slug }
  │
  ├─ 大脑（一次 LLM 调用）
  │    输入：skill bundle 全文 + 用户输入 + 候选工具 schema（shortlist）
  │    输出：完整执行计划 = [Step]，每个 Step 含完整 tool-call JSON
  │          （工具名 + 全部参数，不留空给小脑猜）
  │
  ├─ 校验（无 LLM，纯确定性）
  │    按 tool schema 校验每个 Step 的参数
  │    失败 → 仅一次 LLM 修复重试；再失败 → FallbackToReact
  │
  ├─ 小脑执行（无 LLM）
  │    逐步 dispatch 经 CoreIds.tools（安全审批、路径策略照常生效）
  │    重试、异常捕获、日志
  │
  └─ 大脑（一次 LLM 调用，可复用同一会话）
       汇总 TaskResult → 组装给用户/会话的回复
```

```rust
pub struct TaskPacket {                 // 大脑 → 小脑
    pub task_id: String,
    pub skill: String,
    pub steps: Vec<PlannedStep>,        // 参数已填完，小脑不发散
}
pub struct PlannedStep {
    pub step: String,
    pub tool: String,
    pub input: serde_json::Value,       // 必须通过 schema 校验
    pub retryable: bool,
}
pub struct TaskResult {                 // 小脑 → 大脑
    pub task_id: String,
    pub status: TaskStatus,             // Success / Failed / NeedClarify
    pub completed_steps: Vec<String>,
    pub data: Option<serde_json::Value>,
    pub error: Option<String>,
}
```

**领域小脑**（SSH / Git / 文件 / 文档……）不拆成独立执行器，落地为 **skill manifest 声明的候选工具集** + `ToolGateway.shortlist()` 的过滤结果。按领域聚合，不按单工具拆。

**LLM 调用预算**：正常路径 = 2 次（规划 + 汇总）；校验失败 = +1；对比 ReAct 的多轮循环，命中时仍显著省 token。

## 6. Skill 路由：先测量，后建设

```text
用户输入
  ├─ 1. 显式调用（/skill-slug、CLI 参数）     → SkillExecutor（链路已存在）
  ├─ 2. 确定性匹配（manifest triggers / file_patterns / 平台）
  │      置信度 ≥ 阈值                         → SkillExecutor
  ├─ 3. 小模型分类（可选，阶段 2 后期再评估）
  └─ 4. 都不命中                               → ReactExecutor（shortlist 收窄）
```

- manifest 新增字段：`triggers`、`intents`、`file_patterns`。
- **shadow 模式**：只记录路由决策不接管，观测达标后才接管（阈值见 §8 阶段 2 检查点）。
- 顺手收敛：`render_skill_bundle` 在 lingshu-skills 与 lingshu-tools 的双实现统一到 lingshu-skills。

## 7. 子系统归位

| 系统 | 定位 | 去向 |
|---|---|---|
| todo | 会话内草稿纸，抗压缩回注 | 保持为工具，永不升级成架构 |
| goals | 单会话续跑策略 | 并入 PostTurnPolicy（阶段 3），上层不再手动调 `goal_evaluate_after_turn` |
| kanban | 跨会话任务队列 + 调度 | 调度循环不动；仅 spawn_fn 接线移入 Orchestrator（阶段 4） |
| workflow/DAG | 固定流程 | 一种 ModeExecutor，节点内可调 skill / tool / ReAct（后续阶段） |
| skills | 任务包 | 双通道：回合前确定性路由 + 回合内 skill_view（shortlist 收窄） |

## 8. 分阶段计划与检查点

每阶段结构：**任务 → 检查点（量化验收）→ 止损条件**。检查点不达标，不进入下一阶段。

### 阶段 0：度量先行（前置，阻塞一切）

任务：
- [ ] 建最小回放评测：固定 20–50 条真实历史输入，可重复跑、可对比行为差异（golden replay）
- [ ] 离线统计：用现有 skill 名单+描述对历史会话做匹配，产出**命中率基线报告**
- [ ] 立规矩：新增代码不得直接读 `AgentConfig` 做模式决策（lint/review 层面）

检查点：
- 回放评测可一键运行，输出 diff 报告
- 命中率报告产出，数据落档

止损：
- **命中率 < 15%** → 阶段 2 整体降级为"只做 manifest 字段"，不建路由器，方案在阶段 1 后收尾
- 命中率 15%–40% → 只做确定性规则路由，不做小模型分类
- 命中率 > 40% → 按原计划在阶段 2 后期评估小模型分类

### 阶段 1：立协议（零行为变化）

任务：
- [ ] 定义 `ExecutionMode / TurnPlan / PostTurnAction / FallbackContext / ModeResolver / PostTurnPolicy / ModeExecutor / CoreIds`，经 `core/src/ids/` 导出
- [ ] `execute_loop` 初始化段改为**直接消费 TurnPlan**（toolset 过滤、skill 摘要从这里取）；默认 ModeResolver 从 AgentConfig 派生 TurnPlan = 现状
- [ ] PostTurnPolicy 默认实现 = 包装现有 `DefaultCompletionPolicy`
- [ ] 日志：`request_id / mode / route_reason / PostTurnAction` 强制落盘

检查点：
- golden replay 对全部基线输入 **diff = 0**（行为完全一致）
- 日志中每条回合记录都有 mode + route_reason

止损：
- replay 出现任何 diff → 不进入阶段 2，先修到 0

### 阶段 2：Skill manifest 字段（降级执行）

> **阶段0测量结果：12.25% 命中率 < 15% 阈值 → 触发止损条件**
> 降级为：只做 manifest 字段解析和结构化，不建路由器，不实现 SkillExecutor。
> 保留 `Skill { slug }` ExecutionMode 作为预留，待未来命中率提升后启用。
> 使用用户提供的 `.trae/skills` 目录（171个技能）进行分析。

任务：
- [ ] manifest 增加 `triggers / intents / file_patterns` 字段解析（frontmatter）
- [ ] 实现 `extract_skill_manifest()` 函数，统一解析所有 manifest 字段
- [ ] 收敛 `render_skill_bundle` 双实现到 lingshu-skills

检查点：
- 所有 171 个 skill 的 manifest 字段可正确解析
- `extract_skill_manifest()` 测试覆盖常见 frontmatter 格式

止损：
- 解析失败率 > 10% → 简化字段定义，只保留 triggers

### 阶段 3：向量化 Skill 路由（语义匹配 + 偏好排序）

> 依赖：lingshu-embedding crate（已存在）
> 比触发词更精准：用用户输入的向量与技能描述向量做余弦相似度匹配

任务：
- [ ] 在 `ModeResolver` 中新增 `VectorModeResolver`，支持语义相似度匹配
- [ ] 技能向量预计算与缓存（加载时计算一次，后续复用）
- [ ] 使用频次/成功率排序（越成功的技能越靠前）
- [ ] 触发词作为向量检索的元数据过滤条件（可选）
- [ ] shadow 模式：只记录路由决策不接管

检查点：
- 语义匹配命中率 ≥ 触发词匹配命中率
- shadow 模式不影响现有行为
- 技能向量缓存有效（加载后不再重复计算）

止损：
- 语义匹配命中率 < 触发词 → 回滚，继续使用触发词方案

### 阶段 4：回合后决策统一（限本回合）

任务：
- [ ] goals 续跑（`evaluate_goal_after_turn` → `next_continuation_prompt`）移入 PostTurnPolicy
- [ ] shadow judge 信号并入同一张决策表
- [ ] CLI / gateway 移除手动 goal 续跑调用

检查点：
- goal 续跑 golden 测试全部通过（行为与现状一致）

止损：
- 回归失败 → 回滚本阶段，goals 维持上层手动调用

### 阶段 5：kanban 归编排（只做接线）

任务：
- [ ] `spawn_fn` 接线从 gateway 移入 Orchestrator；worker 注册为 `KanbanWorkerExecutor`
- [ ] gateway 退回纯传输层
- [ ] todo 定位文档化（不动代码）

检查点：
- kanban watcher / reaper / worker 生命周期回归测试通过

止损：
- 回归失败 → 回滚，kanban 维持现状（它本来就能工作）

### 阶段 6：物理拆分（可选）

判据（三者同时满足）：稳定 ids trait + 独立测试 + 超过一个消费方。
候选终点：`lingshu-orchestrator` / `lingshu-agent`（ReAct 运行时）/ `lingshu-work`（goals+kanban）/ core 退化为 contracts + facade。
**拆不出来就永远不拆。**

## 9. 新能力（补丁）准入规则

任何新子系统进入前回答五个问题，否则不许碰 `conversation.rs`：

1. 你是**能力**还是**决策**？能力注册进 CoreIds；决策进 ModeResolver / PostTurnPolicy。
2. 状态作用域：会话内（todo 型）还是持久化（kanban 型）？
3. 需要独立调度器吗？需要则由 Orchestrator 挂载，不许自己起后台循环。
4. ids 暴露什么窄接口？
5. 失败了降级成什么？（默认答案必须是 ReAct，且说明摘要怎么写）

## 10. 风险登记

| 风险 | 缓解 |
|---|---|
| 路由错误体验退化 | 阶段 0 先测量；shadow 先行；阈值配置化；永远保留 FallbackToReact |
| 调试跨层 | request_id / mode / route_reason 强制日志 |
| fallback 上下文污染 | 摘要继承，原始工具输出不进 ReAct 上下文 |
| 模式死循环 | 模式级失败计数 + 会话黑名单 + skill_view 黑名单 |
| 行为漂移 | 每阶段 golden replay diff = 0 才推进 |
| 过早拆 crate / 热加载 | 阶段 5 判据不满足不做 |
| 方案烂尾 | 每阶段有止损条件，允许中途收尾且系统仍处于一致状态 |

## 11. 明确不做（Non-goals）

- 不做运行时热加载脚本化编排（用户自定义 Python/JS 架构）
- 不把对话主流程 DAG 化；DAG 只是一种 ModeExecutor
- 不在回合中途切换模式
- 不重构 tool 执行层与安全审批层（在 CoreIds 之后，对所有模式统一生效）
- 不全量收窄 `AgentConfig`（只限制新增代码）
- 不解决 ReAct 循环本身的推理质量问题（上下文压缩、跑偏等另立项目）

## 12. 决策记录（为什么这么定）

| 决策 | 否决的替代方案 | 理由 |
|---|---|---|
| TurnPlan 由 execute_loop 直接消费 | 投影到 AgentConfig | 200+ 字段的优先级语义会制造隐式第二配置系统 |
| PostTurnPolicy 只管本回合 | 统一 kanban 周期调度 | 触发时机/数据来源不同，强行统一接口必然变宽泛 |
| kanban 只移 spawn_fn 接线 | kanban 调度器进编排层 | 它能工作，动它只有架构洁癖收益，回归风险实打实 |
| 小脑不用 LLM 填参数 | 大小脑双 LLM 自由协作 | 双 LLM 成本 + schema 漂移；结构化计划+校验更稳 |
| 阶段 0 只做度量+立规矩 | 全量收窄 AgentConfig | 无用户可见收益，且投影方式变了设计要返工 |
| 先测量后路由 | 直接建路由器 | 命中率决定 ROI 上限，<15% 时建路由器是纯浪费 |
