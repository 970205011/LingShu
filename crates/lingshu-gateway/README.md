# lingshu-gateway（灵枢网关）

> **为什么需要这个 crate？** 你的代理不应该只活在终端标签页里。`lingshu-gateway` 将 Lingshu 连接到消息平台——让你随时随地、在任何设备上都能触达它（它也能触达你），无需打开笔记本电脑。

[Lingshu](https://docs.rs/lingshu-security) 的组成部分——Rust 超级代理。

---

## 支持的平台

| 平台 | Crate 特性 | 必需的环境变量 |
|----------|--------------|-------------------|
| 钉钉 | `dingtalk` | `DINGTALK_APP_KEY`, `DINGTALK_APP_SECRET` |
| 邮件 | `email` | `EMAIL_PROVIDER`, `EMAIL_FROM`, 服务商 SMTP / API 凭证 |
| Home Assistant | `homeassistant` | `HASS_URL`, `HASS_TOKEN` |
| Webhook | `webhook` | *(任意 HTTP 调用方)* |
| API 服务器 | `api_server` | `API_SERVER_PORT` *(可选，默认 8080)* |

## 快速开始

```bash
# 启动网关（以 Telegram 为例）
export TELEGRAM_BOT_TOKEN=...
lingshu gateway --platforms telegram
```

```toml
# 或在 ~/.lingshu/config.yaml 中
gateway:
  platforms: [telegram, discord]
  allowed_users: ["@alice", "123456789"]
```

## 工作原理

```
平台适配器 → 投递路由器 → Agent.chat() → 工具循环 → 回复
                                                   ↓
                                              StreamConsumer（实时 token 编辑）
```

每个平台都实现了 `PlatformAdapter` trait。`SessionManager` 为每个 `(平台, 用户ID)` 对维护一个会话，支持可配置的空闲超时。`DeliveryRouter` 处理 `MEDIA://path` 协议，用于原生图片/音频/文档投递。

## 逐用户审批（DM 配对）

新用户会生成一个配对码，由你的机器人通过私信发给你。你在网关会话中用 `/approve <code>` 批准即可——无需重启服务器。

## 添加到你的二进制文件

```toml
[dependencies]
lingshu-gateway = { path = "../lingshu-gateway" }
```

```rust
use lingshu_gateway::GatewayRunner;

GatewayRunner::new(agent, config)
    .add_platform("telegram")?
    .run()
    .await?;
```

---

> 完整文档、指南和发行说明 → [lingshu.com](https://docs.rs/lingshu-security)