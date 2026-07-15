# lingshu-tools

## 模块职责

**工具执行层** - 提供统一的工具注册中心、工具处理 trait 和 30+ 内置工具实现，让 Lingshu 能够读取文件、运行命令、浏览网页、执行代码、调用 MCP 服务器等，并在每个边界执行安全检查。

### 核心功能

- `ToolRegistry`：集中式工具注册表
- `ToolHandler` trait：定义工具标准接口
- 30+ 内置工具，覆盖以下工具集：
  - `file`：`file_read`、`file_write`、`file_patch`、`file_search`
  - `terminal`：`terminal`（本地/SSH/Docker/Modal 后端）、`process`（后台进程）
  - `web`：`web`（搜索+提取+爬取）、`browser`（无头 Chrome CDP）
  - `memory`：`memory`（MEMORY.md / USER.md 读写）
  - `skills`：`skills`、`skills_hub`、`skills_guard`
  - `session`：`session_search`（FTS5 历史搜索）
  - `delegation`：`delegate_task`、`mixture_of_agents`
  - `code_execution`：`execute_code`（沙箱执行器）
  - `mcp`：`mcp_client`（stdio + HTTP Bearer，JSON-RPC 2.0）
  - `vision`：`vision`（多模态图像分析）
  - `tts`：`tts`（文本转语音）
  - `transcribe`：`transcribe`（音频转文本）
  - `misc`：`todo`、`cron`、`clarify`、`checkpoint`、`advanced`、`pdf_to_markdown`、`homeassistant`
- 每个内置工具在执行前调用 lingshu-security 安全扫描

## 接口定义 (IDS)

所有对外接口通过 `src/registry.rs` 和 `src/toolset.rs` 暴露：

```rust
use lingshu_tools::registry::*;

// 注册表
pub struct ToolRegistry;
impl ToolRegistry {
    pub fn default() -> Self;        // 所有内置工具
    pub fn empty() -> Self;
    pub fn register(&mut self, tool: Box<dyn ToolHandler>);
    pub fn get(&self, name: &str) -> Option<&dyn ToolHandler>;
}

// 工具处理 trait
#[async_trait]
pub trait ToolHandler: Send + Sync {
    fn name(&self) -> &'static str;
    fn toolset(&self) -> &'static str;
    fn emoji(&self) -> &'static str;
    fn schema(&self) -> ToolSchema;
    async fn execute(&self, args: Value, ctx: &ToolContext) -> Result<String, ToolError>;
}

// 注册辅助
pub struct RegisteredTool;
```

## 接口关系

| 上游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-core | `ToolRegistry` / `ToolHandler` | 在 ReAct 循环中调用工具 |
| lingshu-cli | `ToolRegistry` / 斜杠命令 | 工具发现与管理 |
| lingshu-cron | `ids::CronStore` | cron 工具调用 |

| 下游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-security | `ids::*` | 路径/URL/命令/技能安装前安全扫描 |
| lingshu-llm | `ids::LlmClient` | 部分工具内部调用 LLM |
| lingshu-types | 类型依赖 | 共享 ToolSchema、ToolError 等 |

## 验收指标

### 功能指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 内置工具可用率 | 100% | 每个工具至少一个集成测试 |
| 工具注册/查找成功率 | 100% | 注册表操作测试 |
| 文件操作安全拦截率 | 100% | 路径遍历用例测试 |
| 命令注入安全拦截率 | ≥99% | 30+ 危险模式用例测试 |

### 质量指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 单元测试覆盖率 | ≥80% | `cargo tarpaulin` |
| 编译警告 | 零 | `cargo clippy` |
| 文档覆盖率 | 100% | `cargo doc` |
| 未使用依赖 | 零 | `cargo udeps` |

## 目录结构

```
lingshu-tools/
├── src/
│   ├── lib.rs              # 公共入口
│   ├── registry.rs         # ToolRegistry、ToolHandler、ToolContext
│   ├── toolsets.rs         # CORE_TOOLS 定义
│   └── tools/              # 各工具实现
│       ├── file.rs
│       ├── terminal.rs
│       ├── web.rs
│       ├── memory.rs
│       ├── skills.rs
│       ├── session.rs
│       ├── delegation.rs
│       ├── code_execution.rs
│       ├── mcp.rs
│       ├── vision.rs
│       ├── tts.rs
│       ├── transcribe.rs
│       └── misc.rs
├── tests/                  # 验收测试
└── README.md               # 任务书
```

## 依赖约束

- 不直接依赖 lingshu-cli
- 通过 lingshu-security 执行所有安全校验
- 通过 lingshu-llm 在需要时调用 LLM
- 通过 lingshu-types 共享工具相关类型
- 新增工具通过 `inventory` 或显式注册接入 `ToolRegistry`
