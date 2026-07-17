# Lingshu 灵枢 🧠

> **一个用 Rust 构建的超级 AI Agent**

[![License](https://img.shields.io/badge/License-AGPL%20v3-blue.svg)](../../LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.95%2B-orange.svg)](https://www.rust-lang.org/)
[![Changelog](https://img.shields.io/badge/Changelog-CHANGELOG.md-blue.svg)](../../CHANGELOG.md)

Lingshu 是一个单一的静态二进制文件，运行 ReAct 工具循环，与所有主要 LLM 提供商通信，并从一个共享运行时服务三个前端（终端 TUI、网关、编辑器 ACP）。

**核心特点：**
- 🚀 **极速运行** — Rust 原生编译，无需 Python/Node.js 运行时
- 🎯 **智能代理** — ReAct 工具循环，自动完成复杂任务
- 🔒 **安全优先** — 编译时安全检查，路径隔离，命令扫描
- 🌍 **多平台** — 支持 17+ 消息平台，在任何地方运行
- 🧩 **高度可扩展** — MCP 工具服务器、插件系统、技能库

---

## 目录

- [快速开始](#快速开始)
- [核心功能](#核心功能)
- [安装方法](#安装方法)
- [使用指南](#使用指南)
- [配置说明](#配置说明)
- [安全模型](#安全模型)
- [架构概述](#架构概述)

---

## 快速开始（90秒）

```bash
# 安装
npm install -g lingshu-cli

# 配置
lingshu setup               # 交互式配置向导
lingshu doctor              # 验证健康状态

# 启动
lingshu                     # 启动交互式 TUI
```

**首次使用示例：**

```bash
lingshu "总结今天的 git 日志"
lingshu --model openai/gpt-5 "审查这个代码库的安全问题"
lingshu --model ollama/llama3.3 "离线解释这段代码"
lingshu --quiet "统计 src/**/*.rs 的行数"
```

---

## 核心功能

### ReAct 工具循环

Lingshu 使用 **Reason → Act → Observe** 循环，自动推理、调用工具、观察结果，直到任务完成。

### 50+ 内置工具

覆盖文件操作、终端、Web、代码、AI、管理等多个领域：

- **文件操作**：`file_read`, `file_write`, `file_patch`, `file_search`
- **终端**：`terminal`, `process`
- **Web**：`web_search`, `browser`
- **代码**：`execute_code`, `lsp_definition`, `lsp_references`
- **AI**：`delegate_task`, `mixture_of_agents`, `vision`, `tts`
- **管理**：`memory`, `skills`, `todo`, `kanban`, `checkpoint`

### 17+ 消息网关

支持飞书、钉钉、企业微信、Telegram、Discord、Slack、WhatsApp 等多种消息平台。

### 持久化记忆

三层记忆系统：
- MEMORY.md — 自由格式笔记
- SQLite 会话历史 — 全文搜索支持
- Honcho 跨会话用户模型 — 语义记忆

### 插件系统

支持四种插件类型：
- `skill` — 技能插件
- `tool-server` — 工具服务器插件
- `script` — 脚本插件（Rhai）
- `hermes` — Hermes 兼容插件

### MCP 集成

完整支持 Model Context Protocol，连接任何 MCP 服务器即可使用其工具。

---

## 安装方法

### 方法一：npm（推荐，无需 Rust）

```bash
npm install -g lingshu-cli
lingshu update              # 更新到最新版本
lingshu setup               # 配置
```

### 方法二：pip（无需 Rust）

```bash
pip install lingshu-cli
# 或使用 pipx 隔离安装
pipx install lingshu-cli
```

### 方法三：cargo

```bash
cargo install lingshu-cli
lingshu setup && lingshu doctor && lingshu
```

### 方法四：从源码构建

```bash
git clone https://github.com/970205011/lingshu
cd lingshu
cargo build --workspace --release         # 首次构建约 15 分钟
./target/release/lingshu setup
```

---

## 使用指南

### 交互式 TUI

启动后进入交互式终端界面：

```
┌────────────────────────────────────────────────────────────┐
│  output area (markdown-rendered, mouse-scrollable)          │
│  ⚙  file_read  src/main.rs                                  │
│     → 342 lines read                                        │
│                                                             │
│  The `main` function initializes the agent loop and...      │
├────────────────────────────────────────────────────────────┤
│ ● openai/gpt-5              1,234t  $0.023  [/commands]  │
├────────────────────────────────────────────────────────────┤
│ ❯ Type your message…                                        │
└────────────────────────────────────────────────────────────┘
```

### 斜杠命令

在 TUI 中输入这些命令：

| 命令 | 功能 |
|------|------|
| `/help` | 显示帮助 |
| `/model [provider/model]` | 切换 LLM 模型 |
| `/retry` | 重试上一条消息 |
| `/undo` | 撤销上一轮 |
| `/stop` | 中断当前操作 |
| `/tools` | 列出可用工具 |
| `/plugins` | 管理插件 |
| `/skills` | 管理技能 |
| `/memory` | 查看/编辑记忆 |
| `/cost` | 显示本次会话成本 |

### 命令行模式

```bash
lingshu "prompt here"            # 启动 TUI 并自动提交
lingshu --quiet "prompt"         # 无横幅，管道安全输出
lingshu --model openai/gpt-5 "deep code review"
lingshu --toolset web,file "research task"
lingshu -S skill1,skill2 "use these skills"
```

---

## 配置说明

配置文件位于 `~/.lingshu/config.yaml`：

```yaml
model:
  default: "openai/gpt-5"
  max_iterations: 90

security:
  path_jail: true
  ssrf_protection: true

terminal:
  backend: local

mcp_servers:
  filesystem:
    command: "npx"
    args: ["-y", "@modelcontextprotocol/server-filesystem", "/tmp/workspace"]

plugins:
  enabled:
    - github-tools
```

---

## 安全模型

安全性是编译在内的，不是事后补丁：

| 层 | 机制 |
|------|------|
| **文件 I/O** | 路径规范化，`allowed_roots` 检查 |
| **Web 工具** | SSRF 防护，阻止私有 IP 范围 |
| **终端** | 命令注入扫描，覆盖 8 个危险类别 |
| **上下文文件** | 提示注入模式扫描 |
| **代码执行** | API 密钥剥离，白名单工具 |
| **技能安装** | 23 模式威胁扫描 |
| **LLM 输出** | 秘密和令牌自动脱敏 |

---

## 架构概述

Lingshu 采用严格的分层架构，遵循 DAG 原则：

```
┌─────────────────────────────────────────────────────────────┐
│  lingshu-cli (TUI)  │  lingshu-gateway  │  lingshu-acp   │
└──────────────────────┴────────────────────┴─────────────────┘
                                  │
                    ┌─────────────▼──────────────┐
                    │        lingshu-core        │
                    │  Agent · Loop · Prompt ·   │
                    └─────────────┬──────────────┘
          ┌──────────────────────┬┴───────────────────────┐
          │                      │                        │
  ┌───────▼───────┐   ┌──────────▼──────┐   ┌────────────▼────┐
  │ lingshu-tools │   │  lingshu-state   │   │ lingshu-security │
  └───────────────┘   └──────────────────┘   └─────────────────┘
          │
  ┌───────▼───────────────────────┐
  │        lingshu-types          │
  │  Message · Tool · Error ·      │
  └───────────────────────────────┘
```

详细架构说明请参阅 [项目概述](./项目概述.md)。

---

## 许可证

本项目基于 [EdgeCrab](https://github.com/raphaelmansuy/edgecrab) 衍生。原始项目代码以 Apache-2.0 许可证发布；本项目的修改与新增代码以 GNU Affero General Public License v3.0 (AGPLv3) 或更高版本发布。