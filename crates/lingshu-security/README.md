# lingshu-security

## 模块职责

**安全模块** - 提供多层安全防护，防止攻击和数据泄露。

### 核心功能

- 路径遍历防护：确保文件操作限制在允许范围内
- URL 安全检查：防止 SSRF（服务端请求伪造）
- 命令注入扫描：检测约 30 种危险命令模式
- 提示注入检测：防止用户输入劫持系统提示
- 输入归一化：ANSI 剥离、NFKC 标准化、空字节移除
- 敏感信息脱敏：自动屏蔽 API 密钥、令牌等敏感输出
- 批准策略引擎：支持手动/智能/关闭三种模式

## 接口定义 (IDS)

所有对外接口通过 `ids/` 目录定义，消费者应仅使用这些接口：

```rust
use lingshu_security::ids::*;

// 批准策略
pub enum ApprovalPolicy {
    Manual,
    Smart,
    Off,
}

// 命令注入扫描
pub fn scan_command(cmd: &str) -> Result<(), CommandInjection>;

// 提示注入检测
pub fn check_injection(content: &str) -> bool;
pub fn check_memory_content(memory: &Memory) -> bool;

// 输入归一化
pub fn normalize_command(cmd: &str) -> String;
pub fn normalize_output(output: &str) -> String;

// 路径安全
pub fn is_path_safe(path: &str) -> bool;
pub fn validate_path(path: &str) -> Result<(), PathJailError>;

// 敏感信息脱敏
pub fn redact_secrets(input: &str) -> String;

// URL 安全
pub fn is_url_safe(url: &str) -> bool;
pub fn validate_url(url: &str) -> Result<(), UrlSafetyError>;

// HTTP 头验证
pub fn validate_header_value(value: &str) -> Result<(), &'static str>;
```

## 接口关系

| 上游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-core | `ids::*` | 安全检查、批准策略 |
| lingshu-tools | `ids::*` | 工具执行前安全检查 |
| lingshu-cli | `ids::ApprovalPolicy` | 配置批准模式 |

| 下游模块 | 接口方式 | 说明 |
|---------|---------|------|
| lingshu-types | 类型依赖 | 共享数据结构 |

## 验收指标

### 功能指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 命令注入检测率 | ≥99% | 测试用例覆盖 30+ 种模式 |
| 路径遍历防护 | 100% | 测试常见遍历模式 |
| SSRF 防护 | 100% | 测试内网地址、云元数据 |
| 敏感信息脱敏率 | ≥99% | 测试 API 密钥、令牌格式 |

### 质量指标

| 指标 | 目标 | 测试方法 |
|------|------|---------|
| 单元测试覆盖率 | ≥80% | `cargo tarpaulin` |
| 编译警告 | 零 | `cargo clippy` |
| 文档覆盖率 | 100% | `cargo doc` |

## 目录结构

```
lingshu-security/
├── ids/                # 公共接口定义 (IDS)
│   ├── approval.rs     # 批准策略
│   ├── command.rs      # 命令注入扫描
│   ├── injection.rs    # 提示注入检测
│   ├── normalize.rs    # 输入归一化
│   ├── path.rs         # 路径安全
│   ├── redact.rs       # 敏感信息脱敏
│   └── url.rs          # URL 安全
├── src/                # 核心实现
│   ├── approval.rs     # 批准策略引擎
│   ├── command_scan.rs # 命令注入扫描
│   ├── injection.rs    # 提示注入检测
│   ├── normalize.rs    # 输入归一化
│   ├── path_jail.rs    # 路径遍历防护
│   ├── redact.rs       # 敏感信息脱敏
│   └── url_safety.rs   # URL 安全检查
└── tests/              # 验收测试
```

## 依赖约束

- 不直接依赖 lingshu-cli
- 通过 lingshu-types 与其他模块共享类型
- 安全检查通过 trait 解耦，支持动态替换
