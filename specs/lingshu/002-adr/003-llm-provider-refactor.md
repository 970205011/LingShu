# ADR-003: LLM Provider 架构重构

## Status

Accepted

## Context

当前 Lingshu 的 LLM 层存在以下问题：

1. **过度抽象**：`edgequake-llm` 作为外部 crate 封装了 10+ 个海外提供商，但大多数国内用户无法访问。
2. **代码冗余**：`model_discovery.rs` 中硬编码了大量 OpenAI 兼容节点（OpenAI、xAI、Mistral、Groq、NVIDIA、DeepSeek 等），每个节点只省了一个 `base_url` 配置。
3. **架构混乱**：LLM 调用、模型发现、OAuth 认证、OpenAI 兼容代理（proxy）全部堆在 `lingshu-core` 和相关 crate 中。
4. **OAuth 维护成本高**：GitHub Copilot、xAI、Claude Pro、ChatGPT Pro 等 OAuth 流程复杂，国内用户几乎用不上。

## Decision

1. **用 `lingshu-llm` crate 替代 `edgequake-llm`**：在工作区内新建独立的 LLM 模块，底层使用 `async-openai`。
2. **只保留一个通用 `openai` 提供商**：所有 OpenAI 兼容端点（包括本地 Ollama/LMStudio）都通过配置 `base_url + api_key + model` 使用。
3. **删除 OAuth 相关代码**：移除所有 OAuth 认证流程和依赖。
4. **删除 `lingshu-proxy`**：其协议翻译和 OAuth 转发功能不再有价值，有用的 CORS/auth 功能迁移到 `lingshu-gateway` 的 `api_server`。
5. **保留模型发现**：从 `/v1/models` 获取模型列表，如果返回成本信息则一并展示。
6. **新增 fallback 模型链**：主模型失败时自动切换到备用模型。

## Consequences

### Positive

- 大幅降低认知复杂度：用户只需理解 `base_url` + `api_key` + `model`。
- 删除大量海外不可用的硬编码提供商和 OAuth 代码。
- LLM 层集中到独立 crate，职责清晰。
- 国内用户可以方便地接入自己的 OpenAI 兼容节点（DeepSeek、Qwen、SiliconFlow 等）。

### Negative

- 失去对 Anthropic/Gemini/xAI 等原生 API 的一等支持（但它们本来在国内也难用）。
- 67 个文件需要迁移 `edgequake-llm` 引用，工作量大。
- 测试中的 mock 实现需要重写。

## Affected Components

- `crates/lingshu-llm`（新增）
- `crates/lingshu-core`（修改：删除 oauth/model_discovery，使用 lingshu-llm）
- `crates/lingshu-cli`（修改：删除 auth 命令，简化 provider 创建）
- `crates/lingshu-tools`（修改：替换 LLM 引用）
- `crates/lingshu-gateway`（修改：api_server 迁移 proxy 功能）
- `crates/lingshu-acp`（保持，通过 lingshu-core::Agent 间接使用）
- `crates/lingshu-proxy`（删除）

## Configuration Format

```yaml
llm:
  provider: openai
  model: qwen3.6-35b-a3b
  base_url: http://localhost:11434/v1
  api_key_env: OPENAI_API_KEY
  fallback:
    - model: deepseek-v3
      base_url: https://api.deepseek.com/v1
      api_key_env: DEEPSEEK_API_KEY
    - model: qwen3.5-72b
      base_url: http://backup:11434/v1
```

本地服务 `api_key_env` 留空。
