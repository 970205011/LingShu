# lingshu-cli

## 模块职责

**用户交互界面** - 提供 Lingshu 的终端用户界面（TUI）、引导式安装、42+ 斜杠命令、YAML 主题配置和实时流式输出，将 lingshu-core 的 Agent 打包为独立发布二进制文件。

### 核心功能

- 基于 ratatui 的全屏 TUI 聊天界面
- 首次启动引导式安装向导
- 42+ 斜杠命令：会话、模型、配置、工具、技能、记忆、分析、网关、调度、媒体等
- YAML 主题配置（`~/.lingshu/skin.yaml`）
- 实时流式输出
- 启动时间 < 50 ms
- 发布二进制零运行时依赖

## 接口定义 (IDS)

所有对外入口通过 `src/bin/lingshu.rs` 和顶层命令模块暴露：

```rust
// 主入口
pub fn main() -> Result<()>;

// 主要命令
pub enum Commands {
    Acp,        // 启动 ACP 服务器
    Migrate,    // 导入 hermes-agent 配置/会话/技能
    // 其他由命令行解析器定义
}

// 配置加载
pub fn load_config() -> Result<AppConfig>;

// 主题加载
pub fn load_theme(name: &str) -> Result<Theme>;
```

## 接口关系

| 上游模块 | 接口方式 | 说明 |
|---------|---------|------|
| 终端用户 | 命令行 / TUI | 交互入口 |

| 下游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-core | `Agent` / `AgentBuilder` | 驱动对话循环 |
| lingshu-llm | `ids::LlmConfig` / `ids::ModelCatalog` | 模型与配置管理 |
| lingshu-cron | `ids::CronStore` / `ids::Deliver` | cron 命令管理 |
| lingshu-gateway | `ids::Gateway` / `ids::PlatformRegistry` | 启动网关、查询平台 |
| lingshu-security | `ids::ApprovalPolicy` | 配置批准模式 |
| lingshu-state | `ids::SessionDb` / `ids::KanbanDb` | 会话、看板操作 |
| lingshu-tools | `ToolRegistry` | 工具发现与调用 |
| lingshu-types | 类型依赖 | 共享数据结构 |

## 验收指标

### 功能指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 启动时间 | <50ms | 冷启动测量 |
| 斜杠命令可用率 | 100% | 覆盖已声明命令 |
| 主题加载成功率 | 100% | 自定义 YAML 主题测试 |
| 首次启动引导完成率 | 100% | 新用户引导流程测试 |

### 质量指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 单元测试覆盖率 | ≥80% | `cargo tarpaulin` |
| 编译警告 | 零 | `cargo clippy` |
| 文档覆盖率 | 100% | `cargo doc` |
| 未使用依赖 | 零 | `cargo udeps` |

## 目录结构

```
lingshu-cli/
├── src/
│   ├── bin/
│   │   └── lingshu.rs     # 主入口
│   ├── main.rs            # TUI 主循环
│   ├── commands.rs        # 命令解析
│   ├── config.rs          # 配置加载
│   ├── theme.rs           # 主题管理
│   ├── slash_commands.rs  # 斜杠命令处理
│   └── setup.rs           # 首次启动向导
├── tests/                 # 验收测试
└── README.md              # 任务书
```

## 依赖约束

- 直接面向终端用户，允许依赖 lingshu-core 与所有业务 crate
- 不引入浏览器或外部 GUI 依赖
- 配置通过环境变量 `LINGSHU_*` 覆盖，保持命令行一致性

## 常用命令示例

```bash
lingshu                  # 首次启动进入引导式安装
lingshu --model anthropic/claude-opus-4.6
lingshu --profile work   # 隔离配置 + 记忆命名空间
lingshu migrate          # 导入 hermes-agent 配置/会话/技能
lingshu acp              # 启动 ACP 服务器
```
