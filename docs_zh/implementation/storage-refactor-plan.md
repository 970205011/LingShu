# EdgeCrab 存储层重构实施计划

> **目标**: 将 `edgecrab-state` 从 SQLite + rusqlite 迁移到 SurrealDB
> **预计工期**: 4 周
> **最后更新**: 2025-07-11
> 
> **相关文档**: [完整架构文档](../architecture/complete_architecture.md) - 系统设计、组件关系

---

## 一、背景与动机

### 1.1 为什么重构？

| 问题 | 现状 | 影响 |
|------|------|------|
| 大数据性能差 | SQLite 单文件限制 | 会话增多后性能下降 |
| 无向量搜索 | 依赖 FTS5 关键词匹配 | 语义搜索能力弱 |
| 并发写入瓶颈 | WAL 模式仍有竞争 | 多进程场景下锁等待 |
| C++ 依赖重 | RocksDB (C++) | 部署复杂，二进制大 |

### 1.2 为什么选择 SurrealDB？

| 特性 | SurrealDB | SQLite | LanceDB + FAISS | Qdrant |
|------|-----------|---------|-----------------|--------|
| **向量搜索** | ✅ 原生 | ❌ | ✅ | ✅ |
| **关键词搜索** | ✅ BM25 | ✅ FTS5 | ⚠️ 需额外实现 | ✅ |
| **混合搜索** | ✅ 内置 | ❌ | ⚠️ 需组合 | ✅ |
| **元数据过滤** | ✅ 强大 | ✅ | ✅ | ✅ |
| **SQL 支持** | ✅ 完整 | ✅ | ❌ | ⚠️ |
| **事务** | ✅ ACID | ⚠️ | ⚠️ | ✅ |
| **分布式** | ✅ 原生 | ❌ | ⚠️ | ⚠️ |
| **部署复杂度** | 中 | 低 | 低 | 低 |

**核心优势**：
- 一个库搞定向量 + 关键词 + 混合搜索
- SQL 语法熟悉
- 事务支持，数据安全
- 未来可扩展（分布式）

---

## 二、实施路线图

### Week 1: SurrealDB 基础 CRUD

**目标**: 替换 SQLite 为 SurrealDB，实现基础读写功能

#### Day 1-2: 依赖替换

```toml
# crates/edgecrab-state/Cargo.toml

[dependencies]
surrealdb = { version = "0.11", features = ["json", "vector"] }
# 移除: rusqlite, serde_yml (如果不再使用)
```

**验证点**:
- [ ] `cargo build --workspace` 通过
- [ ] 无编译错误
- [ ] 单元测试仍通过（如果有）

#### Day 3-4: SessionDb 核心方法

```rust
// edgecrab-state/src/session_db.rs

impl SessionDb {
    /// 打开或创建数据库
    pub async fn open(path: &Path) -> Result<Self, AgentError>;
    
    /// 保存会话元数据
    pub async fn save_session(&self, session: &SessionRecord) -> Result<(), AgentError>;
    
    /// 获取会话列表
    pub async fn list_sessions(&self) -> Result<Vec<SessionSummary>, AgentError>;
    
    /// 删除会话
    pub async fn delete_session(&self, id: &str) -> Result<(), AgentError>;
}
```

**验证点**:
- [ ] 能正常打开/创建数据库
- [ ] 能保存和读取会话
- [ ] 会话列表正确返回

#### Day 5: 消息存储

```rust
impl SessionDb {
    /// 保存消息
    pub async fn save_message(&self, message: &MessageRecord) -> Result<(), AgentError>;
    
    /// 获取会话的所有消息
    pub async fn get_messages(&self, session_id: &str) -> Result<Vec<Message>, AgentError>;
    
    /// 替换所有消息
    pub async fn replace_messages(&self, session_id: &str, messages: Vec<Message>) -> Result<(), AgentError>;
}
```

**验证点**:
- [ ] 消息能正常保存和读取
- [ ] 批量替换正常工作
- [ ] 级联删除（会话删除时消息也删除）

---

### Week 2: 关键词搜索 (FTS)

**目标**: 实现 BM25 关键词搜索

#### Day 6-7: 关键词搜索实现

```rust
impl SessionDb {
    /// 关键词搜索（BM25）
    pub async fn search_by_keywords(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<SearchResult>, AgentError> {
        let query = format!(
            "SELECT * FROM messages \
             WHERE content CONTAINS $query \
             ORDER BY BM25($query, content) \
             LIMIT {}",
            limit
        );
        
        let rows = self.client.query(&query).await?;
        // ... 解析结果
    }
}
```

**验证点**:
- [ ] 搜索返回相关结果
- [ ] BM25 排序正确（最相关排前面）
- [ ] 空查询返回空结果
- [ ] 性能 < 100ms（1000 条消息）

#### Day 8: 集成测试

```bash
# 手动测试
edgecrab /search "authentication"
edgecrab /search "payment"
edgecrab /search ""  # 应该列出最近会话
```

---

### Week 3: 向量搜索

**目标**: 实现 ANN 向量搜索

#### Day 9-10: 向量搜索实现

```rust
impl SessionDb {
    /// 向量搜索（ANN）
    pub async fn search_by_vector(
        &self,
        query_vector: &[f32],
        limit: usize,
    ) -> Result<Vec<SearchResult>, AgentError> {
        let dim = query_vector.len();
        let query = format!(
            "SELECT * FROM messages \
             WHERE embedding <|{}|> $vec \
             ORDER BY distance($vec, embedding) \
             LIMIT {}",
            dim, limit
        );
        
        let rows = self.client.query(&query).await?;
        // ... 解析结果
    }
}
```

**验证点**:
- [ ] 语义相似度匹配准确
- [ ] 响应时间 < 200ms
- [ ] 与关键词搜索对比测试

#### Day 11: 混合搜索

```rust
impl SessionDb {
    /// 混合搜索（向量 + 关键词）
    pub async fn hybrid_search(
        &self,
        query_vector: &[f32],
        query_text: &str,
        limit: usize,
    ) -> Result<Vec<SearchResult>, AgentError> {
        let query = format!(
            "SELECT * FROM messages \
             WHERE embedding <|{}|> $vec AND content CONTAINS $text \
             ORDER BY (distance($vec, embedding) + BM25($text, content)) \
             LIMIT {}",
            query_vector.len(), limit
        );
        // ...
    }
}
```

**验证点**:
- [ ] 比单一搜索更准确
- [ ] 权重参数合理

---

### Week 4: 集成与优化

#### Day 12-13: Tool 集成

```rust
// edgecrab-tools/src/tools/session_search.rs

async fn execute(&self, args: serde_json::Value, ctx: &ToolContext) -> Result<String, ToolError> {
    let query = args.get("query").and_then(|q| q.as_str())?;
    
    // 尝试转向量
    let query_vec = match self.embedding_service.embed(query).await {
        Ok(vec) => Some(vec),
        Err(_) => None,  // 降级到关键词搜索
    };
    
    // 根据是否有向量选择搜索方式
    match query_vec {
        Some(vec) => self.db.search_by_vector(&vec, limit)?,
        None => self.db.search_by_keywords(query, limit)?,
    }
}
```

**验证点**:
- [ ] Tool 能正常调用
- [ ] 错误处理正确
- [ ] 用户看到友好的错误信息

#### Day 14: 错误处理与容错

```rust
impl SessionDb {
    /// 带容错的搜索
    pub async fn search_with_fallback(
        &self,
        query: &str,
    ) -> Result<Vec<SearchResult>, SearchError> {
        // Layer 1: 向量搜索
        if let Ok(results) = self.search_by_vector(&query_vec).await {
            return Ok(results);
        }
        
        // Layer 2: 关键词搜索
        if let Ok(results) = self.search_by_keywords(query, 10).await {
            return Ok(results);
        }
        
        // Layer 3: 返回错误
        Err(SearchError::NoResults)
    }
}
```

**验证点**:
- [ ] 向量服务失败时降级到关键词搜索
- [ ] 全部失败时返回明确错误
- [ ] 不无限重试

#### Day 15: 最终测试与文档

- [ ] 端到端测试
- [ ] 性能基准测试
- [ ] 更新用户文档
- [ ] 编写迁移指南

---

## 三、存储层设计：SurrealDB

### 3.1 SurrealDB 架构

```
┌─────────────────────────────────────────────────────────────┐
│                    EdgeCrab State                           │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  edgecrab-state/                                           │
│  ├─ SessionDb (抽象接口)                                    │
│  │   ├─ save_message()                                    │
│  │   ├─ get_messages()                                    │
│  │   ├─ search() (向量搜索)                                │
│  │   ├─ search_by_keywords() (关键词搜索)                  │
│  │   └─ hybrid_search() (混合搜索)                        │
│  │                                                         │
│  └─ impl SessionDb for SurrealDB                            │
│      ├─ surrealdb crate                                   │
│      └─ 向量 + 关键词 + 混合搜索                            │
│                                                             │
└─────────────────────────────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────────┐
│                  SurrealDB Server (WebSocket)               │
│                                                             │
│  端口: 8000 (SQL), 9000 (RPC)                              │
│  数据库: ec/memory                                          │
│                                                             │
│  表结构:                                                     │
│  ├─ sessions (会话元数据)                                   │
│  │   id, source, user_id, model, title, started_at, ...    │
│  │                                                         │
│  ├─ messages (消息内容 + 向量)                              │
│  │   id, session_id, role, content, timestamp, embedding   │
│  │                                                         │
│  └─ indexes                                                 │
│      ├─ idx_messages_session (按 session_id 过滤)          │
│      └─ idx_messages_content (全文搜索)                     │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

### 3.2 SurrealDB Schema

```sql
-- edgecrab-state/src/schema.rs

CREATE TABLE IF NOT EXISTS sessions (
    id STRING PRIMARY KEY,
    source STRING,           -- cli, telegram, discord, ...
    user_id STRING,
    model STRING,
    title STRING,
    started_at FLOAT,
    ended_at FLOAT,
    message_count INT,
    input_tokens INT,
    output_tokens INT,
    estimated_cost_usd FLOAT
);

CREATE TABLE IF NOT EXISTS messages (
    id STRING PRIMARY KEY,
    session_id STRING REFERENCES sessions(id),
    role STRING,             -- user, assistant, tool
    content STRING,
    timestamp FLOAT,
    embedding VECTOR <768>   -- 768维向量
);

-- 索引
CREATE INDEX IF NOT EXISTS idx_messages_session ON messages(session_id);
CREATE INDEX IF NOT EXISTS idx_messages_content ON messages(content);
CREATE INDEX IF NOT EXISTS idx_messages_embedding ON messages(embedding);
```

### 3.3 SessionDb 实现

```rust
// edgecrab-state/src/session_db.rs

use surrealdb::{Client, Session, Row};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub session_id: String,
    pub content: String,
    pub score: f64,
}

pub struct SessionDb {
    client: Client,
}

impl SessionDb {
    /// 打开或创建数据库
    pub async fn open(path: &Path) -> Result<Self, crate::AgentError> {
        let url = format!("file://{}", path.display());
        let client = Client::local(&url).await?;
        Ok(Self { client })
    }

    /// 保存会话
    pub async fn save_session(&self, session: &SessionRecord) -> Result<(), crate::AgentError> {
        let mut session_obj = serde_json::json!({
            "id": session.id,
            "source": session.source,
            "user_id": session.user_id,
            "model": session.model,
            "title": session.title,
            "started_at": session.started_at,
            "message_count": session.message_count,
            "estimated_cost_usd": session.estimated_cost_usd,
        });

        self.client
            .execute(
                "INSERT INTO sessions VALUES ?",
                vec![&session_obj],
            )
            .await?;
        Ok(())
    }

    /// 保存消息（含向量）
    pub async fn save_message(
        &self,
        message: &MessageRecord,
    ) -> Result<(), crate::AgentError> {
        let mut msg_obj = serde_json::json!({
            "id": message.id,
            "session_id": message.session_id,
            "role": message.role,
            "content": message.content,
            "timestamp": message.timestamp,
            "embedding": message.embedding,
        });

        self.client
            .execute(
                "INSERT INTO messages VALUES ?",
                vec![&msg_obj],
            )
            .await?;
        Ok(())
    }

    /// 向量搜索（核心功能）
    pub async fn search(
        &self,
        query_vector: &[f32],
        limit: usize,
    ) -> Result<Vec<SearchResult>, crate::AgentError> {
        // SurrealDB 向量搜索语法
        let query = format!(
            "SELECT * FROM messages \
             WHERE embedding <|{}|> $vec \
             ORDER BY distance($vec, embedding) \
             LIMIT {}",
            query_vector.len(),
            limit
        );

        let rows = self.client.query(&query).await?;

        let mut results = Vec::new();
        for row in rows {
            let content = row.value("content")?.as_str()?.to_string();
            let score = row.value("distance")?.as_f64()?;

            results.push(SearchResult {
                session_id: row.value("session_id")?.as_str()?.to_string(),
                content,
                score,
            });
        }
        Ok(results)
    }

    /// 关键词搜索（FTS）
    pub async fn search_by_keywords(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<SearchResult>, crate::AgentError> {
        let query = format!(
            "SELECT * FROM messages \
             WHERE content CONTAINS $query \
             ORDER BY BM25($query, content) \
             LIMIT {}",
            limit
        );

        let rows = self.client.query(&query).await?;

        let mut results = Vec::new();
        for row in rows {
            let content = row.value("content")?.as_str()?.to_string();
            let score = row.value("bm25_score")?.as_f64()?;

            results.push(SearchResult {
                session_id: row.value("session_id")?.as_str()?.to_string(),
                content,
                score,
            });
        }
        Ok(results)
    }

    /// 混合搜索（向量 + 关键词）
    pub async fn hybrid_search(
        &self,
        query_vector: &[f32],
        query_text: &str,
        limit: usize,
    ) -> Result<Vec<SearchResult>, crate::AgentError> {
        // SurrealDB 支持混合搜索
        let query = format!(
            "SELECT * FROM messages \
             WHERE embedding <|{}|> $vec AND content CONTAINS $text \
             ORDER BY (distance($vec, embedding) + BM25($text, content)) \
             LIMIT {}",
            query_vector.len(),
            limit
        );

        let rows = self.client.query(&query).await?;

        let mut results = Vec::new();
        for row in rows {
            let content = row.value("content")?.as_str()?.to_string();
            let score = row.value("total_score")?.as_f64()?;

            results.push(SearchResult {
                session_id: row.value("session_id")?.as_str()?.to_string(),
                content,
                score,
            });
        }
        Ok(results)
    }
}
```

### 3.4 Cargo.toml 依赖

```toml
# crates/edgecrab-state/Cargo.toml

[dependencies]
surrealdb = { version = "0.11", features = ["json", "vector"] }
serde = { workspace = true }
serde_json = { workspace = true }
tokio = { workspace = true }
tracing = { workspace = true }
chrono = { workspace = true }
uuid = { workspace = true }
dirs = { workspace = true }
```

---

## 四、核心调用链路

### 4.1 CLI 启动流程

```
用户输入: edgecrab [options]
    │
    ▼
┌─────────────────────────────────────────┐
│  edgecrab-cli/src/main.rs              │
│                                          │
│  fn main() {                            │
│      // 1. 解析参数                      │
│      let args = parse_args();          │
│      // 2. 加载配置                      │
│      let config = load_config(&args);  │
│      // 3. 初始化 TUI                   │
│      let app = init_tui(&config);      │
│      // 4. 运行事件循环                 │
│      app.run();                        │
│  }                                      │
└─────────────────────────────────────────┘
```

### 4.2 Tool 调用链路

```
用户请求: /search "如何配置认证"
    │
    ▼
┌─────────────────────────────────────────┐
│  edgecrab-cli/src/commands.rs          │
│                                          │
│  search_command(query: &str, limit: usize) { │
│      // 委托给 tool handler               │
│      tool_handler.execute(args)?        │
│  }                                      │
└─────────────────────────────────────────┘
    │
    ▼
┌─────────────────────────────────────────┐
│  edgecrab-tools/src/tools/session_search.rs │
│                                          │
│  async fn execute(&self, args, ctx) {    │
│      // 1. 获取查询文本                     │
│      let query = args.query;              │
│      // 2. 转向量 (带重试限制和错误处理)       │
│      let query_vec = match try_embed_with_retry(query).await { │
│          Ok(Some(vec)) => Some(vec),       │
│          Ok(None) => None,                 │
│          Err(e) => return Err(format!("搜索失败: {}", e.user_message())),│
│      };                                   │
│      // 3. 根据结果选择搜索方式             │
│      match query_vec {                            │
│          Some(vec) => search_with_vectors(),  │
│          None => search_with_fts5(),         │
│      }                                      │
│  }                                        │
└─────────────────────────────────────────┘
```

### 4.3 Agent 对话流程

```
用户发送消息
    │
    ▼
┌─────────────────────────────────────────┐
│  edgecrab-core/src/agent.rs             │
│                                          │
│  impl Agent {                             │
│      pub async fn chat(&self, msg: &str) -> ConversationResult { │
│          // 1. 构建消息列表                   │
│          let messages = vec![             │
│              Message::user(msg),          │
│              ...history,                  │
│          ];                              │
│          // 2. 检查迭代预算                   │
│          if self.iteration_budget.is_exhausted() { │
│              return Err(Error::BudgetExhausted);│
│          }                                   │
│          // 3. 压缩上下文 (如果需要)            │
│          if needs_compression(messages) {  │
│              messages = compress(&messages)?;│
│          }                                  │
│          // 4. 调用 LLM                      │
│          let response = self.provider.chat( │
│              model, messages, tools).await?;│
│          // 5. 处理工具调用                   │
│          for call in response.tool_calls { │
│              let result = self.tools.dispatch(│
│                  call.name, call.args).await?;│
│              messages.push(result);        │
│          }                                  │
│          // 6. 保存会话                      │
│          self.save_session(&response)?;   │
│          return Ok(response);             │
│      }                                      │
│  }                                        │
└─────────────────────────────────────────┘
```

---

## 五、数据流向图

### 5.1 会话持久化流程

```
Agent Loop Iteration
    │
    ▼
┌─────────────────────────────────────────┐
│  conversation.rs                        │
│                                          │
│  messages.push(user_message)            │
│  responses = provider.chat(...)        │
│  if has_tool_calls:                    │
│      results = tool_handler.execute()   │
│      messages.push(tool_result)        │
│  messages.push(assistant_response)     │
│                                          │
│  save_session()                         │
└─────────────────────────────────────────┘
    │
    ▼
┌─────────────────────────────────────────┐
│  edgecrab-state/src/session_db.rs       │
│                                          │
│  save_session(&self, session: &Session) {│
│      self.client.execute("INSERT INTO    │
│          sessions VALUES ?", vec![&obj])?;│
│  }                                        │
│                                          │
│  save_message(&self, message: &Message) {│
│      self.client.execute("INSERT INTO    │
│          messages VALUES ?", vec![&obj])?;│
│  }                                        │
└─────────────────────────────────────────┘
    │
    ▼
SurrealDB Server
├── sessions (表)
│   ├── id, source, model, title, ...
├── messages (表)
│   ├── id, session_id, role, content, ...
│   └── embedding (VECTOR <768>)
└── indexes
    ├── idx_messages_session
    └── idx_messages_content
```

### 5.2 搜索流程（带容错和错误处理）

```
用户输入: /search "如何配置认证"
    │
    ▼
┌─────────────────────────────────────────┐
│  session_search tool                     │
│                                          │
│  async fn execute(&self, args, ctx) {    │
│      // 1. 获取查询文本                     │
│      let query = args.query;              │
│      if query.trim().is_empty() {         │
│          return list_recent_sessions();   │
│      }                                    │
│      // 2. 尝试转向量 (带重试限制)           │
│      let query_vec = match try_embed_with_retry(query).await { │
│          Ok(Some(vec)) => Some(vec),       │
│          Ok(None) => None,                 │
│          Err(e) => {                        │
│              tracing::error!("Search failed: {}", e);│
│              return format_error("搜索失败: {}", e);│
│          }                                  │
│      };                                   │
│      // 3. 根据结果选择搜索方式             │
│      match query_vec {                            │
│          Some(vec) => search_with_vectors(),  │
│          None => search_with_fts5(),         │
│      }                                      │
│  }                                        │
└─────────────────────────────────────────┘
    │
    ▼
┌─────────────────────────────────────────┐
│  try_embed_with_retry() 辅助函数        │
│                                          │
│  const MAX_RETRIES: usize = 3;          │
│                                          │
│  fn try_embed_with_retry(text: &str)    │
│      -> Result<Option<Vec<f32>>, SearchError> {    │
│          for attempt in 0..MAX_RETRIES {   │
│              // Layer 1: 本地模型               │
│              if let Ok(vec) = local_provider.embed(text).await { │
│                  return Ok(Some(vec));      │
│              }                               │
│              // Layer 2: 云端 API              │
│              if let Ok(vec) = cloud_provider.embed(text).await { │
│                  return Ok(Some(vec));      │
│              }                               │
│              // 最后一次尝试仍失败                        │
│              if attempt == MAX_RETRIES - 1 { │
│                  return Err(SearchError::NoProviderAvailable);│
│              }                               │
│              // 等待后重试                       │
│              tokio::time::sleep(Duration::from_millis(100 * (attempt + 1))).await;│
│          }                                      │
│  }                                        │
└─────────────────────────────────────────┘
    │
    ├─→ 转向量成功 (最多重试3次)
    │
    ▼
┌─────────────────────────────────────────┐
│  SurrealDB 向量搜索                      │
│                                          │
│  SELECT * FROM messages                │
│  WHERE embedding <|768|> $vec          │
│  ORDER BY distance($vec, embedding)     │
│  → 返回 Top-K 相似度结果                  │
└─────────────────────────────────────────┘
    │
    └─→ 转向量失败 (或成功但后续失败)
    │
    ▼
┌─────────────────────────────────────────┐
│  SurrealDB 关键词搜索                    │
│                                          │
│  SELECT * FROM messages                │
│  WHERE content CONTAINS $query          │
│  ORDER BY BM25($query, content)         │
│  → 返回 BM25 排序结果                    │
└─────────────────────────────────────────┘
    │
    └─→ FTS5 也失败 (极罕见)
    │
    ▼
┌─────────────────────────────────────────┐
│  返回错误给 Agent                         │
│                                          │
│  return ToolError::Other(format!(        │
│      "搜索失败: {}\n\n建议: 检查网络连接或配置嵌入服务。\n\n" │
│      + "错误详情: {}",                      │
│      e.user_message(),                     │
│      e.to_string()                         │
│  ))                                        │
│                                          │
│  → Agent 收到错误后不会无限重试           │
│  → 将错误信息展示给用户                    │
└─────────────────────────────────────────┘
```

---

## 六、容错机制详解

### 6.1 三层容错策略

```
┌─────────────────────────────────────────────────────────────┐
│                    EmbeddingService 容错机制                  │
└─────────────────────────────────────────────────────────────┘

Layer 1: 本地模型优先
    │
    ▼
LocalProvider (nomic-embed-text)
    │
    ├─ 成功 → 返回向量 → 使用 SurrealDB 向量搜索
    │
    └─ 失败 → 进入 Layer 2

Layer 2: 云端 API 备选
    │
    ▼
CloudProvider (OpenAI/Azure)
    │
    ├─ 成功 → 返回向量 → 使用 SurrealDB 向量搜索
    │
    └─ 失败 → 进入 Layer 3

Layer 3: 完全降级到关键词搜索
    │
    ▼
SurrealDB BM25 关键词搜索
    │
    ├─ 成功 → 返回 BM25 排序结果
    │
    └─ 失败 → 返回空结果 + 错误日志
```

### 6.2 重试机制

```
┌─────────────────────────────────────────────────────────────┐
│                    重试策略                                  │
└─────────────────────────────────────────────────────────────┘

每次搜索尝试转向量时:
    │
    ├─ 第 1 次尝试 (attempt = 0)
    │   └─ 立即执行，无延迟
    │
    ├─ 第 2 次尝试 (attempt = 1)
    │   └─ 等待 100ms 后重试
    │
    └─ 第 3 次尝试 (attempt = 2)
        └─ 等待 200ms 后重试 (最后一次)
            │
            └─ 如果仍失败，返回错误，不再重试
```

### 6.3 错误传播路径

```
EmbeddingService.embed() 失败
    │
    ▼
返回 SearchError (包含 user_message 和 developer_message)
    │
    ▼
Tool 层捕获错误并格式化为 ToolError::Other
    │
    ▼
返回给 Agent
    │
    ▼
Agent 决定如何处理错误:
    ├─ 显示给用户
    ├─ 记录到日志
    └─ 继续执行其他操作 (不阻塞)
```

---

## 七、SurrealDB 部署模式

### 7.1 两种部署模式对比

| 特性 | 嵌入式模式 | 独立进程模式 |
|------|-----------|-------------|
| **EdgeCrab 编译** | 需要编译 RocksDB C++（10-20分钟） | 只编译 reqwest（几秒） |
| **二进制体积** | +30MB | 几乎不增加 |
| **依赖管理** | 数据库编译进 EdgeCrab | 数据库独立安装 |
| **资源隔离** | AffinityPool bug 影响 EdgeCrab 进程 | 隔离在 SurrealDB 进程 |
| **启动方式** | 直接运行 EdgeCrab | 需要先启动 SurrealDB |
| **网络开销** | 零（内存共享） | 本地回环 <1ms |
| **升级维护** | 需要重新编译 EdgeCrab | 可独立升级 |

### 7.2 推荐模式：独立进程 + 自动管理

**设计目标**：用户体验接近嵌入式，但保持架构隔离。

#### 目录结构

```
# 二进制文件（和 EdgeCrab 放一起或系统 PATH）
/usr/local/bin/edgecrab
/usr/local/bin/surreal          # SurrealDB 官方二进制（首次运行时自动下载）

# 数据目录（用户工作目录，可配置）
~/.edgecrab/
├── config.yaml                  # EdgeCrab 配置
├── sessions.db                  # SQLite（保留，用于 Kanban 等）
├── surreal_data/                # SurrealDB 数据库文件
├── memories/                    # Agent 记忆
└── skills/                      # 技能库
```

#### 自动管理流程

```rust
// EdgeCrab 启动时的 SurrealDB 管理逻辑

fn ensure_surrealdb_running() -> Result<SurrealClient> {
    const SURREAL_PORT: u16 = 8000;
    const SURREAL_BINARY_URL: &str = "https://github.com/surrealdb/surrealdb/releases/latest/download/surreal-linux-x86_64.tar.gz";
    
    // Step 1: 检查 SurrealDB 是否已运行
    if check_health(SURREAL_PORT).is_ok() {
        return connect(SURREAL_PORT);  // 已运行，直接连接
    }
    
    // Step 2: 检查二进制是否存在
    let surreal_bin = get_surreal_binary_path();  // ~/.edgecrab/bin/surreal 或 EdgeCrab 同目录
    if !surreal_bin.exists() {
        download_surrealdb(SURREAL_BINARY_URL, &surreal_bin)?;
    }
    
    // Step 3: 启动 SurrealDB 进程
    let data_dir = get_data_dir().join("surreal_data");
    Command::new(&surreal_bin)
        .args([
            "start",
            "--user", "root",
            "--pass", "root",
            "--bind", &format!("0.0.0.0:{}", SURREAL_PORT),
            &format!("file://{}", data_dir.display()),
        ])
        .spawn()
        .context("启动 SurrealDB 失败")?;
    
    // Step 4: 等待就绪（最多 30 秒）
    for _ in 0..30 {
        if check_health(SURREAL_PORT).is_ok() {
            return connect(SURREAL_PORT);
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    
    Err(anyhow!("SurrealDB 启动超时"))
}
```

#### 用户体验

```bash
# 首次运行
$ ./edgecrab
[SurrealDB] 首次运行，正在下载... (~50MB)
[SurrealDB] 下载完成，启动中...
[SurrealDB] 就绪 ✓ (localhost:8000)
[EdgeCrab] 欢迎使用！

# 后续运行（二进制已缓存）
$ ./edgecrab
[SurrealDB] 检测到已有进程运行 ✓
[EdgeCrab] 欢迎使用！

# 或 SurrealDB 未运行
$ ./edgecrab
[SurrealDB] 启动中...
[SurrealDB] 就绪 ✓
[EdgeCrab] 欢迎使用！
```

### 7.3 Cargo.toml 配置

#### 嵌入式模式（当前）

```toml
[workspace.dependencies]
surrealdb = { version = "3.2", default-features = false, features = ["kv-mem", "kv-rocksdb"] }
```

#### 独立进程模式（推荐）

```toml
[workspace.dependencies]
# 方案 A：使用官方客户端（仍有一定体积）
surrealdb = { version = "3", default-features = false, features = ["protocol-http"] }

# 方案 B：直接用 reqwest（最轻量）
# 不需要 surrealdb crate，直接用已有的 reqwest
```

### 7.4 HTTP API 调用示例

```rust
use reqwest::Client;

pub struct SurrealClient {
    client: Client,
    base_url: String,
    auth_header: String,
}

impl SurrealClient {
    pub async fn query(&self, sql: &str) -> Result<Vec<Value>> {
        let response = self.client
            .post(&format!("{}/sql", self.base_url))
            .header("Authorization", &self.auth_header)  // Basic cm9vdDpyb290
            .header("NS", "ec")
            .header("DB", "sessions")
            .header("Accept", "application/json")
            .body(sql.to_string())
            .send()
            .await?
            .json::<SurrealResponse>()
            .await?;
        
        Ok(response.result)
    }
}
```

### 7.5 部署建议

| 场景 | 推荐模式 | 原因 |
|------|---------|------|
| **开发/测试** | 独立进程 | 编译快，调试方便 |
| **N100 边缘设备** | 独立进程 + Docker 限制 2 核 | 隔离 AffinityPool bug |
| **单机生产** | 独立进程 | 维护简单 |
| **容器化部署** | 独立容器 | 微服务架构 |

---

## 八、已知问题与解决方案

### 7.1 SurrealDB CPU Bug（临时规避）

**问题描述**：
- SurrealDB 3.x 存在已知 bug (issue #6979)
- 空闲时 AffinityPool 线程空转导致 100%+ CPU
- 所有后端都受影响

**临时规避方案**：

```bash
# 方案 A：限制核心数
sudo mkdir -p /sys/fs/cgroup/edgecrab
echo "2" > /sys/fs/cgroup/edgecrab/cpu.cfs_quota_us
echo "1" > /sys/fs/cgroup/edgecrab/cpu.cfs_period_us

# 启动 EdgeCrab
edgecrab &

# 杀死后清理
kill %1
rmdir /sys/fs/cgroup/edgecrab
```

```bash
# 方案 B：Docker 隔离
docker run -d \
  --cpus=2 \
  -p 8000:8000 \
  -v $(pwd)/state:/data \
  surrealdb/surrealdb:latest serve --port 8000
```

**长期方案**：
- 等待官方修复（3.x 仍在活跃迭代）
- 或升级到修复了 bug 的版本

---

## 八、关键组件职责

| Component | 职责 | 位置 |
|-----------|------|------|
| **edgecrab-types** | 共享类型定义 | crates/edgecrab-types |
| **edgecrab-security** | 安全检查、注入扫描、命令审批 | crates/edgecrab-security |
| **edgecrab-tools** | 工具注册、50+ 工具实现 | crates/edgecrab-tools |
| **edgecrab-state** | SurrealDB 会话存储 | crates/edgecrab-state |
| **edgecrab-core** | Agent 循环、对话管理、模型路由 | crates/edgecrab-core |
| **edgecrab-embedding** | 文本转向量服务 | **新增 crate** |
| **edgecrab-cli** | TUI 界面、斜杠命令 | crates/edgecrab-cli |
| **edgecrab-gateway** | 多平台消息网关 | crates/edgecrab-gateway |
| **edgecrab-proxy** | OpenAI 兼容 API 代理 | crates/edgecrab-proxy |
| **edgecrab-acp** | VS Code IDE 集成 | crates/edgecrab-acp |
| **edgecrab-lsp** | 语言服务器协议支持 | crates/edgecrab-lsp |
| **edgecrab-migrate** | Hermes/OpenClaw 迁移 | crates/edgecrab-migrate |
| **edgecrab-cron** | 定时任务调度 | crates/edgecrab-cron |
| **edgecrab-plugins** | 插件系统 (WASM/Lua) | crates/edgecrab-plugins |
| **edgequake-llm** | LLM 抽象层 | workspace dependency |

---

## 九、总结

### 9.1 当前架构特点

1. **严格的 DAG 依赖** — 无循环依赖
2. **单一职责** — 每个 crate 职责明确
3. **分层清晰** — types → security → tools → state → core → edges
4. **可扩展** — 通过添加新 crate 或扩展现有 crate

### 9.2 存储层选型对比

| 方案 | 优点 | 缺点 | 推荐场景 |
|------|------|------|----------|
| **SurrealDB** | 向量+关键词+混合搜索，一个库全搞定 | 相对年轻 | **推荐：生产环境** |
| SQLite | 简单轻量 | 大数据性能差 | 开发测试 |
| LanceDB + FAISS | 列式存储，性能好 | 需要维护两套 | 超大规模 |
| Qdrant | 混合搜索成熟 | Rust 生态较小 | 快速原型 |

### 9.3 容错保证

| 场景 | 处理方式 | 功能损失 |
|------|----------|----------|
| 本地模型可用 | 使用本地模型 | 无 |
| 本地模型失败 | 切换到云端 API | 无 |
| 云端 API 失败 | 降级到 SurrealDB BM25 | 无 |
| 网络完全断开 | 继续使用 BM25 | 无 |
| 所有都失败 | 返回错误码 | 无（仅日志） |
| Agent 反复调用 | 每次返回相同错误 | 无（不无限循环） |

---

## 十、验收标准

### 10.1 功能验收

| 功能 | 验收标准 |
|------|----------|
| 会话 CRUD | 能正常创建、读取、更新、删除会话 |
| 消息存储 | 能保存和检索消息及向量 |
| 关键词搜索 | BM25 排序正确，响应 < 100ms |
| 向量搜索 | 语义匹配准确，响应 < 200ms |
| 混合搜索 | 比单一搜索更准确 |
| 错误处理 | 所有失败情况都有明确错误信息 |

### 10.2 性能验收

| 操作 | 目标 | 实际 |
|------|------|------|
| 保存会话 | < 10ms | ? |
| 保存消息 | < 50ms | ? |
| 关键词搜索 | < 100ms | ? |
| 向量搜索 | < 200ms | ? |
| 混合搜索 | < 200ms | ? |

---

## 十一、风险与缓解

| 风险 | 影响 | 缓解措施 |
|------|------|----------|
| SurrealDB CPU bug | 高 CPU 占用 | 限制核心数或升级版本 |
| 向量搜索性能差 | 用户体验差 | 优化索引，考虑缓存 |
| 数据迁移失败 | 用户数据丢失 | 备份 + 分阶段迁移 |
| API 变更 | 代码需要重写 | 关注版本变更日志 |

---

## 十二、后续工作

### 12.1 短期目标（1-3 月）

**存储层重构完成**：
- [x] SurrealDB 基础 CRUD
- [ ] 关键词搜索 FTS
- [ ] 向量搜索 ANN
- [ ] 混合搜索集成
- [ ] Tool 集成与容错机制

**性能优化**：
- 索引优化（向量索引、全文索引）
- 查询缓存策略
- 批量操作支持

### 12.2 中期目标

**迁移备份工具**：
- 智能识别可迁移备份内容（配置、记忆、技能）
- 自动注册到 EdgeCrab 目录结构
- 增量同步机制

**分布式支持**：
- SurrealDB 集群部署
- 多节点负载均衡
- 数据分片策略

**多租户支持**：
- 租户隔离（数据库级别或Schema级别）
- 资源配额管理
- 计费与统计

### 12.3 长期目标

**AI 能力增强**：
- LiteLLM 集成（统一 LLM 接口）
- LiteParse 集成（文档解析与结构化）
- 知识图谱构建
- 智能摘要与问答

**可视化分析**：
- 会话分析面板
- 使用统计仪表盘
- 成本追踪与优化建议

**插件系统扩展**：
- WASM 插件运行时
- Lua 脚本支持
- 第三方插件市场

**其他数据源直接接入**：
- 目前选择的是websocket协议,未来可以让其他程序直接接入EdgeCrab的数据库.edgecrab就可以直接知道其他程序的数据，例如程序化执行的工具调用结果。天气、新闻等。

### 12.4 技术演进方向

| 方向 | 描述 | 预期收益 |
|------|------|----------|
| **向量数据库演进** | 从 SurrealDB 迁移到专用向量数据库（如 Qdrant、Milvus） | 更好的性能和功能 |
| **流式处理** | 实时消息处理与分析 | 低延迟洞察 |
| **联邦学习** | 多租户模型训练 | 隐私保护 + 模型提升 |
| **边缘计算** | 本地部署与离线模式 | 数据主权 + 低延迟 |

---

## 十三、参考资料

- [SurrealDB 官方文档](https://docs.surrealdb.com/)
- [SurrealDB crate 文档](https://docs.rs/surrealdb/)
- [SurrealDB 架构设计](https://code.organicdesign.nz/organicdesign/4qx-holarchy/src/commit/72062df8a31809e701a69b4571e9d6b1c30cd981/OpenClaw/doc/surreal.md)
- [本项目架构文档](../architecture/complete_architecture.md)
