# Lingshu LLM 层重构待办

## 目标
用 `lingshu-llm` crate 替代 `edgequake-llm` 外部依赖，只保留一个通用 OpenAI 兼容提供商，清理冗余代码。

---

## 阶段一：规划

- [ ] 创建 ADR 文档：`docs/adr/003-llm-provider-refactor.md`
  - 记录决策：砍掉海外平台、OAuth、proxy 协议翻译
  - 定义新 `LLMProvider` trait 接口
  - 定义 `lingshu-llm` crate 模块结构
  - 定义 fallback/重试模型链配置格式

- [ ] 评估并确认要删除的代码清单
  - `crates/lingshu-proxy/`（整个目录）
  - `lingshu-core/src/oauth/`
  - `lingshu-cli/src/auth_cmd.rs` 中的 OAuth 命令
  - `model_discovery.rs` 中的多个硬编码 OpenAI 兼容节点

- [ ] 确认依赖迁移方案
  - `lingshu-core` → `lingshu-llm`
  - `lingshu-cli` → `lingshu-llm`
  - `lingshu-gateway` → `lingshu-llm`
  - `lingshu-acp` 保持依赖 `lingshu-core` 不变

---

## 阶段二：新建 `lingshu-llm` crate

- [ ] 创建 `crates/lingshu-llm/` 目录和 `Cargo.toml`
  - 依赖 `async-openai`
  - 依赖 `lingshu-types`
  - 工作区注册

- [ ] 定义 trait 和类型
  - `LLMProvider` trait：`chat` / `chat_with_tools` / `chat_streaming`
  - `ChatMessage`、`ToolDefinition`、`ToolCall` 等类型（复用或简化 `lingshu-types`）
  - `LlmError` 错误类型

- [ ] 实现 async-openai 客户端封装
  - 从 env 读取 base_url、api_key
  - 从配置读取 base_url、api_key
  - 支持流式返回 `StreamEvent`

- [ ] 迁移模型发现
  - 从 `lingshu-core/src/model_discovery.rs` 迁移 `/v1/models` 调用
  - 只保留 `openai` 单一提供商
  - 解析并返回模型列表和成本信息（如果可用）

- [ ] 实现 fallback/重试机制
  - 配置格式：`primary` + `fallback: Vec<...>`
  - 主模型失败自动切换下一个
  - 记录失败原因和最终使用的模型

---

## 阶段三：改造依赖 `lingshu-llm` 的 crate

- [ ] `lingshu-core`
  - 删除 `edgequake-llm` 依赖
  - 引入 `lingshu-llm`
  - 更新 `Agent`、`conversation`、`compression` 等使用 `LLMProvider` 的位置
  - 删除 `oauth/` 目录
  - 删除 `model_discovery.rs`（已迁移到 `lingshu-llm`）
  - 更新所有测试中的 mock 实现

- [ ] `lingshu-cli`
  - 删除 `edgequake-llm` 依赖
  - 引入 `lingshu-llm`
  - 重写 `main.rs` 中的 `create_provider`/`create_provider_inner` 逻辑
  - 删除 OAuth 相关命令和 setup 流程
  - 简化 setup 交互为 base_url + api_key + model
  - 更新 `/model`、`/doctor` 命令

- [ ] `lingshu-tools`
  - 删除 `edgequake-llm` 依赖
  - 引入 `lingshu-llm`
  - 更新 `mutation_turn_policy.rs`、`provider_factory.rs` 等使用位置

- [ ] `lingshu-gateway`
  - 删除 `edgequake-llm` 依赖
  - 引入 `lingshu-llm`
  - 将 `api_server.rs` 的 OpenAI 兼容端点直接基于 `lingshu-llm` 实现
  - 从 `lingshu-proxy` 迁移有用的功能（CORS、auth）到 `api_server.rs`

- [ ] `lingshu-acp`
  - 保持依赖 `lingshu-core` 不变
  - 验证 `Agent` 接口兼容性

- [ ] `lingshu-lsp`
  - 检查是否依赖 `edgequake-llm`，如有则迁移到 `lingshu-llm`

- [ ] `lingshu-sdk-core` / `lingshu-sdk` / `lingshu-sdk-macros`
  - 检查并迁移 `edgequake-llm` 引用

---

## 阶段四：删除旧代码

- [ ] 删除 `crates/lingshu-proxy/` 整个目录
- [ ] 从 `Cargo.toml` workspace members 中移除 `lingshu-proxy`
- [ ] 从所有 `Cargo.toml` 中移除 `edgequake-llm` 依赖
- [ ] 删除 `lingshu-core/src/oauth/` 整个目录
- [ ] 删除 `lingshu-cli/src/auth_cmd.rs` 中的 OAuth 相关命令（保留文件但删除相关函数）
- [ ] 删除所有已废弃的 provider 发现函数

---

## 阶段五：测试与验证

- [ ] 更新 `cargo test --workspace` 中所有失败的测试
- [ ] 确保 `cargo clippy --workspace -- -D warnings` 通过
- [ ] 确保 `cargo build --workspace` 通过
- [ ] 手动验证 `lingshu-cli` 能启动并连接自定义 OpenAI 节点
- [ ] 手动验证 `/v1/models` 模型发现可用
- [ ] 手动验证 fallback 模型切换可用

---

## 阶段六：文档更新

- [ ] 更新 `README.md` 中关于模型提供商的说明
- [ ] 更新 `docs/feature-docs/02-model-providers.md`
- [ ] 更新 `docs/feature-docs/04-config-tui.md`
- [ ] 更新 `AGENTS.md` 中关于 LLM 架构的描述
- [ ] 删除过时的 proxy 文档

---

## 备注

- 所有配置使用 `base_url + api_key + model` 三元组
- 只保留一个 `openai` 提供商（OpenAI 兼容协议）
- 本地服务（Ollama/LMStudio）通过配置不同的 base_url 使用，无需 api_key
- 砍掉 OAuth 和所有海外无法访问的固定提供商
