# Lingshu CLI Setup 与工具系统改造协同方案

> 版本：v1.0  
> 作者：方案智能体  
> 日期：2026-07-17  
> 适用范围：lingshu-cli、lingshu-tools、lingshu-mcp 及相关 IDS 层

---

## 1. 背景

当前 Lingshu CLI 的 `lingshu setup` 和 `lingshu gateway configure` 向导存在以下问题：

1. **硬编码配置字段**：`setup.rs` 中维护了一个独立的 `CurrentConfig` 结构，只覆盖 `AppConfig` 的很小一部分（model、tools、gateway、agent、vision、embedding）。大量 `AppConfig` 字段无法通过 setup 配置。
2. **前后端不同步**：平台列表、provider 列表、工具集列表都写在 CLI 里，与后端 IDS 的演进不同步。
3. **存在死状态**：`ShelfPhase::BgOp` 没有任何地方设置，属于废弃状态。
4. **提示语言为英文**：用户希望 CLI 的提示统一为中文。

与此同时，工具系统正在进行 MCP 化改造，可能会新增 `lingshu-mcp` crate、拆分 `lingshu-skill`，并改变工具集（toolsets）的抽象模型。

因此需要制定一个协同方案，让两个改造工作能够有序、低冲突地推进。

---

## 2. 目标

1. **短期**：将 CLI 的英文提示改为中文，提升中文用户体验。
2. **中期**：清理 CLI 中的死状态、误标 `#[allow(dead_code)]`、已废弃的 provider 等。
3. **长期**：将 `lingshu setup` 从硬编码菜单改造为 **由后端 IDS schema 驱动** 的向导，支持：
   - 从 `ModelCatalog` / `normalize_provider_name` 读取 provider 列表
   - 从 `lingshu-tools` IDS 读取工具集/工具来源
   - 从 `PlatformRegistry` 读取网关平台
   - 支持 MCP 服务器配置
   - 支持更多 `AppConfig` 字段的可配置化

---

## 3. 当前问题清单

### 3.1 状态机层面

| 问题 | 位置 | 状态 | 建议 |
|------|------|------|------|
| `ShelfPhase::BgOp` 是死状态 | `turn_activity.rs` | 可删除 | 直接删除 |
| `DisplayState::ToolExec` 被误标 `#[allow(dead_code)]` | `display_state.rs` | 在使用 | 移除误标 |
| `#[allow(dead_code)]` 过多 | 多个文件 | 需排查 | 运行 clippy 后逐个处理 |

### 3.2 Setup 层面

| 问题 | 位置 | 影响 |
|------|------|------|
| `CurrentConfig` 是 `AppConfig` 的手写子集 | `setup.rs` | 大量字段无法配置 |
| provider 列表硬编码 | `setup.rs` | 包含 copilot/anthropic/gemini/xai 等已废弃 provider |
| 工具集列表硬编码 | `setup.rs` | 无法自动适配工具系统改造 |
| Gateway 平台硬编码 | `gateway_catalog.rs` | 与 `PlatformRegistry` 不同步，缺少 `Acp`、`Cron` |
| Gateway 配置忽略策略字段 | `setup.rs` | 不处理 `disabled_platforms`、`home_channels`、`group_policy` 等 |

### 3.3 架构层面

- CLI 与后端是"前后分离"：CLI 不知道后端接口变化，需要程序员手动同步。
- 工具系统 MCP 化后，"工具集"概念可能变成"工具来源"（内置/MCP/技能），setup 菜单需要相应调整。

---

## 4. 总体策略

采用**三阶段推进**，分 Git 分支实施：

```mermaid
gantt
    title 工作阶段
    dateFormat  YYYY-MM-DD
    section 阶段一：安全清理
    删除死状态/误标 dead_code   :a1, 2026-07-17, 2d
    删除已废弃 provider         :a2, after a1, 1d
    section 阶段二：汉化
    setup 英文提示改中文        :b1, 2026-07-17, 3d
    gateway_setup 英文提示改中文  :b2, after b1, 2d
    其他 CLI 命令英文提示改中文   :b3, after b2, 3d
    section 阶段三：IDS 驱动重构
    工具系统 MCP 改造完成       :c1, 2026-07-20, 7d
    设计 IDS 驱动 setup 架构     :c2, after c1, 3d
    重构 setup 为 AppConfig 驱动 :c3, after c2, 5d
    新增 MCP server 配置向导     :c4, after c3, 3d
```

### 4.1 分支规划

| 分支 | 范围 | 依赖 | 可独立合并 |
|------|------|------|----------|
| `feature/cli-setup-dead-code-cleanup` | 删除死状态、误标、废弃 provider | 无 | 是 |
| `feature/cli-setup-chinese-text` | 英文提示汉化 | 无 | 是 |
| `feature/tools-mcp-refactor` | 工具系统 MCP 改造 | 无 | 是 |
| `feature/cli-setup-ids-driven` | IDS 驱动的 setup 重构 | 工具系统改造完成 | 否 |

**推荐执行顺序**：

1. 先并行做 `feature/cli-setup-dead-code-cleanup` 和 `feature/cli-setup-chinese-text`
2. 然后做 `feature/tools-mcp-refactor`
3. 最后做 `feature/cli-setup-ids-driven`

---

## 5. 阶段一：安全清理

### 5.1 删除 `ShelfPhase::BgOp`

`ShelfPhase::BgOp` 只在 `tui_spinner.rs` 和 `turn_activity.rs` 的 match 分支中被引用，没有任何地方调用 `set_phase(ShelfPhase::BgOp)`。

**操作**：
- 从 `ShelfPhase` 枚举中删除 `BgOp`
- 删除 `turn_activity.rs` 中 `phase_line()` 对 `BgOp` 的匹配
- 删除 `tui_spinner.rs` 中 `ShelfPhase::BgOp` 的匹配

### 5.2 移除 `DisplayState::ToolExec` 的误标

`DisplayState::ToolExec` 在 `app/response_dispatch.rs` 多处被设置，不属于 dead_code。

**操作**：
- 删除 `display_state.rs:27` 的 `#[allow(dead_code)]`

### 5.3 同步 provider 列表

根据 `lingshu-llm` 的 IDS 和 `normalize_provider_name`，当前只支持 OpenAI 兼容 provider。

**操作**：
- 从 `setup.rs` 的 `PROVIDER_ENV_MAP` 中删除：
  - `GITHUB_TOKEN` / copilot
  - `ANTHROPIC_API_KEY` / anthropic
  - `GOOGLE_API_KEY` / gemini
  - `XAI_API_KEY` / xai
- 保留 OpenAI 兼容 provider：openai、deepseek、openrouter、ollama、lmstudio 等
- 注意：具体保留列表需与 `lingshu-llm/src/model_catalog.rs` 和 `catalog.yaml` 保持一致

### 5.4 运行 clippy 排查其他 dead_code

```bash
cargo clippy -p lingshu-cli -- -D warnings -W dead_code
```

逐条分析新增的 dead_code 警告，确认是否真的可以删除。

---

## 6. 阶段二：CLI 汉化

### 6.1 范围

所有 **与用户直接交互** 的英文提示都需要改为中文，包括：

- `setup.rs` 所有 `println!` 和 dialoguer prompt
- `gateway_setup.rs` 所有 `println!` 和 dialoguer prompt
- `auth_cmd.rs` 输出提示
- `doctor.rs` 输出提示
- `status_cmd.rs` 输出提示
- `update.rs` 输出提示
- `main.rs` 启动/错误提示
- 其他命令文件（`cron_cmd.rs`、`profile.rs`、`logs_cmd.rs` 等）

**不包括**：
- 内部日志（`tracing::info!` 等）
- 测试代码中的断言消息
- 代码注释
- 传递给后端/LLM 的字符串
- 配置文件中的英文键名（如 `model.default`）

### 6.2 原则

1. **简洁自然**：中文提示不要太长，适合终端显示。
2. **保留 emoji**：✅ / ⚠️ / ◆ 等视觉符号可以保留，帮助快速识别。
3. **统一语气**：使用"你"而不是"您"，保持工具感。
4. **格式占位符保留**：`${env}`、`{}` 等格式化占位符不变。
5. **键盘提示保留**：Enter、Esc、Ctrl+C 等保留英文或中文（例如"按 Enter 确认"）。

### 6.3 示例对照

| 原文 | 中文 |
|------|------|
| `Welcome to Lingshu — AI terminal agent` | `欢迎使用 Lingshu —— AI 终端助手` |
| `Step 1 of 2: Model & Provider` | `第 1/2 步：模型与提供商` |
| `Choose your LLM provider` | `选择你的 LLM 提供商` |
| `Multiple providers detected — choose one` | `检测到多个提供商，请选择一个` |
| `Configure messaging platforms now?` | `现在配置消息平台吗？` |
| `Setup complete!` | `设置完成！` |
| `Quick start:` | `快速开始：` |
| `What would you like to configure?` | `你想配置什么？` |
| `Change provider?` | `更换提供商？` |
| `Configure custom base URL?` | `配置自定义 Base URL？` |
| `Enable streaming?` | `启用流式输出？` |
| `Reconfigure enabled toolsets?` | `重新配置启用的工具集？` |
| `Platform to configure` | `选择要配置的平台` |
| `Done` | `完成` |
| `Gateway configuration saved to` | `网关配置已保存到` |

### 6.4 验收标准

- `lingshu-cli` 中所有面向用户的 `println!`/`eprintln!`/dialoguer prompt 都是中文
- 测试能正确运行（需要更新部分测试的期望值）
- 使用体验无明显违和感

---

## 7. 阶段三：工具系统 MCP 改造

> 本阶段由负责工具系统的智能体主导，本方案只说明与 CLI setup 的接口边界。

### 7.1 核心原则：框架和依赖分开

- **框架层**：`ToolHandler` / `ToolRegistry` / `ToolContext` 留在 `lingshu-tools`，作为通用工具注册框架
- **扩展机制**：MCP 协议实现拆到 `lingshu-mcp`，作为工具系统的扩展机制
- **具体实现**：未来将 web_search、computer_use 等重型工具迁为独立 MCP 服务器
- **技能系统**：暂时不拆，留在 `lingshu-tools`，等 MCP 改造完成、架构稳定后再评估

### 7.2 MCP 改造范围

**`lingshu-mcp` 只做 Client 侧（MCP Host）**，不做 Server 侧。

| 归属 | 内容 | 说明 |
|------|------|------|
| `lingshu-mcp` | MCP Client / Host | 连接管理、协议实现、动态工具注册 |
| `lingshu-tools` | `ToolHandler` / `ToolRegistry` / `ToolContext` | 通用工具注册框架 |
| `lingshu-tools` | 技能管理系统 | 暂时不拆 |
| 独立服务 | 具体 MCP 服务器 | 未来可能拆出（如 web-search server） |

### 7.3 目标架构

```mermaid
graph TD
    subgraph "lingshu-tools"
        A[ids/registry.rs] --> B[ToolHandler]
        A --> C[ToolRegistry]
        A --> D[ToolContext]
        E[ids/toolsets.rs] --> F[工具来源策略]
        G[ids/config_ref.rs] --> H[AppConfigRef]
        I[skills/] --> J[技能管理系统]
    end
    
    subgraph "lingshu-mcp（新增）"
        K[client.rs] --> L[单个 MCP server 连接]
        M[host.rs] --> N[多 server 管理]
        O[config.rs] --> P[McpServerConfig]
        Q[registry.rs] --> R[动态工具注册]
        S[auth.rs] --> T[OAuth / Bearer]
        U[protocol.rs] --> V[协议常量]
    end
    
    subgraph "外部世界"
        W["第三方 MCP 服务器"]
        X["自研 MCP 服务器"]
    end
    
    subgraph "CLI"
        Y[setup.rs] --> Z[读取工具来源]
        Y --> AA[配置 MCP server]
        Y --> AB[技能配置]
    end
    
    F --> Y
    R --> Y
    J --> Y
    M --> W
    M --> X
```

### 7.4 `lingshu-mcp` IDS 接口定义

#### 7.4.1 `ids/client.rs`

```rust
pub trait McpClient: Send + Sync {
    async fn list_tools(&self) -> Result<Vec<ToolSchema>, McpError>;
    async fn call_tool(&self, name: &str, args: Value) -> Result<String, McpError>;
    async fn list_resources(&self) -> Result<Value, McpError>;
    async fn read_resource(&self, uri: &str) -> Result<String, McpError>;
    fn server_name(&self) -> &str;
}
```

#### 7.4.2 `ids/host.rs`

```rust
pub trait McpHost: Send + Sync {
    async fn connect(&self, server_name: &str) -> Result<(), McpError>;
    async fn get_client(&self, server_name: &str) -> Result<Box<dyn McpClient>, McpError>;
    async fn discover_and_register(&self, registry: &mut ToolRegistry) -> Result<(), McpError>;
    fn reload_connections(&self);
    fn list_servers(&self) -> Vec<McpServerStatus>;
}
```

#### 7.4.3 `ids/config.rs`

```rust
pub struct McpServerConfig {
    pub name: String,
    pub enabled: bool,
    pub url: Option<String>,           // HTTP server
    pub command: Option<String>,       // Stdio server
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
    pub env: HashMap<String, String>,
    pub headers: HashMap<String, String>,
    pub bearer_token: Option<String>,
    pub oauth: Option<OAuthConfig>,
    pub timeout: Option<u64>,
    pub connect_timeout: Option<u64>,
    pub include_tools: Vec<String>,
    pub exclude_tools: Vec<String>,
}

pub struct OAuthConfig {
    pub token_url: String,
    pub grant_type: OAuthGrantType,
    pub client_id: Option<String>,
    pub client_secret: Option<String>,
    pub auth_method: OAuthClientAuthMethod,
    pub scopes: Vec<String>,
    pub audience: Option<String>,
    pub refresh_token: Option<String>,
}
```

#### 7.4.4 `ids/registry.rs`

```rust
pub fn register_dynamic_tools(
    host: &dyn McpHost,
    registry: &mut ToolRegistry,
) -> Result<(), McpError>;
```

### 7.5 需要稳定的 IDS 接口

在 `feature/cli-setup-ids-driven` 开始前，以下接口必须稳定：

1. `lingshu-tools::ids::toolsets`
   - 工具来源/工具集的最终抽象
   - 是否还有 "toolset" 概念，还是变成 "tool source"

2. `lingshu-mcp::ids::config::McpServerConfig`
   - 结构体字段（已在 7.4.3 定义）
   - 默认值
   - 验证方法

3. `lingshu-mcp::ids::host::McpHost`
   - `connect()` / `get_client()` / `discover_and_register()` / `reload_connections()` / `list_servers()`

4. `lingshu-core::AppConfig`
   - `tools` 字段的最终形态
   - `mcp_servers` 字段

5. `lingshu-tools::ToolRegistry` 的查询方法
   - 如何列出可用的内置工具
   - 如何列出已启用的工具集

### 7.6 CLI 侧需要新增的能力

1. 列出可用的 MCP 工具来源
2. 添加/编辑/删除 MCP server 配置
3. 测试 MCP server 连接
4. 将 MCP 工具与工具集关联

---

## 8. 阶段四：IDS 驱动的 Setup 重构

### 8.1 核心思路

将 `setup.rs` 从"手写菜单 + 手写 `CurrentConfig`"改造为：

```mermaid
graph LR
    A[AppConfig] --> B[配置 Schema]
    B --> C[菜单生成器]
    C --> D[各配置页面]
    D --> E[保存回 AppConfig]
```

即：
- 不再维护 `CurrentConfig`
- 直接加载和修改 `AppConfig`
- 菜单项由 `AppConfig` 的字段和可选元数据生成
- 列表项（provider、toolset、platform）从 IDS 读取

### 8.2 具体改造点

#### 8.2.1 删除 `CurrentConfig`

`CurrentConfig` 存在的理由是"轻量级 YAML round-trip"。但事实证明它导致：
- 字段遗漏
- 前后端不一致
- 保存逻辑复杂

改造后：
- 使用 `lingshu_core::AppConfig::load_from()` 加载
- 使用 `AppConfig` 字段直接修改
- 使用 `AppConfig::save_to()` 保存

#### 8.2.2 Provider 列表从 `lingshu-llm` IDS 读取

```rust
// 不再使用硬编码的 PROVIDER_ENV_MAP
let providers = lingshu_llm::ids::model::available_providers();
```

或使用 `ModelCatalog` 的 provider 列表。

#### 8.2.3 工具集/工具来源从 `lingshu-tools` IDS 读取

```rust
// 不再使用硬编码的 ["core", "web", "terminal", ...]
let sources = lingshu_tools::ids::toolsets::available_tool_sources();
```

#### 8.2.4 平台列表从 `PlatformRegistry` 读取

```rust
// 不再使用硬编码的 PLATFORMS
let platforms = lingshu_gateway::PlatformRegistry::all();
```

#### 8.2.5 支持更多 AppConfig 字段

逐步将以下字段纳入 setup 可配置范围：

- `agent.system_prompt`
- `agent.personalities`
- `logging.level`
- `lsp.enabled`
- `memory`
- `skills`
- `security`
- `approvals`
- `plugins`
- `mcp_servers`
- `voice`
- `tts`
- `stt`
- `image_generation`
- `updates`
- `kanban`
- `surreal`
- `checkpoints`
- `computer_use`
- `goals`
- `moa`

#### 8.2.6 菜单结构重新设计

```text
lingshu setup
├── 模型与提供商
│   ├── 默认模型
│   ├── 提供商
│   ├── Base URL
│   ├── API Key 环境变量
│   ├── 最大迭代次数
│   └── 流式输出
├── 工具与 MCP
│   ├── 内置工具来源
│   ├── MCP 服务器
│   └── 技能系统
├── 网关与消息平台
│   ├── 平台列表
│   ├── 绑定地址
│   ├── 主频道
│   └── 群聊策略
├── 高级设置
│   ├── 记忆
│   ├── 审批
│   ├── LSP
│   ├── 语音
│   ├── 插件
│   └── 其他
└── 保存并退出
```

### 8.3 验收标准

- 新增后端字段后，setup 不需要修改代码即可识别（至少能透传/保存）
- 后端新增 provider、toolset、platform 后，setup 菜单自动更新
- 所有配置修改通过 `AppConfig` 保存，不丢失未知字段
- 汉化保持完整

---

## 9. 风险分析

| 风险 | 可能性 | 影响 | 缓解措施 |
|------|--------|------|----------|
| 工具系统 IDS 接口不稳定，导致 setup 重构返工 | 中 | 高 | 等工具改造完成后再做 setup 重构 |
| 汉化改动量大，测试期望值需要大量更新 | 高 | 中 | 汉化单独分支，集中更新测试 |
| 删除 `CurrentConfig` 导致配置字段丢失 | 中 | 高 | 先建立完整映射表，逐个字段验证保存/加载 |
| `PlatformRegistry` 在 CLI 中可用性受限 | 低 | 中 | 必要时在 `lingshu-gateway` IDS 中暴露查询接口 |
| 两个 feature 分支长期并行导致合并冲突 | 中 | 中 | 限制并行范围，汉化和死代码清理尽快合入 main |
| MCP 配置文件迁移导致兼容性问题 | 低 | 中 | 保留 `mcp.json` 和 `config.yaml` 的兼容读取，逐步迁移 |
| 技能系统与工具系统耦合过深，后续拆分困难 | 低 | 中 | 当前技能系统只使用 `ToolHandler` 框架接口，不直接依赖具体工具实现 |

---

## 10. 验收标准汇总

### 10.1 阶段一验收

- `ShelfPhase::BgOp` 已删除
- `DisplayState::ToolExec` 的 `#[allow(dead_code)]` 已移除
- `setup.rs` 中已删除废弃 provider
- `cargo clippy -p lingshu-cli -- -D warnings` 通过

### 10.2 阶段二验收

- 所有用户可见的英文提示改为中文
- `cargo test -p lingshu-cli` 通过
- 手动运行 `lingshu setup` 和 `lingshu gateway configure` 无明显英文残留

### 10.3 阶段三验收

- `lingshu-mcp` crate 创建完成且可用
- `lingshu-mcp::ids::client::McpClient` 接口稳定
- `lingshu-mcp::ids::host::McpHost` 接口稳定
- `lingshu-mcp::ids::config::McpServerConfig` 结构体稳定
- `lingshu-tools` IDS 接口稳定（`ToolHandler`/`ToolRegistry`/`ToolContext`）
- `AppConfig` 中 `mcp_servers` 字段稳定
- 技能系统暂时不拆，保留在 `lingshu-tools` 中

### 10.4 阶段四验收

- `setup.rs` 不再使用 `CurrentConfig`
- provider、toolset、platform 列表从 IDS 读取
- 新增 MCP server 配置向导
- 后端新增字段后 setup 不需要修改代码即可识别

---

## 11. 附录：当前硬编码清单

### 11.1 setup.rs 中的硬编码列表

```rust
// Provider 环境变量映射
const PROVIDER_ENV_MAP: &[(&str, &str, &str)] = &[
    ("GITHUB_TOKEN", "copilot", "GitHub Copilot..."),
    ("OPENAI_API_KEY", "openai", "OpenAI..."),
    ("ANTHROPIC_API_KEY", "anthropic", "Anthropic..."),
    ("GOOGLE_API_KEY", "gemini", "Google Gemini..."),
    ("XAI_API_KEY", "xai", "xAI..."),
    ...
];

// 本地 provider
const LOCAL_PROVIDERS: &[(&str, &str)] = &[
    ("ollama", "Ollama..."),
    ("lmstudio", "LMStudio..."),
];

// Setup 菜单
const SETUP_SECTIONS: &[(&str, &str)] = &[
    ("model", "Model & Provider"),
    ("tools", "Toolsets"),
    ("web", "Web Search & Extract"),
    ("gateway", "Messaging Platforms"),
    ("agent", "Agent Settings"),
];

// 工具集
let available = [
    "core", "web", "terminal", "memory", "skills", "browser", "voice",
];
```

### 11.2 gateway_catalog.rs 中的硬编码列表

```rust
const PLATFORMS: &[GatewayPlatformDef] = &[
    GatewayPlatformDef { id: "feishu", ... },
    GatewayPlatformDef { id: "wecom", ... },
    GatewayPlatformDef { id: "webhook", ... },
    GatewayPlatformDef { id: "email", ... },
    GatewayPlatformDef { id: "dingtalk", ... },
    GatewayPlatformDef { id: "homeassistant", ... },
    GatewayPlatformDef { id: "api_server", ... },
    GatewayPlatformDef { id: "weixin", ... },
];
```

---

## 12. 下一步行动

1. **立即创建分支**：
   - `feature/cli-setup-dead-code-cleanup`
   - `feature/cli-setup-chinese-text`

2. **由工具系统负责人评审**：
   - 本方案中"阶段三"的 IDS 接口边界
   - 确认 `McpServerConfig` 和工具来源抽象的最终形态

3. **阶段三完成后**：
   - 从 main 拉取 `feature/cli-setup-ids-driven`
   - 开始 IDS 驱动的 setup 重构

---

*本方案作为 Lingshu CLI Setup 与工具系统改造的协同基准，所有相关智能体应遵循此文档的分阶段策略和接口边界。*