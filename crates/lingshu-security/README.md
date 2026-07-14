# lingshu-security

> **为何选择这个 crate？** 一个能运行 shell 命令、抓取 URL 和写入文件的 agent，其安全性取决于守护这些操作的检查机制。`lingshu-security` 将所有安全原语集中管理，让 Lingshu 的每个工具和每一层都运行经过审查的相同检查——无需重新实现，不会遗漏边界情况。

[Lingshu](https://docs.rs/lingshu-security) 的一部分 —— Rust 超级 Agent。

---

## 模块内容

| 模块 | 防护目标 | 关键函数 |
|------|---------|----------|
| `path_safety` | 目录遍历 | `validate_path(path, allowed_root)` |
| `ssrf` | 服务器端请求伪造（SSRF） | `is_safe_url(url)` |
| `command_scan` | Shell 注入 | `scan_command(args)` |
| `injection` | 上下文文件中的提示注入 | `scan_for_injection(text)` |
| `redaction` | 密钥泄露 | `redact_secrets(text)` |

## 添加到你的 crate

```toml
[dependencies]
lingshu-security = { path = "../lingshu-security" }
```

## 用法

```rust
use lingshu_security::{path_safety, ssrf, command_scan};

// 守护文件写入
path_safety::validate_path(&user_path, &workspace_root)?;

// 守护网络请求
if !ssrf::is_safe_url(&url) {
    return Err(ToolError::Blocked { reason: "private IP".into() });
}

// 守护 shell 参数
command_scan::scan_command(&["git", "commit", "-m", user_input])?;
```

## 安全模型

- **路径安全** — 对目标路径和允许根目录进行规范化，然后断言前者是后者的后代。对符号链接安全。
- **SSRF 防护** — 拒绝回环、私有 RFC-1918 / RFC-4193 范围，以及链路本地地址（`169.254.x.x`、`fe80::/10`）。
- **注入扫描** — 在上下文文件（AGENTS.md、SOUL.md 等）注入系统提示词之前，对其进行正则 + 不可见 Unicode + 同形异义字检测。
- **脱敏** — 在 LLM 输出显示或记录之前，剥离 `sk-*`、`ghp_*`、`Bearer …` 等模式。

---

> 完整文档、指南和发布说明 → [lingshu-security](https://docs.rs/lingshu-security)
