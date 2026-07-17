# lingshu-embedding

## 概述

`lingshu-embedding` 是**向量化服务模块**，提供文本向量化功能，用于语义搜索、知识库检索等场景。

## 核心功能

### 向量化服务

- `EmbeddingService` — 向量化服务主接口
- **批量向量化** — 支持批量文本向量化
- **语义相似度计算** — 计算向量之间的相似度

### 多模型支持

- OpenAI Embeddings
- Anthropic Claude Embeddings
- Other embedding services

### 主备切换

- **自动故障切换** — 主服务失败时切换到备用服务
- **负载均衡** — 支持多服务负载均衡

## 使用场景

- 知识库检索 — 将文档向量化后进行语义搜索
- 上下文压缩 — 通过向量化实现智能上下文管理
- 推荐系统 — 基于语义相似度的内容推荐