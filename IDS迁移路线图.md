# IDS 迁移路线图

## 现状分析

### 当前问题
- **高耦合**：多个 crate 直接访问其他 crate 的内部模块
- **硬编码**：平台名、模型名、provider 名等字符串字面量散落在各处
- **接口混乱**：没有统一的对外接口定义，消费者直接依赖内部实现
- **维护困难**：修改一个平台需要同步修改多个文件

### 已完成工作
| 阶段 | 内容 | 状态 |
|------|------|------|
| 试点 | lingshu-gateway IDS 重构 | ✅ 完成 |
| 试点 | lingshu-gateway README 任务书 | ✅ 完成 |
| 试点 | lingshu-gateway 验收测试 | ✅ 完成 |
| 审计 | 全量硬编码扫描 | ✅ 完成 |
| Phase 1 | lingshu-security IDS 重构 | ✅ 完成 |
| Phase 1 | lingshu-state IDS 重构 | ✅ 完成 |
| Phase 1 | lingshu-cron IDS 重构 | ✅ 完成 |
| Phase 1 | lingshu-llm IDS 重构 | ✅ 完成 |
| Phase 1 | lingshu-embedding IDS 重构 | ✅ 完成 |
| Phase 2 | lingshu-tools IDS 重构 | ✅ 完成 |
| Phase 2 | lingshu-lsp IDS 重构 | ✅ 完成 |
| Phase 3 | lingshu-core IDS 重构 | ✅ 完成 |
| Phase 3 | lingshu-plugins IDS 重构 | ✅ 完成 |
| Phase 4 | lingshu-acp IDS 重构 | ✅ 完成 |
| Phase 4 | lingshu-sdk-core IDS 重构 | ✅ 完成 |

## 迁移策略

### 基本原则
1. **自底向上**：从最底层 crate 开始，逐层向上迁移
2. **兼容过渡**：保留旧接口，新增 IDS 接口，逐步迁移消费者
3. **测试驱动**：每个 crate 的 IDS 完成后必须通过验收测试
4. **渐进式**：每个 crate 的迁移作为独立任务，完成一个再下一个

### 迁移顺序（按依赖拓扑）

```
Phase 1: 基础层（Level 0-1）
┌──────────────────────────────────────┐
│  lingshu-types        ✅ 已完成      │
│  lingshu-security     ✅ 已完成      │
│  lingshu-state        ✅ 已完成      │
│  lingshu-cron         ✅ 已完成      │
│  lingshu-llm          ✅ 已完成      │
│  lingshu-embedding    ✅ 已完成      │
└──────────────────────────────────────┘

Phase 2: 中间层（Level 2）
┌──────────────────────────────────────┐
│  lingshu-tools        ✅ 已完成      │
│  lingshu-lsp          ✅ 已完成      │
└──────────────────────────────────────┘

Phase 3: 核心层（Level 3）
┌──────────────────────────────────────┐
│  lingshu-core         ✅ 已完成      │
│  lingshu-plugins      ✅ 已完成      │
└──────────────────────────────────────┘

Phase 4: 应用层（Level 4）
┌──────────────────────────────────────┐
│  lingshu-gateway      ✅ 已完成      │
│  lingshu-acp          ✅ 已完成      │
│  lingshu-sdk-core     ✅ 已完成      │
└──────────────────────────────────────┘

Phase 5: 入口层（Level 5）
┌──────────────────────────────────────┐
│  lingshu-cli          ⏸️ 无需重构    │
│  lingshu-sdk          ⏸️ 无需重构    │
└──────────────────────────────────────┘
```

> **说明**：`lingshu-cli` 和 `lingshu-sdk` 作为入口层，主要职责是组装和调用下层模块，
> 它们本身不对外暴露复杂接口，因此无需独立的 IDS 重构。

## 详细计划

### Phase 1: 基础层（Level 0-1）✅ 已完成

| Crate | 耦合度 | 硬编码问题 | 状态 |
|-------|--------|-----------|------|
| lingshu-types | 0 | 无 | ✅ 已完成 |
| lingshu-security | 1 | 少量 | ✅ 已完成 |
| lingshu-state | 1 | 少量 | ✅ 已完成 |
| lingshu-cron | 2 | telegram/discord 硬编码 | ✅ 已完成 |
| lingshu-llm | 2 | 模型名硬编码 | ✅ 已完成 |
| lingshu-embedding | 1 | 少量 | ✅ 已完成 |

### Phase 2: 中间层（Level 2）✅ 已完成

| Crate | 耦合度 | 依赖的底层 crate | 状态 |
|-------|--------|----------------|------|
| lingshu-tools | 4 | security, state, cron, llm | ✅ 已完成 |
| lingshu-lsp | 3 | llm, security, tools | ✅ 已完成 |

### Phase 3: 核心层（Level 3）✅ 已完成

| Crate | 耦合度 | 依赖的中间层 crate | 状态 |
|-------|--------|------------------|------|
| lingshu-core | 5 | types, security, llm, embedding, state, tools, lsp, plugins | ✅ 已完成 |
| lingshu-plugins | 3 | types, security, state, tools | ✅ 已完成 |

### Phase 4: 应用层（Level 4）✅ 已完成

| Crate | 耦合度 | 依赖的核心层 crate | 状态 |
|-------|--------|------------------|------|
| lingshu-gateway | 3 | core, security, types, state, tools, llm | ✅ 已完成 |
| lingshu-acp | 2 | core, types, tools | ✅ 已完成 |
| lingshu-sdk-core | 4 | types, core, tools, state, security, llm | ✅ 已完成 |

### Phase 5: 入口层（Level 5）⏸️ 无需重构

| Crate | 耦合度 | 依赖的应用层 crate | 状态 |
|-------|--------|------------------|------|
| lingshu-cli | 6 | core, plugins, types, state, tools, cron, acp, gateway, llm | ⏸️ 无需重构 |
| lingshu-sdk | 1 | sdk-core, sdk-macros | ⏸️ 无需重构 |

> **说明**：`lingshu-cli` 和 `lingshu-sdk` 作为入口层，主要职责是组装和调用下层模块，
> 它们本身不对外暴露复杂接口，因此无需独立的 IDS 重构。

## 验收标准

每个 crate 的 IDS 迁移完成后，必须满足：

### 功能标准
- ✅ 编译通过，零警告
- ✅ 验收测试全部通过
- ✅ 依赖其他 crate 时只使用 `ids::*`
- ✅ 无硬编码的平台名、模型名、provider 名

### 文档标准
- ✅ 有 README.md 任务书（模块职责、接口清单、验收指标）
- ✅ 有验收测试（验证 `ids/` 中定义的每个接口）
- ✅ 代码文档覆盖率 100%

### 质量标准
- ✅ `cargo clippy` 零警告
- ✅ `cargo udeps` 零未使用依赖
- ✅ `cargo dead` 零未使用函数

## 风险评估

| 风险 | 影响 | 缓解措施 |
|------|------|---------|
| 消费者依赖旧接口 | 兼容性问题 | 保留旧接口，添加 deprecation 警告 |
| 内部重构引入 bug | 功能回归 | 全面的验收测试覆盖 |
| 迁移工作量过大 | 进度滞后 | 分阶段迁移，每个阶段独立验收 |
| 团队不熟悉新架构 | 维护困难 | 编写详细的 README 和迁移指南 |

## 完成后的架构

```
┌───────────────────────────────────────────────────────────────┐
│                      IDS 架构完成后                           │
├───────────────────────────────────────────────────────────────┤
│                                                               │
│  lingshu-cli ──────────────────────────────────────────────┐  │
│     │ (仅通过 ids::* 访问)                                  │  │
│     ▼                                                       │  │
│  ┌───────────┐  ┌───────────┐  ┌───────────┐               │  │
│  │ gateway   │  │   acp     │  │   core    │               │  │
│  │   ids/    │  │   ids/    │  │   ids/    │               │  │
│  └────┬──────┘  └────┬──────┘  └────┬──────┘               │  │
│       │              │              │                       │  │
│       ▼              ▼              ▼                       │  │
│  ┌───────────┐  ┌───────────┐  ┌───────────┐               │  │
│  │   llm     │  │   tools   │  │  plugins  │               │  │
│  │   ids/    │  │   ids/    │  │   ids/    │               │  │
│  └────┬──────┘  └────┬──────┘  └────┬──────┘               │  │
│       │              │              │                       │  │
│       ▼              ▼              ▼                       │  │
│  ┌───────────┐  ┌───────────┐  ┌───────────┐               │  │
│  │  security │  │   state   │  │   cron    │               │  │
│  │   ids/    │  │   ids/    │  │   ids/    │               │  │
│  └────┬──────┘  └────┬──────┘  └────┬──────┘               │  │
│       │              │              │                       │  │
│       └──────────────┴──────┬───────┘                       │  │
│                             ▼                               │  │
│                      ┌───────────┐                           │  │
│                      │   types   │                           │  │
│                      │   ids/    │                           │  │
│                      └───────────┘                           │  │
│                                                               │
│  特性：                                                       │
│  - 每个 crate 只通过 ids/ 对外暴露接口                        │
│  - 内部实现变更不影响外部消费                                  │
│  - 添加新平台/模型只需修改一个文件                             │
│  - 验收测试确保接口契约不变                                    │
└───────────────────────────────────────────────────────────────┘
```

## 下一步

1. **立即开始 Phase 1**：从 lingshu-security 开始，创建 `ids/` 目录和 README
2. **每完成一个 crate**：提交独立的 git commit，包含 IDS 定义、README 和验收测试
3. **定期验证**：每阶段完成后运行全量测试，确保无回归
