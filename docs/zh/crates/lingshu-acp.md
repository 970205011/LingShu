# lingshu-acp

## 概述

`lingshu-acp` 是**ACP (Agent Communication Protocol) 集成模块**，为 IDE（如 VS Code、Zed）提供 Agent 通信能力。

## 核心功能

### JSON-RPC 2.0 服务器

- **stdio 服务器** — 通过标准输入输出与 IDE 通信
- **协议实现** — 完整实现 JSON-RPC 2.0 协议
- **并发处理** — 支持并发请求处理

### ACP 协议

- **类型定义** — ACP 协议的数据类型定义
- **消息格式** — 定义 Agent 与 IDE 之间的消息格式
- **会话管理** — 管理 IDE 会话

### 权限桥接

- **权限管理** — 桥接 IDE 权限和 Agent 权限
- **安全隔离** — 限制 Agent 在 IDE 中的操作范围
- **上下文传递** — 将 IDE 上下文传递给 Agent

## 使用场景

- IDE 集成 — 在 VS Code、Zed 等编辑器中运行 Agent
- 代码辅助 — 基于代码上下文提供智能辅助
- 开发工作流 — 集成到开发工作流中