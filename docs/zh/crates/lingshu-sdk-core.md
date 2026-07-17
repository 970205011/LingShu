# lingshu-sdk-core

## 概述

`lingshu-sdk-core` 是**SDK 核心模块**，提供 semver-stable 的 API 门面，供第三方应用集成。

## 核心模块

### SDK Agent

- `SdkAgent` — SDK Agent 主结构体
- `SdkAgentBuilder` — SDK Agent 构建器
- **配置项** — 模型、工具、安全策略等

### SDK 配置

- `SdkConfig` — SDK 配置
- **模型配置** — 配置 LLM 提供商和模型
- **工具配置** — 配置可用工具
- **安全配置** — 配置安全策略

### SDK 会话

- `SdkSession` — 会话管理
- **会话创建** — 创建新会话
- **会话恢复** — 恢复历史会话
- **会话持久化** — 持久化会话数据

### API 稳定性

- **semver 兼容** — 遵循语义化版本控制
- **向后兼容** — 新版本保持向后兼容
- **弃用策略** — 明确的 API 弃用策略

## 使用场景

- 第三方集成 — 其他应用集成 Lingshu Agent
- 嵌入式 Agent — 在应用中嵌入 Agent 能力
- 自定义客户端 — 构建自定义的 Agent 客户端