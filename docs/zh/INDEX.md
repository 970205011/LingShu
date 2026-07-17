# Lingshu 文档

> **代码即法律。** 本项目中的每个声明都应与 `crates/` 中的源代码保持一致。如果文档与代码冲突，以代码为准。

Lingshu（灵枢）是一个 Rust 原生 AI agent：一个单一的静态二进制文件，运行 ReAct 工具循环，与所有主要 LLM 提供商通信，并从一个共享运行时服务三个前端（终端 TUI、网关、编辑器 ACP）。

## 工作空间概览

```
  ┌─────────────────────────────────────────────────────────────┐
  │                         用户界面                             │
  │  lingshu-cli (TUI)  │  lingshu-gateway  │  lingshu-acp   │
  └──────────────────────┴────────────────────┴─────────────────┘
                                  │
                    ┌─────────────▼──────────────┐
                    │        lingshu-core        │
                    │  Agent · Loop · Prompt ·   │
                    │  Compression · Routing      │
                    └─────────────┬──────────────┘
          ┌──────────────────────┬┴───────────────────────┐
          │                      │                        │
  ┌───────▼───────┐   ┌──────────▼──────┐   ┌────────────▼────┐
  │ lingshu-tools │   │  lingshu-state   │   │ lingshu-security │
  │  工具注册表    │   │  会话存储、搜索   │   │  安全扫描与策略  │
  └───────────────┘   └──────────────────┘   └─────────────────┘
          │
  ┌───────▼───────────────────────┐
  │        lingshu-types          │
  │  Message · Tool · Error ·      │
  │  Usage · Cost · Trajectory     │
  └───────────────────────────────┘

  lingshu-cron —— 定时任务解析与存储
  lingshu-migrate —— Hermes/OpenClaw → Lingshu 导入助手
```

## Crate 快速参考

| Crate | 职责 | 关键类型 |
|---|---|---|
| `lingshu-types` | 共享消息/工具/错误/成本类型 | `Message`, `AgentError`, `ToolError` |
| `lingshu-security` | 路径隔离、命令扫描、注入检测 | `CommandScanner`, `ApprovalPolicy` |
| `lingshu-state` | 会话存储、FTS 搜索、分析 | `SessionDb` |
| `lingshu-cron` | 定时任务解析、任务存储与投递 | `CronJob`, `CronStore` |
| `lingshu-tools` | 工具注册表、工具集、后端 | `ToolRegistry`, `ToolHandler` |
| `lingshu-core` | Agent、对话循环、提示构建、路由 | `Agent`, `AgentBuilder` |
| `lingshu-cli` | TUI、clap 命令、设置向导、doctor | `CliArgs`, 所有子命令 |
| `lingshu-gateway` | 网关适配器、投递、钩子、配对 | `PlatformAdapter`, `HookRegistry` |
| `lingshu-acp` | VS Code / Zed 的 JSON-RPC 2.0 stdio 服务器 | `AcpServer` |
| `lingshu-migrate` | 一次性 Hermes/OpenClaw 迁移助手 | `MigrationReport` |

## 编辑规则

- 每个声明必须可追溯到源代码。
- 图表显示存在的，不是计划的。
- 删除过时的部分，而不是留下"TODO"注释。
- 如果有疑问，查看代码。

---

本项目基于 [EdgeCrab](https://github.com/raphaelmansuy/edgecrab) 衍生。原始项目代码以 Apache-2.0 许可证发布；本项目的修改与新增代码以 GNU Affero General Public License v3.0 (AGPLv3) 或更高版本发布。
