# 🦀 会话存储

> **为什么：** 对话历史、成本跟踪和跨过去会话的搜索都需要一个可靠、可查询的存储。EdgeCrab 使用 SurrealDB — 一个嵌入式 NoSQL 数据库，支持实时订阅、BM25 全文搜索和向量搜索，无需外部数据库进程。

**来源：** `crates/edgecrab-state/src/session_db_surreal.rs`, `crates/edgecrab-state/src/surreal_backend.rs`

---

## 架构概览

```
┌──────────────────────────────────────────────────────────────┐
│                      Agent / Gateway                          │
│   save_session()   get_messages()   list_sessions_rich()      │
└──────────────────────────┬───────────────────────────────────┘
                           │ SessionDb API
                           ▼
┌──────────────────────────────────────────────────────────────┐
│                      SessionDb                                │
│                                                               │
│  ┌─────────────┐   ┌──────────────┐   ┌───────────────────┐  │
│  │  sessions   │   │   messages   │──►│  BM25 Full-Text   │  │
│  │  table      │◄──│   table      │   │   Search Index    │  │
│  │             │   │              │   │                   │  │
│  └─────────────┘   └──────────────┘   └───────────────────┘  │
│                                                               │
│  SurrealDB WebSocket  •  自动命名空间/数据库创建  •  异步 API  │
└──────────────────────────────────────────────────────────────┘
                           │
                     ~/.edgecrab/surreal_data/ (RocksDB)
```

---

## SurrealDB 配置

EdgeCrab 使用 SurrealDB 的 WebSocket 协议进行连接：

| 设置 | 默认值 | 说明 |
|---|---|---|
| URL | `ws://localhost:8000` | WebSocket 连接地址 |
| 命名空间 | `ec` | 数据库命名空间 |
| 数据库 | `sessions` | 数据库名称 |
| 用户名 | `root` | 认证用户名 |
| 密码 | `root` | 认证密码 |
| 存储方案 | `rocksdb://~/.edgecrab/surreal_data` | RocksDB 持久化存储 |

**环境变量覆盖：**

| 环境变量 | 说明 |
|---|---|
| `SURREAL_URL` | WebSocket URL |
| `SURREAL_NAMESPACE` | 命名空间 |
| `SURREAL_DATABASE` | 数据库名称 |
| `SURREAL_USERNAME` | 用户名 |
| `SURREAL_PASSWORD` | 密码 |

**配置文件 (`config.yaml`)：**

```yaml
surreal:
  enabled: true
  url: "ws://localhost:8000"
  namespace: "ec"
  database: "sessions"
  username: "root"
  password: "root"
  auto_start: true
```

---

## 自动安装与启动

EdgeCrab 在首次运行时会自动处理 SurrealDB：

1. **检查可用性**：检查 `surreal` 命令是否在 PATH 中，或在 `~/.surrealdb/`、`~/.cargo/bin/` 等位置查找
2. **自动安装**：如果未找到，执行官方安装脚本 `curl -sSf https://install.surrealdb.com | sh`
3. **自动启动**：如果连接失败，自动启动 SurrealDB 服务器，数据目录指向 `~/.edgecrab/surreal_data`

---

## Schema：Sessions 表

| 列 | 类型 | 说明 |
|---|---|---|
| `id` | TEXT PK | UUID |
| `source` | TEXT | 平台：`cli`、`telegram`、`discord`... |
| `user_id` | TEXT | 平台特定的用户标识符 |
| `model` | TEXT | 用于该会话的模型 |
| `system_prompt` | TEXT | 会话开始时的完整系统提示 |
| `parent_id` | TEXT | 谱系 — 如果分支则父会话 ID |
| `root_id` | TEXT | 谱系 — 会话树的根 |
| `prompt_tokens` | INTEGER | 累积输入 token |
| `completion_tokens` | INTEGER | 累积输出 token |
| `estimated_cost_usd` | REAL | 运行成本估算 |
| `title` | TEXT | 自动生成或用户设置的标题 |
| `created_at` | TEXT | ISO8601 UTC |
| `updated_at` | TEXT | ISO8601 UTC |

---

## Schema：Messages 表

消息行以来自 `edgecrab-types` 的标准 `Message` 格式存储对话记录。每行是一个完整的序列化 `Message` — 角色、内容、可选的工具调用、可选的推理 — 因此重放会话只是简单的有序扫描。

SurrealDB 的 BM25 全文搜索通过查询实现，支持短语搜索和模糊匹配。

---

## 公共 API

```rust
// Persist a completed session with its messages
SessionDb::save_session(&self, session: &Session) -> Result<()>

// List all sessions, newest first
SessionDb::list_sessions(&self) -> Result<Vec<SessionSummary>>

// List sessions by the source platform
SessionDb::list_sessions_by_source(&self, source: &str) -> Result<Vec<SessionSummary>>

// List sessions with token and cost metadata
SessionDb::list_sessions_rich(&self) -> Result<Vec<RichSessionSummary>>

// Delete sessions older than the given age
SessionDb::prune_sessions(&self, older_than: Duration) -> Result<usize>

// Export a single session as newline-delimited JSON
SessionDb::export_session_jsonl(&self, id: &str) -> Result<String>

// Export all sessions as newline-delimited JSON
SessionDb::export_all_jsonl(&self) -> Result<String>

// Retrieve full message history for a session
SessionDb::get_messages(&self, session_id: &str) -> Result<Vec<Message>>
```

---

## 写入流程

```
Agent loop completes turn
        │
        ▼
serialize Message to JSON
        │
        ▼
INSERT INTO messages (SurrealDB SQL)
        │
        ▼
UPDATE sessions (tokens, cost, updated_at)
        │
        ▼
WebSocket commit — 异步确认
```

---

## 存储文件位置

| 上下文 | 路径 |
|---|---|
| 默认 | `~/.edgecrab/surreal_data/` |
| 自定义主目录 | `$LINGSHU_HOME/surreal_data/` |
| 配置文件 | `~/.edgecrab/profiles/<name>/surreal_data/` |

每个配置文件都有自己的隔离数据库 — `work` 配置文件的会话从不出现在 `personal` 配置文件的历史中。

---

## 由 SessionDb 支持的斜杠命令

| 命令 | 操作 |
|---|---|
| `/history` | `list_sessions_rich` |
| `/search <query>` | BM25 全文搜索 |
| `/export` | `export_session_jsonl` |
| `/prune` | `prune_sessions` |
| `/cost` | 从 `sessions` 读取 `estimated_cost_usd` |

---

## 数据库管理命令

新增的 `/db` 命令用于管理 SurrealDB：

| 命令 | 描述 |
|---|---|
| `/db status` | 检查 SurrealDB 是否运行 |
| `/db start` | 启动 SurrealDB 服务 |
| `/db stop` | 停止 SurrealDB 服务 |
| `/db install` | 安装 SurrealDB |

---

## systemd 服务（生产部署）

对于生产环境，可以使用 systemd 服务来管理 SurrealDB：

```bash
# 复制服务模板
cp docs/surreal/edgecrab-surrealdb.service ~/.config/systemd/user/

# 重载 systemd
systemctl --user daemon-reload

# 启用并启动服务
systemctl --user enable --now edgecrab-surrealdb@$USER
```

---

## 提示

- **BM25 搜索在大历史中很快 —** SurrealDB 的全文搜索使用倒排索引，`/search` 跨 10,000 条消息是亚毫秒级的。
- **数据目录与 EdgeCrab 在一起 —** SurrealDB 数据存储在 `~/.edgecrab/surreal_data/`，便于备份和迁移。
- **自动恢复 —** 程序启动时会自动连接或启动 SurrealDB，无需手动操作。

---

## 常见问题

**问：我需要单独安装和启动 SurrealDB 吗？**
答：不需要。EdgeCrab 会自动安装和启动 SurrealDB。您也可以使用 `/db` 命令手动管理。

**问：SurrealDB 数据存储在哪里？**
答：默认在 `~/.edgecrab/surreal_data/`，可以通过 `LINGSHU_HOME` 环境变量更改。

**问：如何从命令行搜索旧对话？**
答：`edgecrab /search "query"` — 由 BM25 支持，支持短语搜索和模糊匹配。

**问：可以使用远程 SurrealDB 服务器吗？**
答：可以。设置 `SURREAL_URL` 环境变量或在 `config.yaml` 中配置 `surreal.url`。

---

## 交叉引用

- 配置文件路径 → [`009_config_state/001_config_state.md`](001_config_state.md)
- 消息数据模型 → [`010_data_models/001_data_models.md`](../010_data_models/001_data_models.md)
- 并发模型 → [`002_architecture/003_concurrency_model.md`](../002_architecture/003_concurrency_model.md)
- 平台源值 → [`006_gateway/001_gateway_architecture.md`](../006_gateway/001_gateway_architecture.md)