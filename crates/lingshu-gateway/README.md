# lingshu-gateway

## 模块职责

**多平台消息网关** - 提供统一的消息收发接口，支持飞书、企业微信、微信、钉钉、邮件等多种平台。

### 核心功能

- 消息路由：将消息从来源平台路由到目标平台
- 会话管理：维护跨平台的会话状态
- 钩子系统：支持消息处理的拦截和扩展
- 附件处理：统一的附件上传/下载接口
- 平台适配：抽象平台差异，提供统一 API

## 接口定义 (IDS)

所有对外接口通过 `ids/` 目录定义，消费者应仅使用这些接口：

```rust
use lingshu_gateway::ids::*;

// 平台适配器
pub trait PlatformAdapter {
    fn platform(&self) -> Platform;
    fn start(&mut self) -> Result<()>;
    fn send(&self, msg: OutgoingMessage) -> Result<()>;
    fn descriptor(&self) -> &PlatformDescriptor;
}

// 平台描述符 - 单一来源
pub struct PlatformDescriptor {
    pub platform: Platform,
    pub id: &'static str,
    pub name: &'static str,
    pub emoji: &'static str,
    pub delivery_experience: DeliveryExperience,
    pub attachments: &'static str,
    pub routing: &'static str,
    pub max_chars: usize,
    pub supports_allowlist: bool,
    pub supports_home_channel: bool,
}

// 平台注册表 - 动态查询
pub struct PlatformRegistry;
impl PlatformRegistry {
    pub fn register(descriptor: &'static PlatformDescriptor);
    pub fn get(id: &str) -> Option<&'static PlatformDescriptor>;
    pub fn all() -> Vec<&'static PlatformDescriptor>;
}
```

## 接口关系

| 上游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-cli | `ids::Gateway`, `ids::PlatformRegistry` | 启动网关、查询平台列表 |
| lingshu-core | `ids::PlatformAdapter`, `ids::OutgoingMessage` | 发送消息、注册钩子 |
| lingshu-cron | `ids::PlatformRegistry` | 查询平台支持的功能 |

| 下游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-types | 类型依赖 | 共享数据结构 |
| lingshu-state | 状态存储 | 会话持久化 |
| lingshu-tools | 工具函数 | 消息处理辅助 |

## 验收指标

### 功能指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 消息投递成功率 | ≥99.9% | 发送测试消息，检查回执 |
| 消息延迟 P99 | <500ms | 测量从发送到确认的时间 |
| 平台接入时间 | <1小时 | 添加新平台的工作量 |
| 内存泄漏 | 无 | 长时间运行后内存稳定 |

### 质量指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 单元测试覆盖率 | ≥80% | `cargo tarpaulin` |
| 编译警告 | 零 | `cargo clippy` |
| 文档覆盖率 | 100% | `cargo doc` |
| 未使用依赖 | 零 | `cargo udeps` |

## 添加新平台流程

1. 在 `adapters/descriptors.rs` 定义平台描述符
2. 在 `register_all_descriptors()` 注册描述符
3. 在 `adapters/` 创建平台实现文件
4. 实现 `PlatformAdapter` trait
5. 运行 `cargo test` 验证

## 目录结构

```
lingshu-gateway/
├── ids/                # 公共接口定义 (IDS)
│   ├── config.rs       # GatewayConfig
│   ├── messages.rs     # 消息类型
│   ├── platform.rs     # 平台适配器接口
│   └── run.rs          # 网关运行器接口
├── adapters/           # 平台适配器实现
│   ├── descriptors.rs  # 平台描述符注册
│   ├── feishu/         # 飞书适配器
│   ├── wecom/          # 企业微信适配器
│   └── ...             # 其他平台
├── src/                # 核心实现
│   ├── platform.rs     # PlatformAdapter trait
│   ├── session.rs      # 会话管理
│   ├── delivery.rs     # 消息路由
│   └── run.rs          # 网关运行器
└── tests/              # 验收测试
```

## 依赖约束

- 不直接依赖 lingshu-cli
- 通过 lingshu-types 与其他模块共享类型
- 平台适配器通过 trait 解耦，支持动态替换
