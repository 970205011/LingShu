# lingshu-state

## 模块职责

**持久化层** - 提供 SurrealDB 会话数据库、配置管理、内存存储、技能存储等持久化能力。

### 核心功能

- 会话管理：存储和查询 LLM 会话记录
- Kanban 管理：任务看板和分解追踪
- 数据库管理：SurrealDB 生命周期管理
- 统计分析：会话洞察和报告生成

## 接口定义 (IDS)

所有对外接口通过 `ids/` 目录定义，消费者应仅使用这些接口：

```rust
use lingshu_state::ids::*;

// 会话数据库
pub struct SessionDb;
pub struct SessionRecord;
pub struct SessionSummary;
pub struct SessionSearchHit;
pub struct DailyActivity;
pub struct SessionStats;

// Kanban
pub struct KanbanDb;
pub struct KanbanTask;
pub struct KanbanStatus;
pub struct KanbanComment;
pub struct KanbanRun;

// SurrealDB 管理
pub fn ensure_surreal_running() -> Result<()>;
pub fn surreal_status() -> Status;
pub fn surreal_stop() -> Result<()>;
```

## 接口关系

| 上游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-cli | `ids::SessionDb`, `ids::KanbanDb` | 会话管理、看板操作 |
| lingshu-core | `ids::SessionDb` | 会话持久化 |
| lingshu-gateway | `ids::SessionDb` | 会话状态存储 |

| 下游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-types | 类型依赖 | 共享数据结构 |

## 验收指标

### 功能指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 会话存储成功率 | ≥99.9% | 创建和查询会话 |
| 数据库启动时间 | <5s | 测量 surreal_start |
| 查询响应时间 P99 | <100ms | 查询会话列表 |
| 数据一致性 | 100% | 并发写入测试 |

### 质量指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 单元测试覆盖率 | ≥80% | `cargo tarpaulin` |
| 编译警告 | 零 | `cargo clippy` |
| 文档覆盖率 | 100% | `cargo doc` |

## 目录结构

```
lingshu-state/
├── src/
│   ├── ids/                # 公共接口定义 (IDS)
│   │   ├── kanban.rs       # Kanban 看板管理
│   │   ├── session.rs      # 会话数据库
│   │   └── surreal.rs      # SurrealDB 后端管理
│   ├── app/                # 内部实现
│   │   ├── session_db_surreal.rs
│   │   ├── surreal_backend.rs
│   │   ├── kanban_db_surreal.rs
│   │   ├── kanban_board.rs
│   │   └── kanban_worker_context.rs
│   └── lib.rs              # 极简入口
├── tests/                  # 验收测试
└── README.md               # 任务书
```

## 依赖约束

- 不直接依赖 lingshu-cli
- 通过 lingshu-types 与其他模块共享类型
- 使用 SurrealDB 作为持久化后端
