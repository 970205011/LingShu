# edgecrab-state

> **为什么需要这个 crate？** 没有记忆的 Agent，在你关闭终端的那一刻就会忘记一切。`edgecrab-state` 为 EdgeCrab 提供了一个持久化、可搜索的大脑：SQLite WAL 用于会话存储，FTS5 用于在全部对话历史中即时全文检索，外加配置管理器、记忆存储和技能存储——全部封装在简洁的异步 API 之后。

[EdgeCrab](https://www.edgecrab.com) 的组成部分 —— Rust 超级 Agent。

---

## 内部结构

| 存储 | 用途 | 关键类型 |
|------|------|---------|
| `SessionDb` | 保存 / 恢复 / 搜索对话 | `Session`, `SessionMessage` |
| `ConfigManager` | 读写 `~/.edgecrab/config.yaml` | `AppConfig` |
| `MemoryStore` | 持久化 Agent 记忆（MEMORY.md） | `MemoryEntry` |
| `SkillStore` | 安装 / 列出 / 移除技能 | `Skill` |

## 添加到你的 crate

```toml
[dependencies]
edgecrab-state = { path = "../edgecrab-state" }
```

## 快速开始

```rust
use edgecrab_state::SessionDb;

// 打开（或创建）会话数据库
let db = SessionDb::open("~/.edgecrab/sessions.db").await?;

// 对话结束后保存会话
db.save_session(&session).await?;

// 通过 ID 恢复之前的会话
let messages = db.get_messages(&session_id).await?;

// 跨所有会话全文搜索（FTS5）
let hits = db.search_sessions("refactor the auth module").await?;
for hit in hits {
    println!("{} — {}", hit.session_id, hit.snippet);
}
```

## 存储布局

```
~/.edgecrab/
├── sessions.db        # SQLite WAL + FTS5（会话、消息）
├── config.yaml        # 用户配置（由 ConfigManager 管理）
├── memories/
│   ├── MEMORY.md      # Agent 的长期情景记忆
│   └── USER.md        # 用户画像事实
└── skills/            # 已安装的技能 markdown 文件
    └── my-skill.md
```

## 设计说明

- **WAL 模式** 在写入进行的同时保持读取不阻塞。
- **FTS5** 索引在每次 `save_session` 调用时自动更新——无需手动同步。
- **`~/.edgecrab/`** 路径可通过 `LINGSHU_HOME` 环境变量覆盖，便于多配置和测试。
- 所有异步函数均兼容 `tokio`。

---

> 完整文档、指南和发布说明 → [edgecrab.com](https://www.edgecrab.com)