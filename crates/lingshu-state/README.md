# lingshu-state

> **为什么需要这个 crate？** 没有记忆的 Agent，在你关闭终端的那一刻就会忘记一切。`lingshu-state` 为 Lingshu 提供了一个持久化、可搜索的大脑：用于在全部对话历史中即时全文检索，外加配置管理器、记忆存储和技能存储。

[Lingshu](https://docs.rs/lingshu-security) 的组成部分 —— Rust 超级 Agent。

---

## 内部结构

| 存储 | 用途 | 关键类型 |
|------|------|---------|
| `SessionDb` | 保存 / 恢复 / 搜索对话 | `Session`, `SessionMessage` |
| `ConfigManager` | 读写 `~/.lingshu/config.yaml` | `AppConfig` |
| `MemoryStore` | 持久化 Agent 记忆（MEMORY.md） | `MemoryEntry` |
| `SkillStore` | 安装 / 列出 / 移除技能 | `Skill` |

## 添加到你的 crate

```toml
[dependencies]
lingshu-state = { path = "../lingshu-state" }
```

## 存储布局

```
~/.lingshu/
├── sessions.db        # SQLite WAL + FTS5（会话、消息）
├── config.yaml        # 用户配置（由 ConfigManager 管理）
├── memories/
│   ├── MEMORY.md      # Agent 的长期情景记忆
│   └── USER.md        # 用户画像事实
└── skills/            # 已安装的技能 markdown 文件
    └── my-skill.md
```

---
