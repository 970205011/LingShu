# 执行清单：工具系统 MCP 改造

> 版本：v1.0  
> 日期：2026-07-17  
> 依赖方案：[Setup 与工具系统改造协同方案.md](file:///home/zhou/edgecrab/Setup与工具系统改造协同方案.md)

---

## 核心原则

1. **框架和依赖分开**：`ToolHandler`/`ToolRegistry`/`ToolContext` 留在 `lingshu-tools`
2. **MCP 只做 Client 侧**：不做 Server 侧
3. **技能系统暂时不拆**：留在 `lingshu-tools`
4. **保持向后兼容**：配置文件格式不变

---

## 第 0 步：准备工作

### 0.1 创建分支

```bash
git checkout -b feature/tools-mcp-refactor
```

### 0.2 确认当前状态

```bash
cargo build --workspace
cargo test -p lingshu-tools
```

---

## 第 1 步：创建 `lingshu-mcp` crate

### 1.1 更新 workspace Cargo.toml

编辑 [Cargo.toml](file:///home/zhou/edgecrab/Cargo.toml)：

```toml
# 在 members 中添加
"crates/lingshu-mcp",

# 在 [workspace.dependencies] 中添加
lingshu-mcp = { path = "crates/lingshu-mcp", version = "0.10.0" }
```

### 1.2 创建 crate 目录和文件

```bash
mkdir -p crates/lingshu-mcp/src/ids crates/lingshu-mcp/src/app
```

### 1.3 创建 Cargo.toml

创建 [crates/lingshu-mcp/Cargo.toml](file:///home/zhou/edgecrab/crates/lingshu-mcp/Cargo.toml)：

```toml
[package]
name = "lingshu-mcp"
description = "MCP (Model Context Protocol) client / host for Lingshu"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true

[dependencies]
lingshu-types = { workspace = true }
lingshu-tools = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
serde_yml = { workspace = true }
tokio = { workspace = true }
tokio-util = { workspace = true }
async-trait = { workspace = true }
dashmap = { workspace = true }
reqwest = { workspace = true }
shellexpand = { workspace = true }
tracing = { workspace = true }
thiserror = { workspace = true }

[dev-dependencies]
tokio = { workspace = true }
tempfile = { workspace = true }
serial_test = "3"
```

### 1.4 创建 IDS 层文件

#### 1.4.1 `src/ids/mod.rs`

```rust
pub mod client;
pub mod host;
pub mod config;
pub mod registry;
pub mod protocol;

pub use client::*;
pub use host::*;
pub use config::*;
pub use registry::*;
pub use protocol::*;
```

#### 1.4.2 `src/ids/protocol.rs`

```rust
pub const MCP_PROTOCOL_VERSION: &str = "2024-11-05";
pub const RPC_METHOD_TOOLS_LIST: &str = "tools/list";
pub const RPC_METHOD_TOOLS_CALL: &str = "tools/call";
pub const RPC_METHOD_RESOURCES_LIST: &str = "resources/list";
pub const RPC_METHOD_RESOURCES_READ: &str = "resources/read";
pub const RPC_METHOD_PROMPTS_LIST: &str = "prompts/list";
pub const RPC_METHOD_PROMPTS_GET: &str = "prompts/get";
pub const RPC_METHOD_INITIALIZE: &str = "initialize";
pub const RPC_NOTIFICATION_INITIALIZED: &str = "notifications/initialized";
```

#### 1.4.3 `src/ids/client.rs`

```rust
use async_trait::async_trait;
use serde_json::Value;
use lingshu_types::ToolSchema;

#[async_trait]
pub trait McpClient: Send + Sync {
    async fn list_tools(&self) -> Result<Vec<ToolSchema>, McpError>;
    async fn call_tool(&self, name: &str, args: Value) -> Result<String, McpError>;
    async fn list_resources(&self) -> Result<Value, McpError>;
    async fn read_resource(&self, uri: &str) -> Result<String, McpError>;
    fn server_name(&self) -> &str;
}

#[derive(thiserror::Error, Debug)]
pub enum McpError {
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),
    #[error("RPC error: {0}")]
    RpcError(String),
    #[error("Tool not found: {0}")]
    ToolNotFound(String),
    #[error("Invalid arguments: {0}")]
    InvalidArgs(String),
    #[error("Execution failed: {0}")]
    ExecutionFailed(String),
    #[error("Timed out")]
    Timeout,
    #[error("Cancelled")]
    Cancelled,
    #[error("Unknown: {0}")]
    Unknown(String),
}
```

#### 1.4.4 `src/ids/host.rs`

```rust
use async_trait::async_trait;
use lingshu_tools::registry::ToolRegistry;

#[async_trait]
pub trait McpHost: Send + Sync {
    async fn connect(&self, server_name: &str) -> Result<(), McpError>;
    async fn get_client(&self, server_name: &str) -> Result<Box<dyn McpClient>, McpError>;
    async fn discover_and_register(&self, registry: &mut ToolRegistry) -> Result<(), McpError>;
    fn reload_connections(&self);
    fn list_servers(&self) -> Vec<McpServerStatus>;
}

pub struct McpServerStatus {
    pub name: String,
    pub connected: bool,
    pub transport: String,
    pub tool_count: usize,
}
```

#### 1.4.5 `src/ids/config.rs`

```rust
use std::collections::HashMap;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct McpServerConfig {
    pub name: String,
    pub enabled: bool,
    pub url: Option<String>,
    pub command: String,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
    pub env: HashMap<String, String>,
    pub headers: HashMap<String, String>,
    pub bearer_token: Option<String>,
    pub oauth: Option<McpOauthConfig>,
    pub timeout: Option<u64>,
    pub connect_timeout: Option<u64>,
    pub include_tools: Vec<String>,
    pub exclude_tools: Vec<String>,
    pub resources_enabled: bool,
    pub prompts_enabled: bool,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct McpOauthConfig {
    pub token_url: String,
    pub grant_type: Option<String>,
    pub client_id: Option<String>,
    pub client_secret: Option<String>,
    pub auth_method: Option<String>,
    pub device_authorization_url: Option<String>,
    pub authorization_url: Option<String>,
    pub redirect_url: Option<String>,
    pub use_pkce: Option<bool>,
    pub scopes: Vec<String>,
    pub audience: Option<String>,
    pub resource: Option<String>,
    pub refresh_token: Option<String>,
    pub authorization_params: HashMap<String, String>,
    pub extra_params: HashMap<String, String>,
}

impl McpServerConfig {
    pub fn from_core_config(name: &str, core_config: &lingshu_core::config::McpServerConfig) -> Self {
        Self {
            name: name.to_string(),
            enabled: core_config.enabled,
            url: core_config.url.clone(),
            command: core_config.command.clone(),
            args: core_config.args.clone(),
            cwd: core_config.cwd.clone(),
            env: core_config.env.clone(),
            headers: core_config.headers.clone(),
            bearer_token: core_config.bearer_token.clone(),
            oauth: core_config.oauth.as_ref().map(|o| McpOauthConfig {
                token_url: o.token_url.clone(),
                grant_type: o.grant_type.clone(),
                client_id: o.client_id.clone(),
                client_secret: o.client_secret.clone(),
                auth_method: o.auth_method.clone(),
                device_authorization_url: o.device_authorization_url.clone(),
                authorization_url: o.authorization_url.clone(),
                redirect_url: o.redirect_url.clone(),
                use_pkce: o.use_pkce,
                scopes: o.scopes.clone(),
                audience: o.audience.clone(),
                resource: o.resource.clone(),
                refresh_token: o.refresh_token.clone(),
                authorization_params: o.authorization_params.clone(),
                extra_params: o.extra_params.clone(),
            }),
            timeout: core_config.timeout,
            connect_timeout: core_config.connect_timeout,
            include_tools: core_config.tools.include.clone(),
            exclude_tools: core_config.tools.exclude.clone(),
            resources_enabled: core_config.tools.resources,
            prompts_enabled: core_config.tools.prompts,
        }
    }
}
```

#### 1.4.6 `src/ids/registry.rs`

```rust
use lingshu_tools::registry::ToolRegistry;

pub fn register_dynamic_tools(
    host: &dyn McpHost,
    registry: &mut ToolRegistry,
) -> Result<(), McpError> {
    // 实际实现放在 app/registry.rs
    Ok(())
}
```

### 1.5 创建 lib.rs

```rust
pub mod ids;
pub use ids::*;

pub mod app;
```

---

## 第 2 步：迁移 MCP 实现

将 [mcp_client.rs](file:///home/zhou/edgecrab/crates/lingshu-tools/src/tools/mcp_client.rs) 的实现逻辑迁移到 `lingshu-mcp/src/app/`：

### 2.1 创建 `src/app/client.rs`

迁移以下内容：
- `McpConnection` struct（stdio 连接）
- `HttpMcpConnection` struct（HTTP 连接）
- `McpConnectionKind` enum
- JSON-RPC 协议实现

### 2.2 创建 `src/app/host.rs`

迁移以下内容：
- 全局连接池（`MCP_CONNECTIONS`）
- `get_or_connect()` 函数
- `ensure_server_connected()` 函数

### 2.3 创建 `src/app/config.rs`

迁移以下内容：
- 配置解析（从 `config.yaml` 和 `mcp.json`）
- `load_mcp_config()`
- `configured_servers()`
- `parse_configured_server()`

### 2.4 创建 `src/app/registry.rs`

迁移以下内容：
- `discover_and_register_mcp_tools()`
- `McpDynamicTool` struct
- 工具过滤逻辑

### 2.5 创建 `src/app/auth.rs`

迁移以下内容：
- OAuth 相关逻辑
- token 存储（`read_mcp_token`, `write_mcp_token` 等）

---

## 第 3 步：更新 `lingshu-tools`

### 3.1 修改 `tools/mod.rs`

移除 `mcp_client`：

```rust
// 删除这一行
pub mod mcp_client;
```

### 3.2 修改 `lib.rs`

移除对 `tools::mcp_client` 的导出：

```rust
// 删除 mcp_client 相关的 pub use
```

### 3.3 验证

```bash
cargo build -p lingshu-tools
```

---

## 第 4 步：更新 `lingshu-core`

### 4.1 修改 Cargo.toml

```toml
[dependencies]
lingshu-mcp = { workspace = true }
```

### 4.2 修改 `lib.rs`

```rust
pub use lingshu_mcp::McpHost;
```

### 4.3 修改 `conversation.rs`

将 MCP 相关的引用从 `lingshu_tools` 改为 `lingshu_mcp`。

---

## 第 5 步：编译与测试

### 5.1 编译

```bash
cargo build --workspace
```

### 5.2 运行测试

```bash
cargo test -p lingshu-mcp
cargo test -p lingshu-tools
cargo test -p lingshu-core
```

---

## 第 6 步：验收

### 6.1 验收标准

1. ✅ `lingshu-mcp` crate 创建完成且可用
2. ✅ `lingshu-mcp::ids::client::McpClient` 接口稳定
3. ✅ `lingshu-mcp::ids::host::McpHost` 接口稳定
4. ✅ `lingshu-mcp::ids::config::McpServerConfig` 结构体稳定
5. ✅ `lingshu-tools` IDS 接口稳定（`ToolHandler`/`ToolRegistry`/`ToolContext`）
6. ✅ `AppConfig` 中 `mcp_servers` 字段稳定
7. ✅ 技能系统暂时不拆，保留在 `lingshu-tools` 中
8. ✅ `cargo build --workspace` 通过
9. ✅ `cargo test -p lingshu-tools` 通过
10. ✅ `cargo test -p lingshu-mcp` 通过

### 6.2 手动验证

```bash
# 验证 MCP 配置读取
cargo run -- lingshu mcp list

# 验证动态工具注册
cargo run -- lingshu --toolset mcp
```

---

## 风险提醒

1. **配置兼容性**：保留 `mcp.json` 和 `config.yaml` 的兼容读取
2. **IDS 接口稳定性**：阶段四（setup 重构）依赖本阶段的 IDS 接口，尽量一次到位
3. **技能系统耦合**：当前技能系统只使用 `ToolHandler` 框架接口，不直接依赖具体工具实现

---

## 完成后同步

完成后通知 CLI 改造智能体，阶段三已完成，可以开始阶段四（IDS 驱动的 setup 重构）。
