# Lingshu 文档

> **代码即法律。** 本项目中的每个声明都应与 `crates/` 中的源代码保持一致。如果文档与代码冲突，以代码为准。

Lingshu（灵枢）是一个 Rust 原生 AI agent：一个单一的静态二进制文件，运行 ReAct 工具循环，与所有主要 LLM 提供商通信，并从一个共享运行时服务三个前端（终端 TUI、网关、编辑器 ACP）。

## 目录

### 快速开始

- [README.md](./README.md) — 安装和使用说明

### 架构文档

- [项目概述](./项目概述.md) — 完整架构、依赖关系、核心模块详细说明

### Crate 文档

#### 基础类型层
- [lingshu-types](./crates/lingshu-types.md) — 共享类型定义

#### 基础服务层
- [lingshu-security](./crates/lingshu-security.md) — 安全防护模块
- [lingshu-llm](./crates/lingshu-llm.md) — LLM 抽象层
- [lingshu-embedding](./crates/lingshu-embedding.md) — 向量化服务
- [lingshu-state](./crates/lingshu-state.md) — 存储层
- [lingshu-cron](./crates/lingshu-cron.md) — 定时任务调度
- [lingshu-mcp](./crates/lingshu-mcp.md) — MCP 工具服务器集成

#### 工具层
- [lingshu-tools](./crates/lingshu-tools.md) — 工具实现层（50+ 工具）
- [lingshu-lsp](./crates/lingshu-lsp.md) — 语言服务器协议集成

#### 核心层
- [lingshu-core](./crates/lingshu-core.md) — 核心编排层
- [lingshu-plugins](./crates/lingshu-plugins.md) — 插件系统

#### 网关层
- [lingshu-gateway](./crates/lingshu-gateway.md) — 消息网关
- [lingshu-acp](./crates/lingshu-acp.md) — ACP 协议集成
- [lingshu-sdk-core](./crates/lingshu-sdk-core.md) — SDK 核心

#### 入口层
- [lingshu-cli](./crates/lingshu-cli.md) — CLI 界面
- [lingshu-sdk](./crates/lingshu-sdk.md) — SDK 统一入口

---

本项目基于 [EdgeCrab](https://github.com/raphaelmansuy/edgecrab) 衍生。原始项目代码以 Apache-2.0 许可证发布；本项目的修改与新增代码以 GNU Affero General Public License v3.0 (AGPLv3) 或更高版本发布。