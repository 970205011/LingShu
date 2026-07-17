# 灵枢 — 实施任务计划

> 追踪所有阶段的进度。复选框随工作完成而更新。

---

## 阶段 0 — 基础

### 0.1 工作区设置
- [x] 初始化包含 9 个 crate 的 Cargo 工作区
- [x] 设置工作区级别的 Cargo.toml，包含共享依赖
- [x] 在 lib crate 中添加 `#[deny(clippy::unwrap_used)]`
- [x] 验证 `cargo build` 编译所有 crate

### 0.2 类型 Crate (`lingshu-types`)
- [x] 定义 `Message`, `Role`, `Content`, `ContentPart`
- [x] 定义 `ToolCall`, `FunctionCall`
- [x] 定义 `Usage`, `Cost`
- [x] 定义 `ApiMode` 枚举
- [x] 定义 `Platform` 枚举
- [x] 定义常量 (`DEFAULT_MODEL` 等)
- [x] 为序列化往返编写单元测试

### 0.3 错误处理 (`lingshu-types`)
- [x] 定义 `AgentError` 枚举
- [x] 定义带重试策略的 `ToolError` 枚举
- [x] 通过 `thiserror` 实现 `Display`, `Error`
- [x] 为 LLM 反馈编写错误→JSON 转换

### 0.4 edgequake-llm 集成 PoC
- [x] 添加 `edgequake-llm = "0.3.0"` 依赖
- [x] 编写集成测试：MockProvider → 对话补全
- [x] 编写集成测试：工具调用往返
- [x] 通过 `ProviderFactory` 验证 trait 接口可用

### 0.5 阶段 0 E2E 验证
- [x] `cargo build` — 所有 crate 编译通过
- [x] `cargo test` — 所有单元测试通过 (67 个测试)
- [x] `cargo clippy` — 零警告
- [x] 提交阶段 0

---

## 阶段 1 — 核心 Agent

### 1.1 状态管理 (`lingshu-state`)
- [x] 使用 rusqlite (WAL 模式) 实现 `SessionDb`
- [x] 编写争用调优 (抖动重试、检查点)
- [x] Session CRUD 操作
- [x] Message CRUD 操作
- [x] 用于 session 搜索的 FTS5 虚拟表
- [x] FTS5 同步触发器
- [x] 基于 BM25 排序的 session 搜索
- [x] 编写测试：并发访问、WAL 正确性

### 1.2 配置系统 (`lingshu-core`)
- [x] 使用 serde_yml 反序列化实现 `AppConfig`
- [x] 实现 `lingshu_home()` 目录解析
- [x] CLI 参数覆盖配置文件
- [x] 环境变量覆盖支持
- [x] 配置验证与友好的错误信息
- [x] 编写测试：默认配置、部分配置、环境覆盖

### 1.3 安全 Crate (`lingshu-security`)
- [x] 路径遍历防护 (`resolve_safe_path`)
- [x] URL 安全 (SSRF 防护)
- [x] 命令注入扫描 (~30 种模式)
- [x] 命令规范化 (ANSI 去除 + NFKC + 空字符去除)
- [x] 输出脱敏 (API 密钥、token)
- [x] 审批策略引擎
- [x] 为每种安全检查编写测试，包含绕过尝试

### 1.4 Agent 结构体与构建器 (`lingshu-core`)
- [x] 实现 `Agent` 结构体
- [x] 使用类型安全构建器模式实现 `AgentBuilder`
- [x] 使用 `AtomicU32` 实现 `IterationBudget`
- [x] 实现 `CancellationToken` 中断处理
- [x] 将 edgequake-llm provider 接入 Agent

### 1.5 提示构建器 (`lingshu-core`)
- [x] 实现 `PromptBuilder`
- [x] 上下文文件发现 (SOUL.md, AGENTS.md)
- [x] 平台特定提示
- [x] 记忆区块注入
- [x] 技能区块注入
- [x] 编写测试：提示组装

### 1.6 对话循环 (`lingshu-core`)
- [x] 实现 `run_conversation()`
- [x] 带指数退避的 API 调用重试
- [x] 工具调用提取与分发
- [x] 推理/思考块提取
- [x] 用量追踪 + 成本计算
- [x] 中断处理 (协作式取消)
- [x] 流式响应消费
- [x] 编写集成测试：使用 MockProvider 的完整循环

### 1.7 上下文压缩 (`lingshu-core`)
- [x] 实现 `ContextCompressor`
- [x] Token 估算
- [x] 通过更便宜模型进行分块摘要
- [x] 预压缩
- [x] 编写测试：压缩率、受保护消息

### 1.8 模型路由 (`lingshu-core`)
- [x] 实现 `ModelRouter`
- [x] Provider 回退链
- [x] API 模式检测

### 1.9 阶段 1 E2E 验证
- [x] `cargo build` — 所有 crate 编译通过
- [x] `cargo test` — 所有单元 + 集成测试通过 (135 个测试)
- [x] `cargo clippy` — 零警告
- [x] E2E: 使用 MockProvider 的 Agent.chat() 返回响应
- [x] 提交阶段 1

---

## 阶段 2 — CLI 与工具

### 2.1 工具注册表 (`lingshu-tools`)
- [x] 实现 `ToolHandler` trait (异步 execute、schema、name、toolset)
- [x] 实现 `ToolSchema` 结构体
- [x] 实现 `ToolContext` 结构体
- [x] 使用 `inventory` crate 编译时注册实现 `ToolRegistry`
- [x] 实现工具 schema 生成 (OpenAI 格式)
- [x] 使用模糊回退 (`strsim`) 实现 `dispatch()`
- [x] 使用启用/禁用过滤实现 `get_definitions()`
- [x] 编写测试：注册、分发、模糊匹配、过滤

### 2.2 核心工具
- [x] `read_file` — 文件读取，支持行范围
- [x] `write_file` — 原子写入，带备份
- [x] `patch` — 精确字符串匹配替换，带唯一性检查
- [x] `search_files` — 递归正则搜索，带 glob 过滤
- [x] `terminal` — 通过 `tokio::process` 本地执行命令，带安全扫描
- [x] `process` — 后台进程管理桩 (list/kill)
- [x] `clarify` — 用户澄清标记
- [x] `todo` — 任务清单管理
- [x] 为每个工具编写测试 (9 个工具文件共 26 个测试)

### 2.3 Web 与浏览器工具
- [x] `web_search` — 桩实现 (阶段 3 前禁用)
- [x] `web_extract` — 带 SSRF 检查的桩实现 (阶段 3 前禁用)

### 2.7 工具集组合
- [x] 工具集别名解析
- [x] 配置驱动的工具集过滤
- [x] 平台特定默认值 (CORE_TOOLS, ACP_TOOLS)
- [x] 编写测试：别名展开、过滤、平台默认值

### 2.4 记忆与技能工具
- [x] `memory_read` / `memory_write` — memories/ 目录 I/O，使用 § 分隔符
- [x] `skills_list` / `skill_view` — 技能发现，带路径遍历防护
- [x] 编写测试：读取空、写入+读取往返、技能列表、遍历被阻止

### 2.5 Session 与搜索工具
- [x] `session_search` — 通过 lingshu-state SessionDb 进行 FTS5 全文搜索

### 2.6 高级工具 (桩)
- [x] `execute_code` — 沙箱代码执行桩 (不可用)
- [x] `delegate_task` — 子 agent 生成桩 (不可用)
- [x] `generate_image` — 图像生成 API 桩 (不可用)
- [x] `send_message` — 跨平台消息桩 (不可用)
- [x] 基于宏的 stub_tool! 用于一致注册

### 2.8 CLI 应用 (`lingshu-cli`)
- [x] 使用派生宏的 clap 参数解析
- [x] ratatui TUI 布局 (输入、输出、状态栏)
- [x] 事件循环 (crossterm 事件 + agent 异步事件)
- [x] 流式 token 显示 (StreamEvent 通道 + 每块 TUI 追加)
- [x] 斜杠命令注册表 (核心命令)
- [x] 皮肤引擎 (YAML 驱动主题)
- [x] Session 管理 UI (/session new + /new → agent.new_session())
- [x] ASCII 横幅
- [x] 编写集成测试：使用 mock provider 的 CLI e2e

### 2.9 阶段 2 E2E 验证
- [x] `cargo build` — 所有 crate 编译通过
- [x] `cargo test` — 所有单元 + 集成测试通过 (213 个测试)
- [x] `cargo clippy` — 零警告
- [x] E2E: 使用工具分发的 Agent (read_file + terminal 的对话循环已接入工具调用)
- [x] 提交阶段 2

---

## 阶段 3 — 网关

### 3.1 网关核心 (`lingshu-gateway`)
- [x] 实现 `PlatformAdapter` trait (IncomingMessage, OutgoingMessage, MessageMetadata)
- [x] 使用 `DashMap` 实现 `SessionManager` (resolve、remove、cleanup)
- [x] 实现 `DeliveryRouter`，带消息分割 (段落 > 换行 > 空格 > 硬截断)
- [x] 实现 `GatewayHook` trait + `HookRegistry`，带通配符事件匹配
- [x] 使用 serde 反序列化实现 `GatewayConfig`
- [x] 实现 `Gateway` 运行器，带 axum health/webhook 端点
- [x] 实现 `WebhookAdapter` (始终在线的 HTTP 适配器)
- [x] Session 过期 + 清理后台任务
- [x] 为 `Platform` 枚举添加 `Hash` derive
- [x] 编写测试：session 生命周期、消息分割、hook、health 端点、webhook (33 个测试)

### 3.2 平台适配器 (feature-gated，推迟)
- [ ] Telegram 适配器 (`teloxide` 0.17)
- [ ] Discord 适配器 (`serenity` 0.12.5)
- [ ] Slack 适配器 (`slack-morphism`)
- [x] WhatsApp 适配器 (通过本地 HTTP 桥接复用 Baileys 桥)
- [ ] Matrix 适配器 (`matrix-sdk`)
- [ ] Email 适配器 (`lettre` + `imap`)
- [ ] REST API (`axum` — OpenAI 兼容的 /v1/chat/completions)

### 3.3 阶段 3 E2E 验证
- [x] `cargo build` — 所有 crate 编译通过
- [x] `cargo test` — 所有测试通过 (246 个测试)
- [x] `cargo clippy` — 零警告
- [x] 提交阶段 3

## 阶段 4 — 高级功能

### 4.3 ACP 服务器 (`lingshu-acp`)
- [x] 实现 ACP 协议类型 (JSON-RPC 2.0 信封、ACP 请求/响应结构体)
- [x] 使用 `DashMap` 实现 `SessionManager` (create、get、remove、fork、list、update_cwd)
- [x] 使用 JSON-RPC stdio 传输和方法分发实现 `AcpServer`
- [x] 实现权限模型 (`is_safe_tool`, `is_acp_tool`, `PermissionDecision`)
- [x] 实现 ACP 工具过滤 (`ACP_TOOLS` 编码聚焦子集)
- [x] 实现斜杠命令 (help、model、tools、context、reset、version)
- [x] 完整 session 生命周期：new → prompt → fork → cancel → list
- [x] 编写测试：协议、session、权限、服务器分发、斜杠命令 (32 个测试)

### 4.5 迁移工具 (`lingshu-migrate`)
- [x] 实现 `HermesMigrator` (配置、记忆、技能、环境迁移)
- [x] 实现 `MigrationReport` + `MigrationItem` + `MigrationStatus`
- [x] 实现环境变量兼容层 (`compat.rs`)
- [x] 编写测试：完整迁移、跳过已存在、空源、报告显示 (8 个测试)

### 4.x 推迟
- [ ] 阶段 4.1：终端后端 (Docker、SSH、Modal、Daytona)
- [ ] 阶段 4.2：RL 环境 (Atropos 集成)
- [ ] 阶段 4.4：插件系统
- [ ] 阶段 4.6：检查点管理器

### 阶段 4 E2E 验证
- [x] `cargo test` — 所有测试通过 (286 个测试)
- [x] `cargo clippy` — 零警告
- [x] 提交阶段 4

## 阶段 5 — 集成与打磨

### 5.1 差距分析 (阶段 4 后)
需要 LLM provider 连接的已知桩/推迟项：
- [x] CLI agent 分发 — 将 `Agent.chat()` 接入 TUI 输入循环
- [x] 网关 agent 分发 — 将 `Agent.chat()` 接入消息循环 (`run.rs`)
- [x] ACP agent 分发 — 将 `Agent.chat()` 接入 prompt 处理器 (`server.rs`)
- [x] 模型热切换 — `/model` 命令实时 provider 切换
- [x] Session 管理 — `/session new` + `/new` → `agent.new_session()`
- [x] Process 工具 — 使用 tokio::process 后台生成 + 环形缓冲区的 `run_process`
- [x] Web 工具 — DuckDuckGo Instant Answer API + 带 SSRF 防护的 reqwest HTML 提取
- [x] 上下文压缩 — 通过 `compress_with_llm()` 实现 LLM 驱动的摘要 (结构化回退)
- [x] YAML 皮肤引擎 — `~/.lingshu/skin.yaml` → `SkinConfig` → `Theme::from_skin()`，支持十六进制颜色
- [x] 流式 token 显示 — `Agent::chat_streaming()` + `StreamEvent` 通道 + TUI 块追加
- [x] 与 VsCodeCopilot 的 E2E 测试 — 3 个 `#[ignore]` 测试 (无 IPC socket 时自动跳过)
- [x] `cargo clippy` — 零警告
- [ ] 高级工具 — `execute_code`, `delegate_task`, `generate_image`, `send_message` (推迟)

### 5.2 文档
- [x] README.md，包含构建/安装/使用说明
- [ ] 架构概览图
- [ ] API 文档 (`cargo doc`)

### 5.3 发布准备
- [x] 最终 `cargo test` — 306 个通过 (3 个 E2E 忽略)，0 个失败
- [x] 最终 `cargo clippy -- -D warnings` — 零警告
- [ ] `cargo doc` — 检查文档编译
- [ ] 新文件上的许可证头 (web.rs、theme.rs 重写、compression.rs 增补)
- [x] CHANGELOG.md

---

## 阶段 6 — CLI 对等性与卓越入门体验

> 差距分析 (2026-03-28)：lingshu CLI 缺少子命令、设置向导、诊断、
> 以及 hermes 拥有的迁移接入。此阶段将 CLI 提升至对等水平并超越。

### 6.1 差距分析结果
**与 hermes-agent CLI 相比已识别的差距：**
- [x] CLI 没有子命令 — hermes 有：`setup`, `doctor`, `migrate`, `acp`, `version`, `gateway`, `sessions browse`
- [x] 没有首次运行设置向导 (hermes：`hermes setup` → 交互式 provider/key 配置)
- [x] `/doctor` 斜杠命令是桩 — hermes 有深度诊断
- [x] `lingshu migrate` 子命令未接入 (迁移器 crate 存在但无 CLI 入口)
- [x] `lingshu acp` 子命令未接入 (ACP 服务器存在但无 CLI 入口)
- [x] TUI 中的初始 prompt 分发有 TODO 注释 (未分发给 agent)
- [x] Web 工具是桩 (DuckDuckGo + reqwest 提取未接入)
- [ ] `cargo doc` 未验证
- [ ] 多个文件缺少许可证头
- [x] README 入门体验不如 hermes (无 provider 设置指南)

### 6.2 CLI 子命令重构
- [x] 将扁平 CLI 转换为 clap 子命令结构
- [x] 添加 `lingshu` (默认 → 交互式 TUI)
- [x] 添加 `lingshu setup` → 交互式首次运行设置向导
- [x] 添加 `lingshu doctor` → 诊断 (provider、配置、连接性)
- [x] 添加 `lingshu migrate` → 从 lingshu-migrate 调用 `HermesMigrator`
- [x] 添加 `lingshu acp` → 启动 ACP stdio 服务器 (lingshu-acp)
- [x] 添加 `lingshu version` → 显示版本 + provider 列表
- [x] 为所有子命令参数解析编写测试

### 6.3 首次运行设置向导
- [x] 检测首次运行 (无 `~/.lingshu/config.yaml`)
- [x] 交互式 provider 选择 (copilot、openai、anthropic、ollama 等)
- [x] API 密钥提示，带掩码输入 + 验证
- [x] 成功时写入 config.yaml
- [x] 显示成功消息及后续步骤
- [x] 编写测试：如果配置存在则跳过，写入有效配置

### 6.4 诊断命令
- [x] 检查 `~/.lingshu/config.yaml` 是否存在 + 有效
- [x] 检查 API 密钥环境变量是否已设置
- [x] Ping LLM provider (使用 MockProvider 回退进行测试调用)
- [x] 检查 SQLite 状态数据库可写
- [x] 检查 skills/memory 目录是否存在
- [x] 打印彩色状态报告 (✓ 通过 / ✗ 失败 / ⚠ 警告)
- [x] 编写测试：全通过场景、缺失密钥场景

### 6.5 迁移子命令
- [x] 调用 `HermesMigrator::run()`，支持 dry-run 标志
- [x] 以人类可读格式打印 MigrationReport
- [x] `--dry-run` 标志用于预览而不写入
- [ ] 编写集成测试：从临时 hermes 目录迁移

### 6.6 ACP 子命令
- [x] 添加 `lingshu acp`，在 stdin/stdout 上调用 `AcpServer::run()`
- [x] 透传配置 (model、toolsets)
- [ ] 编写测试：`lingshu acp` 在空 stdin 上优雅退出

### 6.7 初始 Prompt 分发修复
- [x] 移除 main.rs 中的 TODO 注释 — 通过通道将初始 prompt 分发给 agent
- [ ] 测试：`lingshu -q "hello"` 返回响应并退出

### 6.8 Web 工具真实实现
- [x] `web_search` — DuckDuckGo Instant Answer API (非 JS，无需密钥)
- [x] `web_extract` — 带 SSRF 防护的 reqwest GET + scraper 文本提取
- [x] 移除 "桩" 标记，在工具集中启用
- [x] 使用 mock HTTP 响应编写单元测试
- [ ] 编写集成测试 (使用真实网络，默认 `#[ignore]`)

### 6.9 卓越入门体验 README
- [x] 单命令安装的快速入门部分
- [x] Provider 配置表 (所有 13 个 provider)
- [x] 斜杠命令参考表
- [x] 对比表：lingshu vs hermes-agent
- [x] 截图/演示 GIF 占位符
- [x] 迁移指南部分

### 6.10 阶段 6 E2E 验证
- [x] `cargo build` — 所有 crate 编译通过
- [x] `cargo test` — 所有测试通过 (324 个通过)
- [x] `cargo clippy -- -D warnings` — 零警告
- [x] `cargo doc --no-deps` — 零错误
- [ ] E2E: 使用 copilot/gpt-4.1-mini 的 `lingshu -q "hello"` 返回响应
- [x] E2E: `lingshu setup` 检测现有配置并跳过
- [x] E2E: `lingshu doctor` 打印状态报告
- [x] E2E: 从临时 hermes home 的 `lingshu migrate --dry-run`
- [ ] 提交阶段 6

### 6.11 消息对等性收尾
- [x] 将网关配置从扁平平台列表提升为 host/port/webhook + 平台特定配置
- [x] 当凭证存在时从运行时环境自动启用网关平台
- [x] 添加 `lingshu whatsapp` 设置流程，用于桥接安装、配置持久化和 QR 配对
- [x] 从 Rust 网关复用 Hermes WhatsApp Baileys 桥，而非重复传输逻辑
- [x] 将入站 WhatsApp 媒体规范化为消息上下文，使用本地附件路径
- [ ] 添加 Slack 适配器对等性
- [ ] 添加 Matrix 适配器对等性
- [ ] 添加 Email 适配器对等性
- [ ] 添加 Signal / SMS / Mattermost / 钉钉 / Home Assistant 对等性

---

## 阶段 7 — Agent 循环加固与 CLI 对等性

> 差距分析 (2025-07-17)：深度规范与实现审计揭示：
> LLM 压缩缺少结构化模板，`@context` 引用缺失，
> session DB 未接入循环，仅 ~10/40+ 斜杠命令已实现，
> 模型路由器未接入对话循环。
>
> **状态 (2026-03-28)**：所有阶段 7 项目已实现并验证。

### 7.1 LLM 压缩：结构化摘要
- [x] 添加 `SUMMARY_PREFIX` 常量 (`[CONTEXT COMPACTION] 早期轮次...`)
- [x] 添加 `PRUNED_TOOL_PLACEHOLDER` 常量
- [x] 更新 `llm_summarize()` 以使用结构化的 Goal/Progress/Decisions/Files/NextSteps 模板
- [x] 添加 `prune_tool_outputs()` 预处理 (在 LLM 调用前替换旧工具结果)
- [x] 添加迭代摘要更新 (第二次压缩替换之前的 `SUMMARY_PREFIX` 块)
- [x] 为结构化摘要格式编写单元测试

### 7.2 @Context 引用展开
- [x] 创建 `crates/lingshu-core/src/context_references.rs`
- [x] 正则模式：`@file:path`, `@url:...`, `@diff`, `@staged`, `@folder:path`, `@git:ref`
- [x] `expand_context_refs(text) -> (expanded_text, Vec<ContextRef>)` 函数
- [x] SSRF/路径安全防护：阻止 `.ssh`, `.aws`, CWD 外的绝对路径
- [x] 从 `crates/lingshu-core/src/lib.rs` 导出
- [x] 单元测试：每种引用类型、安全防护 (12 个测试)

### 7.3 Session 持久化接入
- [x] 在 `execute_loop()` 末尾接入 `SessionDb::save_session()` (conversation.rs)
- [x] 在循环后为所有消息接入 `SessionDb::save_messages()`
- [x] 为 `SessionState` 结构体添加 `session_id`
- [x] 单元测试：execute_loop 保存到模拟的 state_db

### 7.4 扩展斜杠命令 (25+)
- [x] 添加 `/retry`, `/undo`, `/stop`, `/usage`, `/compress`, `/history`
- [x] 添加 `/save`, `/export`, `/status`, `/config`, `/provider`, `/prompt`
- [x] 添加 `/verbose`, `/toolsets` 详情, `/personality`, `/insights`, `/version`
- [x] 使用所有新命令更新 `/help`
- [x] 为新命令编写测试

### 7.5 模型路由器集成
- [x] 使用 `SmartRoutingConfig` 将 `resolve_turn_route()` 接入 `execute_loop()`
- [x] 为配置驱动路由添加 `SmartRoutingYaml` 到 `ModelConfig`
- [x] 为完整路由信息添加 `model_config` 到 `AgentConfig`
- [x] 使用 tracing 记录路由决策 (Primary vs Smart Route)
- [x] 单元测试：智能路由 YAML 反序列化、路由切换、agent 传播

### 7.6 阶段 7 E2E 验证
- [x] `cargo build` — 所有 crate 编译通过
- [x] `cargo test` — 所有测试通过 (355 个测试，3 个 E2E 忽略)
- [x] `cargo clippy -- -D warnings` — 零警告
- [x] `cargo doc --no-deps` — 零错误
- [ ] 提交阶段 7

---

## 阶段 8 — DRY/SOLID 修复 + 死代码接入 + 对等性收尾

> **深度审计 (2026-03-29)：** lingshu 与 hermes-agent 的代码级对比。
> 许多阶段 8.1 项目已实现但未勾选。
> 关键发现：死代码 (pricing 从未接入)、DRY 违规 (12× agent 守卫、
> 5× home-dir 解析、2× ToolContext 构造)、SOLID 违规 (god App 结构体、
> 700 行 register_defaults 单体、7 参数函数)。
> 此阶段优先修复质量问题，然后接入剩余差距。

### 8.0 DRY 违规修复 (代码质量 — 优先)
- [x] 在 `app.rs` 中提取 `fn require_agent(&mut self) -> Option<Arc<Agent>>` 辅助函数 (消除 12 处重复)
- [x] 在 `lingshu-core` 中提取 `fn lingshu_home() -> PathBuf` 共享工具 (消除 5 处不兼容的 home-dir 模式)
- [x] 在 `conversation.rs` 中提取 `fn build_tool_context(...)` 工厂 (消除 2 处微妙不一致的 ToolContext 构造)
- [x] 在 `app.rs` 中提取 `fn agent_snapshot(&self) -> SessionSnapshot` 辅助函数 (消除 4× block_on 模式)
- [x] 合并 `build_chat_messages` / `build_chat_messages_pub` 为单个 `pub` 函数
- [x] 提取 `fn default_export_path(ext) -> String` 辅助函数 (消除 2× 时间戳路径模式)
- [x] 提取 `fn resolve_by_prefix<T>(items, id_fn, prefix) -> Result<T>` 工具 (消除 3× 前缀匹配)
- [x] 提取 `fn bootstrap_agent(args, platform) -> Result<Agent>` 工厂 (消除 cron_cmd + gateway_cmd 中 2× 7 行引导)
- [x] 为提取的辅助函数编写测试

### 8.0b SOLID 违规修复
- [ ] 将 `scan_for_injection` + 安全类型从 `prompt_builder.rs` 移至 `lingshu-security`
- [x] 将 `process_response` / `dispatch_single_tool` 从 7 参数减少到 1 个 `DispatchContext` 结构体 (在阶段 11 完成)
- [ ] 将平台提示添加为 `Platform` 枚举的关联 `fn hint(&self) -> &str` (OCP 修复)

### 8.1 真实斜杠命令处理器 — 状态更新
**已真实 (2026-03-29 验证)：**
- [x] `/history` — 从 session 快照显示消息/轮次/token 计数
- [x] `/save` — 将 session 导出为带时间戳文件名的 JSON
- [x] `/export` — 将 session 导出为 Markdown
- [x] `/cost` — 通过 `estimate_cost()` 显示真实 token 计数 + 估算成本
- [x] `/usage` — 委托给成本显示
- [x] `/status` — 显示 session ID、模型、消息计数、API 调用、预算
- [x] `/verbose` — 切换 `self.verbose` 布尔值
- [x] `/prompt` — 显示组装的系统 prompt (最多 2000 字符)
- [x] `/session list/switch/delete` — 真实 SQLite 操作
- [x] `/title <text>` — 在 DB 中设置 session 标题
- [x] `/resume <id>` — 从 DB 恢复 session
- [x] `/background <prompt>` — 生成异步 agent.chat()
- [x] `/model <name>` — 通过 ProviderFactory 真实热切换
- [x] `/new` / `/clear` / `/version` / `/quit` / `/stop` / `/theme` / `/doctor` / `/config`

**仍是桩 — 接入真实逻辑：**
- [x] `/retry` — 重新发送最后一条用户消息 (弹出最后一条 assistant + 重新分发)
- [x] `/undo` — 从 session 消息中移除最后一条 assistant 轮次
- [x] `/compress` — 在 agent 上触发手动 `compress_messages()` 调用
- [x] `/reasoning` — 在模型配置上设置推理力度 (low/medium/high)
- [x] `/tools` — 查询真实 `ToolRegistry` 而非硬编码字符串
- [x] `/toolsets` — 从配置查询真实工具集状态而非硬编码字符串
- [x] `/cron` — 桥接到真实 `cron_cmd` 模块而非返回 "(none)"
- [x] `/plugins` — 桥接到真实 `plugins.rs` 发现而非 "deferred"
- [x] `/platforms` — 查询真实网关适配器可用性而非陈旧的硬编码文本
- [x] `/personality` — 从 `~/.lingshu/personalities/` 读取/切换 SOUL.md 文件
- [x] `/insights` — 从 SessionDb 计算真实统计 (模型分布、平均 token、工具频率)
- [x] `/paste` — 通过 `arboard` crate 读取剪贴板
- [x] `/queue` — 修复排空：在每次 agent 轮次完成后处理 prompt_queue — **在 app.rs 第 1018 行验证完成 (2026-03-29)**
- [ ] `/approve` / `/deny` — 接入待处理操作队列用于破坏性命令 — **仅桩：打印 "No pending actions" — 真实队列推迟**
- [x] 为每个新接入的处理器编写测试

### 8.2 死代码接入 (已实现但未连接)
- [x] 将 `pricing::estimate_cost()` 接入 `conversation.rs` (替换第 337 行的 `Cost::default()`) — **已在第 438 行完成 (2026-03-29 验证)**
- [x] 将 `model_router::resolve_turn_route()` 结果接入实际 provider 覆盖 (当前计算后丢弃)
- [x] 在 API 失败时调用 `model_router::fallback_route()` (当前从未调用)
- [x] 在 `SessionRecord` 中追踪 `tool_call_count` (当前始终为 0)
- [x] 在 `SessionRecord` 中追踪 `estimated_cost_usd` (当前始终为 None)
- [x] 从 `PromptBuilder::build()` 调用 `scan_for_injection()` (当前死代码)
- [x] 编写验证接入的测试

### 8.3 核心工具状态更新
**已真实 (2026-03-29 验证)：**
- [x] `execute_code` — 完整沙箱执行 (Python、JS、Bash、Ruby、Rust)
- [x] `checkpoint` — 完整创建/恢复/列表/差异，带 SHA-256
- [x] `mcp_client` — 完整 MCP stdio 客户端，带 JSON-RPC 2.0
- [x] `tts` — Edge TTS + OpenAI 后端

**仍需完善：**
- [x] `delegate_task` — 使用 `ctx.provider` 进行真实 LLM 子 agent 调用 (已接入)
- [x] 从 `CORE_TOOLS` 中移除无实现的幻影工具：
  `vision_analyze`, `mixture_of_agents`, `honcho_*` (4个), `ha_*` (4个), `browser_back/press/close/get_images/vision` (5个)
  — 实现或从工具集常量中移除以避免注册表警告

### 8.4 MCP + Cron + 技能管理 — 状态更新 (2026-03-29 验证)
**已真实：**
- [x] MCP 工具客户端 — `mcp_list_tools` + `mcp_call_tool`，带 stdio 传输
- [x] Cron 系统 — 完整 CLI，带 `cron_cmd.rs` (create、list、edit、pause、resume、run、remove、tick)
- [x] 插件系统 — 通过 `plugins.rs` + `plugins_cmd.rs` 完整发现 + 安装/更新/移除

**在阶段 11 修复 (2026-03-29)：**
- [x] `skill_manage` 工具 — 在 agent 对话中创建/编辑/删除技能
- [x] 桥接 `/cron` 斜杠命令到 `cron_cmd` 真实逻辑 (调用 `cron_cmd::status_snapshot()`)
- [x] 桥接 `/plugins` 斜杠命令到 `plugins.rs` 发现 (调用 `PluginManager::discover_all()`)
- [x] MCP：将环境变量从配置传递到生成的子进程 (`spawn()` 现在接受 `envs`)

### 8.5 CLI 子命令对等性 — 状态更新
**已真实 (2026-03-29 验证)：**
- [x] `lingshu sessions list/browse/export/delete/stats`
- [x] `lingshu config show/set/path`
- [x] `lingshu gateway start/stop/status`
- [x] `lingshu tools list/enable/disable`
- [x] `lingshu mcp list/add/remove`
- [x] `lingshu plugins list/install/update/remove`
- [x] `lingshu cron list/create/edit/pause/resume/run/remove`

**在阶段 11 修复 (2026-03-29)：**
- [x] `lingshu skills list/search/install/view/remove` — 从 CLI 进行技能管理

### 8.6 对话循环加固
- [x] API 失败时的回退模型 (主模型失败后调用 `fallback_route()`)
- [x] 长度截断续写 (如果 `finish_reason == "length"`，自动继续)
- [x] 空响应提示 (空内容时提示 "please continue")
- [x] 清理孤立工具结果 (无匹配 assistant tool_call 的 tool_result)
- [x] 为循环加固编写测试

### 8.7 阶段 8 E2E 验证
- [x] `cargo build` — 所有 crate 编译通过
- [x] `cargo test` — 所有测试通过 (525 个通过，0 个失败)
- [x] `cargo clippy -- -D warnings` — 零警告 (在阶段 11 修复：DispatchContext + skin_engine #[allow(dead_code)])
- [ ] 提交阶段 8

---

## 阶段 9 — UX/UI 大改 (OODA 驱动)

> **OODA 循环 1 (2026-03-29)：** lingshu TUI 与 edgecode 的深度对比
> (https://github.com/970205011/lingshu/edgecode) + 最佳 Rust TUI 工具。
>
> **观察：**
> - 输入是手动单行 `String` 缓冲区，带字节级光标数学。
>   无 readline 快捷键、无历史、无多行、无括号粘贴。Unicode 崩溃。
> - 对 42+ 斜杠命令无 Tab 补全。拼写错误产生硬 "Unknown command."
> - agent 思考时无旋转器/动画。仅静态 "Thinking..." 文本。
> - 输出是原始无样式文本。无 Markdown 渲染、无代码块检测。
> - 状态栏仅在显式 `/cost` 调用时更新，而非每次响应后。
> - 无输入行高亮 (有效命令无青色、无效无红色)。
> - 无 ghost-text / Fish 风格历史建议。
> - 流式模式静默禁用工具调用 (绕过 execute_loop)。
> - 两个断开连接的主题系统 (theme.rs + skin_engine.rs)。
>
> **来自 edgecode 的参考模式：**
> - rustyline，带 `Completer + Highlighter + Hinter` trait 用于输入
> - `HistoryHinter` 用于灰色 Fish 风格建议
> - `indicatif` 旋转器，带 RAII `SpinnerGuard` 模式
> - 流式状态机：Idle → Thinking → Progress → ToolExecution
> - 换行门控思考缓冲区 (防止碎片化输出)
> - 可组合 `StatusBar`，带颜色编码阈值段
> - 轻量级 Markdown 渲染器 (标题、粗体、带 `│` 前缀的代码块)
> - `strsim` 模糊匹配，用于未知命令的 "did you mean?"
>
> **决策：** 保留 ratatui (支持更丰富的分屏 UI + 鼠标 + 回滚)
> 但将手滚输入替换为 `tui-textarea` 并添加覆盖 widget
> 用于补全。在 ratatui 框架内添加 indicatif 等效旋转器。

### 9.0 架构决策
- 保留 ratatui 0.29 + crossterm 0.28 (分屏 TUI 优于 readline)
- 将手动输入 `String` 缓冲区替换为 `tui-textarea` crate (多行、unicode 安全、历史、readline 快捷键、括号粘贴)
- 将补全覆盖添加为 ratatui `List` widget，渲染在输入区域上方
- 在状态栏添加盲文旋转器 widget (无外部 crate，10 帧旋转)
- 添加轻量级 Markdown → ratatui `Text` 渲染器 (无外部 crate)
- 使用 `strsim::jaro_winkler` 进行模糊命令匹配
- 在每次 `check_responses()` 排空周期后自动更新状态栏

### 9.1 输入大改 — tui-textarea (P0)
- [x] 在 lingshu-cli Cargo.toml 中添加 `tui-textarea = "0.7"`
- [x] 将 `self.input: String` + `self.cursor: usize` 替换为 `TextArea<'a>`
- [x] 配置 TextArea：Emacs 键绑定、3 行高度、主题边框
- [x] 将 `TextArea::input(key_event)` 接入 `handle_key_event()`
- [x] 添加输入历史环形缓冲区 (`Vec<String>`，最大 500 条目)
- [x] 将上/下箭头接入历史循环 (加载到 TextArea)
- [x] 将 Enter 接入提交 (提取文本、推入历史、清空 TextArea)
- [x] 将 Ctrl+Enter / Shift+Enter 接入换行插入 (多行)
- [x] 将 Ctrl+C 接入取消当前输入 (清空 TextArea、重置历史位置)
- [x] 移除所有手动光标数学 (`self.cursor`、字节级插入/删除)
- [x] 编写测试：多行输入保留换行
- [x] 编写测试：上/下历史召回

### 9.2 斜杠命令 Tab 补全 (P1)
- [x] 构建 `CompletionState { candidates: Vec<(String,String)>, selected: usize, active: bool }`
- [x] 按 Tab 键时：如果输入以 `/` 开头，按前缀过滤命令，激活覆盖
- [x] 重复按 Tab 时：在候选中循环 `selected` 索引
- [x] 覆盖激活时按 Enter：接受选中候选，停用
- [x] 按 Escape / 任何非 Tab 键：停用覆盖
- [x] 将覆盖渲染为 `List` widget，直接定位在输入区域上方
- [x] 样式：选中项高亮、最多 8 个可见项、可滚动
- [x] 添加模糊回退：如果无前缀匹配，使用 `strsim::jaro_winkler` > 0.7
- [x] 在未知 `/` 命令分发时添加 "did you mean?" 建议
- [x] 在覆盖中显示命令名称旁描述 (IntelliSense 风格)
- [x] 在补全候选中包含命令别名 (通过 `CommandRegistry::all_names()`)
- [x] 编写测试：精确前缀匹配返回正确候选
- [x] 编写测试：模糊匹配建议最接近命令

### 9.3 动画旋转器 + 流式状态机 (P1)
- [x] 定义 `DisplayState` 枚举：`Idle`, `Thinking(frame)`, `Streaming(tokens)`, `ToolExec(name, frame)`
- [x] 添加 `SPINNER_FRAMES: &[&str] = &["⠋","⠙","⠹","⠸","⠼","⠴","⠦","⠧","⠇","⠏"]`
- [x] 创建 `SpinnerWidget`，在状态栏渲染当前帧 + 经过时间
- [x] 每 80ms 推进旋转器帧 (在 poll 前检查 event_loop)
- [x] agent 启动时：以 "Thinking..." 消息过渡到 `Thinking(0)`
- [x] 第一个 StreamEvent::Token 时：以 token 计数器过渡到 `Streaming(1)`
- [x] 工具执行时：以工具名称过渡到 `ToolExec(tool_name, 0)`
- [x] StreamEvent::Done 时：过渡到 `Idle`，显示完成时间
- [x] 添加升级等待消息：3s "Waiting...", 6s "+ Ctrl+C to cancel", 10s "Long wait..."
- [x] 编写测试：状态转换遵循预期序列

### 9.4 输出中的 Markdown 渲染 (P1)
- [x] 创建 `lingshu-cli/src/markdown_render.rs` 模块
- [x] 将行解析为样式化的 ratatui `Spans`：
  - `# Header` → 青色 + 粗体
  - `**bold**` → 粗体
  - `*italic*` → 斜体
  - `` `inline code` `` → 黄色
  - ```` ``` ```` 代码块 → 每行暗淡 `│` 前缀
  - `- list` → `  • item`
  - `> quote` → `  ▎ text` 暗淡
  - `---` → 暗淡 `─` 重复至宽度
- [x] 接入 `render()`：通过 Markdown 渲染器转换 `OutputLine` 文本
- [x] 缓存每个 `OutputLine` 的渲染 `Text` (避免每帧重新渲染)
- [x] 编写测试：代码块渲染带 `│` 前缀
- [x] 编写测试：嵌套粗体+斜体正确渲染

### 9.5 状态栏自动更新 (P1)
- [x] `check_responses()` 处理 `StreamEvent::Done` 后：更新 `token_count`, `session_cost`
- [x] 为 App 添加 `last_response_time: Option<Instant>` 用于延迟显示
- [x] 添加颜色编码成本阈值：绿色 < $0.10、黄色 < $1.00、红色 >= $1.00
- [x] 添加颜色编码 token 阈值：绿色 < 50k、黄色 < 100k、红色 >= 100k
- [x] 在状态栏显示模型名称 + provider (始终可见)
- [x] 实时流式反馈：token 计数 + tokens/秒 速率
- [x] 编写测试：状态栏在流完成后更新

### 9.6 输入行高亮 (P2)
- [x] 在 `render()` 中动态样式化输入文本：
  - 输入以 `/` 开头 + 有效命令 → 青色
  - 输入以 `/` 开头 + 无效命令 → 红色
  - 输入以 `@` 开头 → 绿色 (上下文引用)
  - 默认 → 主题前景色
- [x] 针对 `all_command_names` 验证命令 (包含别名)
- [x] 编写测试：`/help` 渲染青色，`/xyzzy` 渲染红色

### 9.7 Fish 风格历史 Ghost 文本 (P2)
- [x] 每次按键后，在历史中搜索以当前输入开头的条目
- [x] 如果找到匹配：将剩余文本渲染为 `Style::new().fg(Color::DarkGray)` 在光标后
- [x] 输入末尾按右箭头：接受 ghost 文本 (用完整匹配填充输入)
- [x] 任何改变前缀的编辑使 ghost 文本消失
- [x] 仅当输入 >= 2 字符时显示 ghost 文本 (避免噪音)
- [x] 编写测试：为匹配历史条目显示 ghost 文本
- [x] 编写测试：右箭头接受 ghost 文本

### 9.8 统一主题系统 (P2)
- [ ] 将 `skin_engine.rs` 预设合并到 `theme.rs` `Theme` 结构体
- [ ] 将 `code_theme` 字段应用于 Markdown 代码块渲染
- [ ] 移除 `SkinConfig` 和 `SkinEngine` 之间的重复
- [ ] 添加 `Theme::from_preset(name: &str) -> Theme` 构造器
- [ ] 编写测试：所有 6 个预设主题加载无 panic

### 9.9 阶段 9 E2E 验证
- [x] `cargo build` — 新依赖编译所有 crate
- [x] `cargo test` — 130 个测试通过 (所有现有 + 新增)
- [x] `cargo clippy` — CLI crate 中零新增警告
- [ ] 手动测试：输入 `/he` + Tab → 补全为 `/help`
- [ ] 手动测试：使用 Shift+Enter 输入多行 prompt
- [ ] 手动测试：agent 处理期间旋转器动画
- [ ] 手动测试：输出中的代码块有 `│` 前缀
- [ ] 手动测试：上箭头召回最后命令
- [ ] 提交阶段 9

> **OODA 循环 2 (2026-03-29)：** 构建后观察通过
>
> **观察：**
> - Tab 补全仅显示规范命令名称，非别名
> - 补全覆盖显示裸名称，无描述
> - 代码审查后所有 9 个 UX 功能验证完成
>
> **已采取操作：**
> - 添加 `CommandRegistry::all_names()` 返回名称 + 别名
> - 添加 `CommandRegistry::all_descriptions()` 用于别名 → 描述映射
> - 将 `CompletionState.candidates` 从 `Vec<String>` 改为 `Vec<(String, String)>`
> - 补全覆盖现在显示 "command — description"，带暗淡描述样式
> - 修复 clippy `manual_clamp` 警告

---

## 阶段 10 — UX/UI 深度重做 (OODA 循环 3)

> **OODA 循环 3 (2026-03-29)：** 用户测试揭示尽管有阶段 9 功能，UX 仍差。
> 根本原因：臃肿的边框框、无动态模型选择器、表情符号对齐
> 问题、Copilot provider 未验证。参考实现：edgecode。
>
> **架构决策：** 保留 ratatui TUI。修复渲染质量，而非架构。

### 10.0 观察 — 当前 UX 问题
1. **到处都是臃肿的框** — 输出区域、输入区域、状态栏都有带 `Borders::ALL` 的
   边框框。这浪费屏幕空间且看起来杂乱。
   Edgecode 使用无边框/空白驱动的布局。
2. **静态模型列表** — `/models` 显示硬编码目录。`/model` 需要输入
   精确的 `provider/model-name`。Edgecode 有从所有 provider 动态获取模型
   带模糊搜索选择器 UI。
3. **Copilot provider** — 未验证可用。Provider 解析链可能静默
   回退到 MockProvider。
4. **输出中的表情符号** — `OutputRole::User` 行前置 `❯` (没问题) 但框绘制
   边框 + 变宽文本导致对齐漂移。
5. **无模型选择器 UX** — 必须输入精确模型名称。无浏览、无模糊搜索、
   无箭头键选择。
6. **状态栏太杂乱** — 显示 `·` 分隔符、冗余间距。

### 10.1 定向 — 优先级排序
| 优先级 | 问题 | 影响 | 工作量 |
|----------|-------|--------|--------|
| P0 | 移除臃肿边框 → 无边框布局 | 高 (用户首先看到) | 低 |
| P0 | 清理状态栏 (无 `·`，紧凑) | 高 | 低 |
| P1 | 动态模型选择器覆盖 | 高 (核心 UX 流程) | 中 |
| P1 | 验证 Copilot provider 可用 | 高 (主要 provider) | 低 |
| P2 | 更好的横幅 (极简，无框) | 中 | 低 |
| P2 | 从框绘制上下文中移除表情符号 | 中 | 低 |
| P2 | 输入区域：最小边框，干净提示 | 中 | 低 |

### 10.2 决策 — 实施计划
1. **无边框输出区域** — 从输出段落移除 `Block::default().borders(Borders::ALL)`。
   使用空白 + 左边距代替。
2. **最小状态栏** — 单行、无边框、紧凑段，带空格分隔。
3. **干净输入区域** — 仅细底边框，或单行提示指示器。
4. **动态模型选择器** — TUI 覆盖 widget：从 provider 异步获取模型，
   显示带箭头键的可过滤列表，Enter 选择。类似 telescope/fzf。
5. **Copilot provider** — 在 `create_provider()` 中添加显式 `copilot` provider 路径。
6. **紧凑横幅** — 单行版本 + 模型，无边框。

### 10.3 行动 — 无边框/极简布局
- [x] 从输出区域 Block 移除 `Borders::ALL`
- [x] 从输入区域 textarea Block 移除 `Borders::ALL`
- [x] 将输入 Block 替换为细单行底部指示器
- [x] 向输出行添加左边距填充 (2 空格) 代替边框
- [x] 从输出 Block 移除 ` Lingshu ` 标题
- [x] 在输出和状态栏之间使用水平 `─` 分隔符 (1 字符)

### 10.4 行动 — 紧凑状态栏
- [x] 移除 `·` 点分隔符
- [x] 使用空格填充段：`model tokens cost [state]`
- [x] 成本右对齐，状态指示器左对齐
- [x] 状态栏使用暗淡灰色背景 (无边框)
- [x] 紧凑旋转器：`⠋ thinking 3s` 而非 ` ⠋ Thinking... (3s) `

### 10.5 行动 — 动态模型选择器覆盖
- [x] 向 App 添加 `ModelSelectorState`：候选、过滤文本、选中索引、激活
- [x] 在 `/model` (无参数) 上：激活覆盖，从 provider 异步获取模型
- [x] 从以下获取：Copilot (通过 edgequake-llm)、静态注册表作为回退
- [x] 将覆盖渲染为全屏 List，顶部带搜索过滤器
- [x] 上/下箭头导航，输入过滤 (模糊)，Enter 选择，Esc 取消
- [x] 选择时：使用选中模型调用 `handle_model_switch()`
- [x] 在列表中按 provider 分组模型

### 10.6 行动 — Copilot Provider 验证
- [x] 在 `create_provider()` 中，在 `from_env()` 之前添加显式 `copilot` 处理
- [x] 检查 Copilot 认证的 `GITHUB_TOKEN` 环境变量
- [x] 添加 tracing::info 用于 provider 选择路径
- [x] 使用 `copilot/gpt-4.1-mini` 模型字符串测试

### 10.7 行动 — 打磨
- [x] 最小单行横幅：`Lingshu v0.1.0 · copilot/gpt-4.1-mini`
- [x] 从所有框绘制上下文中移除表情符号
- [x] 用户输入回显：`> text` (非 `❯ text`)
- [x] 补全覆盖：移除边框，仅使用背景高亮
- [x] 一致配色方案：青色=命令、绿色=成功、黄色=警告、红色=错误、暗淡=元信息

### 10.8 阶段 10 验证
- [x] `cargo build` — 编译通过
- [x] `cargo test` — 所有测试通过 (525 个通过，0 个失败)
- [x] `cargo clippy` — 零警告 (在阶段 11 修复：DispatchContext、skin_engine dead_code、banner dead_code)
- [x] 手动：干净无边框输出
- [x] 手动：模型选择器带模糊搜索可用
- [x] 手动：Copilot provider 连接
- [ ] 提交阶段 10

---

## 推迟 (未来阶段)

- [ ] 平台适配器：Slack、Matrix、Email、Signal、SMS、Mattermost、钉钉
- [ ] 终端后端：Docker、SSH、Modal、Daytona
- [ ] RL 环境：Atropos 集成
- [ ] 浏览器 CDP WebSocket (browser_navigate 可用，其他需要 Runtime.evaluate)
- [ ] 视觉工具 (`vision_analyze` 通过多模态 API)
- [ ] 图像生成 (`generate_image` 通过 fal.ai/DALL-E)
- [ ] Home Assistant 集成 (`ha_*` 工具)
- [ ] Honcho AI 记忆集成 (`honcho_*` 工具)
- [ ] Skills Hub 市场 (agentskills.io)
- [ ] Skills Guard 安全扫描
- [ ] OAuth 登录/注销流程
- [ ] 自更新机制

---

## 阶段 11 — 审计与功能差距收尾 (2026-03-29)

> 深度代码审计揭示几个 plan.md 项目标记 `[ ]` 但已实现，
> 以及几个真实功能差距存在。此阶段记录修正和修复。

### 11.1 验证修正 (已实现，错误标记为开放)
- [x] `pricing::estimate_cost()` 在 conversation.rs 第 438 行接入 (错误标记为 `[ ]`)
- [x] `/queue` 在 app.rs 第 1018 行的 check_responses() 中排空 (错误标记为 `[ ]`)
- [x] `/cron` 桥接调用 `cron_cmd::status_snapshot()` 真实逻辑 (错误标记为 `[ ]`)
- [x] `/plugins` 桥接调用 `PluginManager::discover_all()` 真实逻辑 (错误标记为 `[ ]`)

### 11.2 真实差距修复
- [x] MCP 子进程环境变量透传 — `spawn()` 现在接受 `envs: &HashMap<String, String>`，通过 `.envs(envs)` 应用于 tokio Command；`mcp_list_tools` 和 `mcp_call_tool` 都从服务器 JSON 配置中提取 `env` 字段
- [x] `skill_manage` 工具 — 在对话中创建/编辑/删除技能，带路径遍历防护；添加 5 个测试；在 CORE_TOOLS 和 ACP_TOOLS 中注册
- [x] `lingshu skills list/view/search/install/remove` CLI 子命令 — 完整实现，带本地路径复制和 `git clone --depth=1` 支持；添加 5 个解析器测试

### 11.3 代码质量 (clippy 零警告)
- [x] `DispatchContext<'a>` 结构体 — 将 `process_response` + `dispatch_single_tool` 从 8→3 参数减少 (曾是 clippy too_many_arguments)
- [x] `skin_engine.rs` `#![allow(dead_code)]` — 推迟阶段 9.8 代码，尚未接入 theme.rs
- [x] `banner.rs` BANNER `#[allow(dead_code)]` — 横幅在 main.rs 中内联，常量未使用

### 11.4 阶段 11 验证
- [x] `cargo build` — 所有 crate 编译通过
- [x] `cargo test` — 535 个测试通过 (从 492 上升)，0 个失败，5 个忽略
- [x] `cargo clippy` — 零警告 (从 10 下降)

---

## 阶段 12 — 深度审计：hermes-agent 对等性与管道接入 (2025-07-15)

> hermes-agent (Python 参考) 与 lingshu (Rust 移植) 的对比审计。
> 重点：工具、技能、prompt/soul/memory，以及代码是否**实际接入**
> 运行时管道 — 而非仅存在于代码库中。

### 12.0 关键管道发现

审计揭示几个主要子系统作为**死代码**存在 —
完全实现但从未在实际对话管道中调用。

#### 关键-1：PromptBuilder 从未被调用
- `prompt_builder.rs` 存在，包含：DEFAULT_IDENTITY、10 个平台提示、上下文
  文件发现 (SOUL.md, AGENTS.md, .cursorrules, CLAUDE.md, .hermes.md,
  .cursor/rules/*.mdc)、注入扫描、YAML frontmatter 去除、
  记忆指导、session 搜索指导、技能 prompt 支持、20K 截断。
- **但是**：`prompt_builder.rs` 外部 (及其单元测试) 的代码从未调用
  `PromptBuilder::new()` 或 `.build()`。
- `conversation.rs:execute_loop()` 使用：
  `system_message.unwrap_or("You are a helpful assistant.")`
- `agent.rs:run_conversation()` 从 `chat()` 传递 `system_message: None`。
- **结果**：每次对话使用 "You are a helpful assistant." 作为
  系统 prompt。Agent 无身份、无平台感知、无上下文
  文件注入、无记忆指导。

#### 关键-2：chat_streaming() 绕过 execute_loop()
- `agent.rs:chat_streaming()` 直接调用 `provider.chat_with_tools_stream()`
  使用 `&[]` 工具定义 — **流式期间无工具可用**。
- TUI (app.rs) 通过 `chat_streaming()` 分发用户输入。
- **结果**：交互式 TUI 模式无工具执行能力。Agent
  在主要交互界面中无法搜索文件、编写代码、浏览网页或使用任何工具。

#### 关键-3：记忆从未加载到系统 prompt
- `memory_read`/`memory_write` 工具在工具层面存在且工作。
- **但是**：无代码在 session 启动时加载 MEMORY.md 并将其注入
  系统 prompt (hermes 通过 `MemoryStore.__init__` 中的冻结快照模式 → `prompt_builder.py:_memory_section()` 实现)。
- **结果**：Agent 每次 session 以零记忆上下文启动。
  即使它通过工具写入记忆，它们也永远不会出现在
  未来 session 的系统 prompt 中。

#### 关键-4：技能从未组装到系统 prompt
- `skills_list`/`skill_view` 工具存在，供 agent 发现技能。
- **但是**：无代码在 prompt 构建时扫描技能目录并
  在系统 prompt 中包含技能描述/prompt (hermes 通过
  `prompt_builder.py:_skill_prompts()` 使用渐进披露
  和磁盘缓存实现)。
- **结果**：Agent 不知道有哪些技能可用，除非它
  显式调用 skills_list。无技能 prompt 被注入。

### 12.1 P0 — 接入 Prompt 管道 (agent 无这些则无法运行)

> **状态：全部修复** — 截至 2025-07-15 session 验证已接入并运行。

- [x] **将 PromptBuilder 接入 execute_loop**：`conversation.rs:execute_loop()`
  在 session 启动时调用 `PromptBuilder::new(platform).build(system_message, Some(cwd), &mem, skill_prompt.as_deref())`。
  `"You are a helpful assistant."` 回退已移除。
  配置标志 `skip_context_files` 和 `skip_memory` 被透传。

- [x] **修复 chat_streaming 以使用 execute_loop**：`agent.rs:chat_streaming()`
  现在完全委托给 `execute_loop()`，将 `Some(&chunk_tx)` 作为 event_tx。
  工具在流式/TUI 模式下可用。流式通过
  将最终响应分块为词 token 模拟。

- [x] **在 session 启动时接入记忆加载**：`conversation.rs` 调用
  `load_memory_sections(lingshu_home)` 读取 MEMORY.md 和 USER.md；
  结果传递给 `PromptBuilder.build()`。冻结快照模式应用：
  会话中 `memory_write` 更新磁盘但不更新缓存的系统 prompt。

- [x] **接入技能 prompt 组装**：`conversation.rs` 调用
  `load_skill_summary(lingshu_home)` 扫描 `~/.config/lingshu/skills/`
  带嵌套类别支持 (见阶段 13)。结果注入系统
  prompt 的 `## Available Skills` 下。

- [x] **添加 SKILLS_GUIDANCE 常量**：SKILLS_GUIDANCE 文本存在于
  `prompt_builder.rs` 中，当技能可用时追加到系统 prompt。

### 12.2 P1 — 工具功能对等性

#### 12.2.1 记忆工具
- [ ] **将记忆升级至 hermes 对等性**：将基本追加式
  `memory_write` 替换为基于 action 的 API，匹配 hermes：`add`, `replace`,
  `remove`, `read` 操作。为 replace/remove 添加子字符串匹配。
- [ ] **添加字符限制**：为 MEMORY.md 实现 2200 字符限制和
  为 USER.md 实现 1375 字符限制 (或可配置等效项)。
- [ ] **添加 USER.md**：hermes 维护单独的 MEMORY.md (agent 笔记)
  和 USER.md (用户画像)。Edgecrab 仅有 memory_read/memory_write
  无用户画像概念。
- [ ] **添加注入扫描**：在包含到系统 prompt 前扫描记忆内容中的 prompt 注入
  尝试。
- [ ] **添加文件锁定**：写入 MEMORY.md 时使用文件/建议锁
  防止并发损坏 (hermes 使用 fcntl)。

#### 12.2.2 技能工具
- [ ] **解析技能 frontmatter**：`skills_list` 应解析每个技能的 SKILL.md 的 YAML
  frontmatter 以提取名称、描述、类别、平台 — 而非仅列出目录名称。
- [ ] **渐进披露**：`skill_view` 应支持链接文件加载 (`read_files` frontmatter 字段) 并在
  查看技能时加载相关文件，而非仅主文件内容。
- [ ] **平台感知过滤**：按平台兼容性过滤技能
  (例如，CLI 专用技能不应出现在 Telegram 网关中)。
- [ ] **类别描述**：在列表中按类别分组技能，带人类可读描述。
- [ ] **技能 prompt 缓存**：将组装的技能 prompt 缓存到磁盘
  (hermes 使用 `~/.cache/hermes_skill_prompts_<hash>.txt`) 以避免每次 session 启动重新扫描。

#### 12.2.3 委派任务
- [ ] **子 agent 中的多工具循环**：当前 `delegate_task` 执行
  单轮 LLM 补全，无工具定义。移植 hermes
  架构：生成子 Agent 实例，带工具访问权限，让其运行完整 execute_loop。
- [ ] **批量/并行模式**：hermes 支持 `mode: "batch"` 与
  `MAX_CONCURRENT_CHILDREN=3` 用于并行子任务执行。
- [ ] **深度限制**：实现 `MAX_DEPTH=2` 以防止递归委派炸弹。
- [ ] **被阻止工具强制执行**：子 agent 不应访问
  `delegate_task`, `clarify`, `memory`, `send_message`, `execute_code`
  (匹配 hermes 的 DELEGATE_BLOCKED_TOOLS)。
- [ ] **隔离终端会话**：每个子 agent 应获得自己的终端 session/cwd，非共享父级。

#### 12.2.4 执行代码 (PTC)
- [ ] **程序化工具调用**：hermes 实现复杂的
  Unix 域套接字 RPC 机制，其中父级生成
  `hermes_tools.py` 桩，生成子进程，子进程通过 UDS 回调父级的工具。Edgecrab 当前执行直接子进程，无工具回调能力。
- [ ] **沙箱允许工具**：实现 SANDBOX_ALLOWED_TOOLS 子集
  (web_search, web_extract, read_file, write_file, search_files, patch,
  terminal) — 仅这些工具应从执行代码中可调用。

#### 12.2.5 浏览器工具 (7 → 11)
- [ ] **browser_back**：向后导航浏览器历史 (hermes 有此功能)。
- [ ] **browser_press**：按键盘键 (Enter、Escape、Tab 等)。
- [ ] **browser_close**：显式关闭浏览器/标签。
- [ ] **browser_get_images**：从当前页面提取所有图像。

#### 12.2.6 与 hermes 相比缺失的工具
- [ ] **vision_analyze**：通过 LLM 视觉 API 进行多模态图像分析。
- [ ] **image_generate**：通过 fal.ai / DALL-E 生成图像。
- [ ] **mixture_of_agents**：复杂查询的多模型共识。
- [ ] **cronjob**：调度周期性任务 (hermes 有完整 cron 系统)。
- [ ] **send_message**：跨平台消息发送 (网关)。
- [ ] **honcho_***：AI 记忆集成 (honcho_add, honcho_search,
  honcho_list, honcho_delete)。
- [ ] **ha_***：Home Assistant 集成 (ha_list_devices, ha_control,
  ha_get_state, ha_run_automation)。

### 12.3 P2 — Prompt 与上下文工程对等性

- [ ] **移植 hermes DEFAULT_AGENT_IDENTITY**：当前 lingshu
  DEFAULT_IDENTITY 已定义但从未使用 (关键-1)。一旦接入，
  验证其匹配 hermes 的 Nous Research 身份文本质量：详细
  个性特征、记忆/技能使用说明、代码风格
  偏好、交互协议。

- [ ] **平台特定的 MEDIA 提示**：hermes 的平台提示包含
  丰富的 `MEDIA:` 部分，指定如何按平台交付文件
  (例如，WhatsApp：作为文档附件发送，Telegram：发送带标题的照片，CLI：保存到磁盘并显示路径)。Edgecrab 的平台提示
  缺少这些 MEDIA 交付说明。

- [ ] **上下文文件优先级顺序**：hermes 向上遍历目录树至
  git 根目录查找 `.hermes.md`/`HERMES.md`，带特定优先级：
  HERMES.md > .hermes.md > .cursorrules。验证 lingshu 的实现
  匹配此遍历和优先级顺序。

- [ ] **冻结快照记忆模式**：系统 prompt 在 session 启动时获取记忆
  快照。会话中 memory_write 更新磁盘但不
  更新 `cached_system_prompt`。当会话中调用 memory_read 时，从磁盘读取 (实时状态)。这保留 prompt
  缓存效率 (Anthropic 对缓存未命中收费)。

- [ ] **上下文压缩对等性**：hermes 在 `context_compressor.py` 中有结构化摘要
  模板与 SUMMARY_PREFIX 和工具输出修剪。验证 lingshu 的上下文压缩
  (conversation.rs) 匹配摘要质量并保留关键
  跨压缩信息。

- [ ] **@context 引用**：hermes 支持 @file, @url, @diff,
  @staged, @folder, @git 内联引用，在发送时展开。验证 lingshu 在 conversation.rs 中的实现匹配所有
  引用类型和展开行为。

- [ ] **Prompt 缓存策略**：hermes 在 `prompt_caching.py` 中实现 Anthropic 的
  `system_and_3` 策略 — 系统 prompt + 前 3 条消息获取 cache_control 断点。验证 lingshu 的
  `CachePromptConfig` 实际有效 (当前仅在 chat_streaming 路径中使用，该路径绕过工具)。

### 12.4 P2 — 工具集与网关对等性

- [ ] **平台特定工具集**：hermes 定义每平台工具集
  (hermes-telegram, hermes-discord, hermes-whatsapp 等) 带
  平台适用工具选择。Edgecrab 有 CORE_TOOLS 和
  ACP_TOOLS 但无平台特定工具集定义。

- [ ] **可组合工具集包含**：hermes 工具集支持
  `includes` 字段用于组合 (例如，`hermes-cli` 包含 `core`)。
  验证 lingshu 的别名系统 (`coding`, `research`, `debugging`,
  `safe`, `all`, `minimal`) 提供等效灵活性。

### 12.5 阶段 12 验证
- [x] P0 修复后：`cargo build` 编译，`cargo test` 通过，agent
  实际使用组装的系统 prompt (非 "You are a helpful assistant.")
- [x] TUI 交互模式可以执行工具 (非仅流式文本)
- [x] 记忆内容在 session 启动时出现在系统 prompt
- [x] 技能描述出现在系统 prompt
- [x] `cargo clippy` — 保持零警告

---

## 阶段 13 — SubAgentRunner + 工具进度流式 + 技能对等性 (2025-07-15)

> 从阶段 12 审计继续。本 session 解决所有剩余 P0/P1 差距。  
> 构建：`cargo build` ✅ | 测试：**558 通过，0 失败，5 忽略** ✅ | Clippy：0 警告 ✅

### 13.1 SubAgentRunner 实现 (P0 — delegate_task 此前无法运行)

此前 `dispatch_single_tool` 向每个工具传递 `None` 作为 `sub_agent_runner` 参数，
使 `delegate_task` 的 `runner.run_task()` 调用不可达的死代码。

- [x] **创建 `crates/lingshu-core/src/sub_agent_runner.rs`** — 新文件实现
  `CoreSubAgentRunner` 结构体，满足 `SubAgentRunner` trait (在
  `lingshu-tools` 中定义以避免循环依赖)：
  - `CoreSubAgentRunner { provider, tool_registry, platform, model }`
  - `impl SubAgentRunner::run_task()` — 生成子 `AgentBuilder` 带 `quiet_mode`，
    覆盖 `enabled_toolsets`，禁用嵌套委派，运行完整 `execute_loop`
- [x] **接入 `execute_loop`**：在主循环前从
  `provider`, `tool_registry`, `config.platform`, `config.model` 实例化一次
- [x] **通过 `DispatchContext` 传递**：添加 `sub_agent_runner` 字段；
  `dispatch_single_tool` 现在接收它而非 `None`
- [x] **并行生成安全**：并行分发内部 `DispatchContext` 使用
  `event_tx: None` — ToolExec 事件已在生成并行任务前发出

### 13.2 StreamEvent::ToolExec — TUI 工具进度可见性

此前 TUI 在 token 爆发之间不显示工具正在执行的指示。

- [x] **向 `agent.rs` 添加 `StreamEvent::ToolExec(String)` 变体**
- [x] **`execute_loop` 接受 `event_tx` 参数**：`chat_streaming` 传递
  `Some(&chunk_tx)`；`run_conversation` 传递 `None`
- [x] **在 `process_response()` 中每个工具分发前发出事件**：
  每个工具调用一个事件，带工具函数名称
- [x] **TUI 路由** (`app.rs`)：添加 `AgentResponse::ToolExec(String)` 变体；
  `check_responses` 将 `DisplayState` 转换为 `ToolExec { name, frame, started }`
  显示带工具名称的旋转器；Token 事件转换回 `Streaming`
- [x] **E2E 测试修复**：更新 `e2e_copilot.rs` 对 `StreamEvent` 的匹配以穷尽

### 13.3 技能对等性改进

#### `load_skill_summary` 中的嵌套类别支持

- [x] 使用内部 `scan_dir` 递归函数重写 `prompt_builder.rs` 中的 `load_skill_summary`，
  支持两种技能布局：
  - 扁平：`skills/skill-name/SKILL.md` → 无类别标题，直接渲染
  - 嵌套：`skills/category/skill-name/SKILL.md` → 先发出 `### category` 标题
- [x] 技能和类别按字母排序；类别标题每组发出一次
- [x] 测试：`load_skill_summary_flat_skills`, `load_skill_summary_nested_categories`,
  `load_skill_summary_returns_none_when_no_skills_dir`

#### `skill_manage` 补丁操作

- [x] **向 `skills.rs` 中的 `skill_manage` 工具添加 `patch` 操作**：
  - 读取 SKILL.md 内容，计数 `old_string` 的精确出现次数
  - 0 匹配或 >1 匹配时出错，带描述性消息 (强制执行唯一性)
  - 执行单次 `replacen(old, new, 1)` 并写回磁盘
  - 镜像 `file_patch` 工具行为 — 定向、安全、查找替换
- [x] Schema 更新：`"enum": ["create", "edit", "patch", "delete"]`；`old_string`/
  `new_string` 可选参数已文档化
- [x] 测试：`patch_skill_replaces_unique_occurrence`, `patch_skill_no_match_returns_error`,
  `patch_skill_multiple_matches_returns_error`, `patch_skill_not_found_returns_error`

### 13.4 阶段 13 验证

| 检查 | 结果 |
|-------|--------|
| `cargo build` | ✅ 干净编译 |
| `cargo test` | ✅ 558 通过，0 失败，5 忽略 |
| `cargo clippy -- -D warnings` | ✅ 0 警告 |
| 新测试 (共 7 个) | ✅ 全部通过 |
| `delegate_task` 功能 | ✅ CoreSubAgentRunner 已接入 |
| TUI 工具进度可见 | ✅ ToolExec 旋转器状态 |

### 13.5 剩余 P1 项目 (下次 Session)

- [ ] **记忆文件锁定**：使用 `fd-lock` crate 防止并发 MEMORY.md 损坏
- [ ] **delegate_task 深度限制**：在 `CoreSubAgentRunner` 中实现 `MAX_DEPTH=2` 防护
- [ ] **delegate_task 被阻止工具**：子 agent 不得访问 `delegate_task`, `memory`,
  `execute_code` (匹配 hermes `DELEGATE_BLOCKED_TOOLS`)
- [ ] **execute_code PTC**：来自 hermes 的 Unix 域套接字 RPC 模式，用于从执行代码中
  程序化工具调用
- [ ] **记忆操作对等性**：移植 hermes `add`/`replace`/`remove` 操作 API 与
  字符限制 (MEMORY.md 2200，USER.md 1375)