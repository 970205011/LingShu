# lingshu-types

## 概述

`lingshu-types` 是整个项目的**基础类型层**，定义了所有共享的数据结构。所有其他 crate 都依赖于这个 crate，确保类型定义的一致性。

## 核心类型

### 消息相关

- `Message` — 消息结构，包含角色、内容、工具调用等
- `Role` — 消息角色（system、user、assistant、tool）
- `Content` — 消息内容，支持文本、图片、工具调用

### 工具相关

- `ToolCall` — 工具调用结构
- `ToolSchema` — 工具定义 schema
- `ToolHandler` — 工具处理 trait

### 错误相关

- `AgentError` — Agent 错误类型
- `ToolError` — 工具执行错误类型
- `LLMError` — LLM 调用错误类型

### 计费相关

- `Usage` — API 使用量统计
- `Cost` — 费用计算
- `PriceModel` — 价格模型

### 向量化

- `Embedding` — 向量表示
- `EmbeddingDimension` — 向量维度

## 设计原则

- **最小依赖**：只依赖少量基础 crate（serde、uuid、chrono 等）
- **可序列化**：所有类型都支持 JSON 序列化
- **跨 crate 共享**：避免重复定义，确保类型一致性