# lingshu-llm

## 概述

`lingshu-llm` 是**LLM 抽象层**，为上层提供统一的 LLM 调用接口，屏蔽不同提供商的 API 差异。

## 核心功能

### 统一接口

- `LLMProvider` — LLM 提供商 trait，定义统一的调用接口
- `ChatMessage` — 统一的聊天消息格式
- `ToolCallResponse` — 统一的工具调用响应格式

### 多提供商支持

支持所有主流 LLM 提供商：
- OpenAI / Azure OpenAI
- Anthropic Claude
- Google Gemini
- Groq
- Doubao, Zhipu, Alibaba Tongyi, and other providers

### 模型目录

- **YAML 驱动** — 通过配置文件管理所有可用模型
- **模型发现** — 动态探测可用模型
- **版本管理** — 支持模型版本切换

### 故障回退

- **自动降级** — 主模型失败时自动切换到备用模型
- **重试机制** — 网络错误时自动重试

## 使用场景

上层应用（`lingshu-core`、`lingshu-cli`）通过此模块调用 LLM，无需关心底层具体提供商。